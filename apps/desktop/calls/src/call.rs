//! A call this device is in, for whoever shows it. The negotiation runs on a thread of its own; this handle may be
//! used from any thread, answers at once with what is known, and ends the call's media when it is given up.

use crate::{
    contract::{IceServer, LiveMessage, Refused, Source},
    device::MediaDevice,
    engine::Engine,
    local::{Choice, Control, Local, Own, Publishes},
    run::Turns,
    session::{Media, Options, Session, Told, Waits},
    signaling::{Place, dial},
};
use futures_channel::{
    mpsc::{UnboundedSender, unbounded},
    oneshot,
};
use futures_util::StreamExt;
use ows_client::Api;
use std::{
    cell::OnceCell,
    rc::Rc,
    sync::{Arc, Mutex},
    thread,
};

/// What the call says while it runs.
#[derive(Clone, Debug, PartialEq)]
pub enum News {
    /// `Call::media` or `Call::own` answers something else now.
    Changed,
    /// The call's people, rules or state changed: they are to be read again.
    Call,
    /// Captions, reactions and what the agents do.
    Live(Vec<LiveMessage>),
    /// The direct way did not work, and a relay is used.
    Relayed,
    /// The media is closed, and nothing more is said.
    Over,
}

/// Asks the workspace for a new grant for the same endpoint: the grant and the media's epoch, or nothing where the
/// call is over for this device. It may take its time.
pub type Again = Arc<dyn Fn() -> Result<Option<(String, u64)>, Refused> + Send + Sync>;

/// What a join was answered with, and what the person chose before it.
pub struct Start {
    pub api: Api,
    pub engine: Arc<dyn Engine>,
    pub place: Place,
    pub grant: String,
    pub servers: Vec<IceServer>,
    /// A meeting may have many cameras, a call between two has one.
    pub meeting: bool,
    pub again: Again,
    /// What is on when the person enters.
    pub on: Vec<Control>,
    pub choice: Choice,
}

type Command = Box<dyn FnOnce(&Local, &Session) + Send>;

#[derive(Default)]
struct Shown {
    media: Media,
    own: Own,
}

/// The media of a call. Dropping it leaves.
pub struct Call {
    commands: UnboundedSender<Command>,
    shown: Arc<Mutex<Shown>>,
}

impl Call {
    /// Enters the call. `tell` is called on the call's thread: it hands on what it was told and returns.
    pub fn start(start: Start, tell: impl Fn(News) + Send + 'static) -> Self {
        let (commands, wishes) = unbounded::<Command>();
        let shown = Arc::<Mutex<Shown>>::default();
        let kept = shown.clone();
        let thread = thread::Builder::new().name("call".into());
        let spawned = thread.spawn(move || {
            let turns = Turns::default();
            let work = follow(turns.clone(), start, wishes, kept, Rc::new(tell));
            turns.run(work);
        });
        if let Err(error) = spawned {
            shown.lock().unwrap().media.reason = Some(error.to_string());
        }
        Self { commands, shown }
    }

    pub fn media(&self) -> Media {
        self.shown.lock().unwrap().media.clone()
    }
    pub fn own(&self) -> Own {
        self.shown.lock().unwrap().own.clone()
    }

    fn act<F: Future<Output = ()> + 'static>(&self, act: impl FnOnce(Local) -> F + Send + 'static) {
        let _ = self.commands.unbounded_send(Box::new(move |local, _| {
            local.beside(act(local.clone()));
        }));
    }

    /// Takes changes as if the server had told them.
    #[cfg(feature = "testing")]
    pub fn hear(&self, changes: Vec<crate::contract::Change>) {
        let hear = move |_: &Local, session: &Session| session.hear(changes);
        let _ = self.commands.unbounded_send(Box::new(hear));
    }

    pub fn toggle(&self, control: Control) {
        self.act(move |local| async move { local.toggle(control).await });
    }
    /// Shares this screen or window, or what the person chooses in the system where that lists them itself.
    pub fn share(&self, screen: Option<String>) {
        self.act(move |local| async move { local.share(screen).await });
    }
    pub fn stop_sharing(&self) {
        self.act(|local| async move { local.stop_sharing().await });
    }
    pub fn choose(&self, control: Control, device: Option<String>) {
        self.act(move |local| async move { local.choose(control, device).await });
    }
    pub fn play_on(&self, speaker: Option<String>) {
        self.act(move |local| async move { local.play_on(speaker) });
    }
    /// What the call's rules let this person publish now.
    pub fn allow(&self, sources: Vec<Source>) {
        self.act(move |local| async move { local.allow(sources) });
    }
    /// The person read what went wrong.
    pub fn forgive(&self) {
        self.act(|local| async move { local.forgive() });
    }
    /// Ends the media, before the call itself is left.
    pub fn leave(&self) {
        self.commands.close_channel();
    }
}
impl Drop for Call {
    fn drop(&mut self) {
        self.leave();
    }
}

async fn follow(
    turns: Turns,
    start: Start,
    mut wishes: futures_channel::mpsc::UnboundedReceiver<Command>,
    shown: Arc<Mutex<Shown>>,
    tell: Rc<dyn Fn(News)>,
) {
    let device = MediaDevice::new(
        start.engine.clone(),
        turns.clone(),
        start.servers,
        start.meeting,
    );
    let held = Rc::new(OnceCell::<(Session, Local)>::new());
    // Both say that something changed; what is shown is read from both, in one place.
    let changed: Rc<dyn Fn()> = {
        let (held, tell) = (held.clone(), tell.clone());
        Rc::new(move || {
            if let Some((session, local)) = held.get() {
                *shown.lock().unwrap() = Shown {
                    media: session.media(),
                    own: local.own(),
                };
                tell(News::Changed);
            }
        })
    };
    let session = Session::start(
        &turns,
        Options {
            dial: dial(start.api, turns.clone()),
            place: start.place,
            grant: start.grant,
            device: Some(Rc::new(device)),
            rejoin: {
                let again = start.again;
                Rc::new(move || Box::pin(apart(again.clone())))
            },
            tell: {
                let (held, changed, tell) = (held.clone(), changed.clone(), tell.clone());
                Rc::new(move |told| match told {
                    Told::Changed => {
                        if let Some((_, local)) = held.get() {
                            local.follow();
                        }
                        changed();
                    }
                    Told::Call => tell(News::Call),
                    Told::Live(messages) => tell(News::Live(messages)),
                    Told::Relayed => tell(News::Relayed),
                })
            },
            waits: Waits::default(),
        },
    );
    let publishes: Rc<dyn Publishes> = Rc::new(session.clone());
    let local = Local::new(&turns, start.engine, publishes, changed);
    let _ = held.set((session.clone(), local.clone()));
    local.join(&start.on, start.choice);
    while let Some(command) = wishes.next().await {
        command(&local, &session);
    }
    local.stop();
    session.leave().await;
    tell(News::Over);
}

/// Asks on a thread of its own: what the workspace answers may take a while, and the call goes on meanwhile.
async fn apart(again: Again) -> Result<Option<(String, u64)>, Refused> {
    let (answer, answered) = oneshot::channel();
    thread::spawn(move || drop(answer.send(again())));
    let lost = |_| Refused::new("unavailable", None, "The call could not be joined again.");
    answered.await.map_err(lost)?
}
