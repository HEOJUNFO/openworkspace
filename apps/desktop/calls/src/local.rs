//! What this device captures for a call, and what becomes of it (`modules/meet/client/call/local.ts`). The session
//! decides what is asked of the server; this decides when a microphone, a camera or a screen is open.
//!
//! - A device is opened only by the person's own act: its control, or joining with it turned on. Nothing the server or
//!   another person says opens one.
//! - The camera and a shared screen are closed when they are turned off. The microphone stays open while it is muted,
//!   so that unmuting loses no first word, and nothing of it is sent.
//! - What a host stopped, or the call's rules no longer allow, is closed here as soon as the session says so, and
//!   stays off until the person turns it on again.
//! - A track that ends by itself, a device unplugged or a share stopped in the system, is no longer published.
//! - Another device chosen in the call replaces the one in use: that is closed first, since many a camera opens once.

use crate::{
    contract::{Refused, Source},
    device::Trouble,
    engine::{Camera, Engine, Failure, Microphone, Screen, Track},
    run::Turns,
    session::{Media, Phase, Session},
    signaling::Soon,
};
use futures_channel::mpsc::{UnboundedSender, unbounded};
use futures_util::StreamExt;
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
    rc::Rc,
    sync::Arc,
};

/// What a person turns on and off. A shared screen may come with its sound.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Control {
    Microphone,
    Camera,
    Screen,
}
impl Control {
    fn source(self) -> Source {
        match self {
            Self::Microphone => Source::Microphone,
            Self::Camera => Source::Camera,
            Self::Screen => Source::Screen,
        }
    }
    fn sources(self) -> &'static [Source] {
        match self {
            Self::Microphone => &[Source::Microphone],
            Self::Camera => &[Source::Camera],
            Self::Screen => &[Source::Screen, Source::ScreenAudio],
        }
    }
    fn of(source: Source) -> Self {
        match source {
            Source::Microphone => Self::Microphone,
            Source::Camera => Self::Camera,
            Source::Screen | Source::ScreenAudio => Self::Screen,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Held {
    #[default]
    Off,
    On,
    /// Open, and nothing of it is sent.
    Muted,
}

/// The devices that were chosen, by the engine's names of them. Nothing is the system's choice.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Choice {
    pub microphone: Option<String>,
    pub camera: Option<String>,
    pub speaker: Option<String>,
}

/// Why something of this device did not work.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Why {
    Device(Failure),
    /// It was unplugged, or something else took it.
    Ended,
    NotAllowed,
    CannotSend,
    /// The server's own words.
    Said(String),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    pub control: Control,
    pub why: Why,
}

/// What this device captures now.
#[derive(Clone, Default)]
pub struct Own {
    pub microphone: Held,
    pub camera: Held,
    pub screen: Held,
    /// What is being turned on or off right now: its control waits.
    pub busy: BTreeSet<Control>,
    /// For the picture of oneself and the level of one's own voice.
    pub tracks: BTreeMap<Source, Arc<dyn Track>>,
    pub chosen: Choice,
    pub problem: Option<Problem>,
}
impl Own {
    pub fn held(&self, control: Control) -> Held {
        match control {
            Control::Microphone => self.microphone,
            Control::Camera => self.camera,
            Control::Screen => self.screen,
        }
    }
}

/// The session as this needs it.
pub trait Publishes {
    fn media(&self) -> Media;
    fn publish(&self, source: Source, track: Arc<dyn Track>) -> Soon<Result<(), Trouble>>;
    fn unpublish(&self, source: Source) -> Soon<Result<(), Trouble>>;
    fn pause(&self, source: Source) -> Soon<Result<(), Trouble>>;
    fn resume(&self, source: Source) -> Soon<Result<(), Trouble>>;
    fn replace(&self, source: Source, track: Arc<dyn Track>) -> Soon<Result<(), Trouble>>;
}
impl Publishes for Session {
    fn media(&self) -> Media {
        self.media()
    }
    fn publish(&self, source: Source, track: Arc<dyn Track>) -> Soon<Result<(), Trouble>> {
        self.publish(source, track)
    }
    fn unpublish(&self, source: Source) -> Soon<Result<(), Trouble>> {
        self.unpublish(source)
    }
    fn pause(&self, source: Source) -> Soon<Result<(), Trouble>> {
        self.pause(source)
    }
    fn resume(&self, source: Source) -> Soon<Result<(), Trouble>> {
        self.resume(source)
    }
    fn replace(&self, source: Source, track: Arc<dyn Track>) -> Soon<Result<(), Trouble>> {
        self.replace(source, track)
    }
}

#[derive(Default)]
struct Known {
    tracks: BTreeMap<Source, Arc<dyn Track>>,
    /// The stops this has acted on, so that turning a source on again is not taken for one.
    acted: BTreeMap<Source, String>,
    busy: BTreeSet<Control>,
    muted: bool,
    /// What is opened once the call's media is there.
    wanted: Vec<Control>,
    choice: Choice,
    problem: Option<Problem>,
    /// What the call's rules let this person publish, where that is known better than when the session opened.
    allowed: Option<Vec<Source>>,
    over: bool,
}

/// This device's part in one call. Its copies are the same.
#[derive(Clone)]
pub struct Local(Rc<Inner>);
struct Inner {
    engine: Arc<dyn Engine>,
    turns: Turns,
    session: Rc<dyn Publishes>,
    known: RefCell<Known>,
    changed: Rc<dyn Fn()>,
    ends: UnboundedSender<(Source, String)>,
}

enum Undone {
    Capture(Failure),
    Session(Trouble),
}
impl From<Trouble> for Undone {
    fn from(trouble: Trouble) -> Self {
        Self::Session(trouble)
    }
}
impl From<Failure> for Undone {
    fn from(failure: Failure) -> Self {
        Self::Capture(failure)
    }
}

/// What a person is told of it, or nothing where they changed their mind.
fn why(trouble: Undone) -> Option<Why> {
    Some(match trouble {
        Undone::Capture(Failure::Dismissed) => return None,
        Undone::Capture(failure) => Why::Device(failure),
        Undone::Session(Trouble::Unsupported) => Why::CannotSend,
        Undone::Session(Trouble::Refused(refused)) => said(&refused),
        Undone::Session(Trouble::Failed(why)) => Why::Device(Failure::Other(why)),
    })
}
fn said(refused: &Refused) -> Why {
    if refused.because("stopped") {
        Why::NotAllowed
    } else if refused.because("unsupported_codec") {
        Why::CannotSend
    } else {
        Why::Said(refused.message.clone())
    }
}

impl Local {
    pub fn new(
        turns: &Turns,
        engine: Arc<dyn Engine>,
        session: Rc<dyn Publishes>,
        changed: Rc<dyn Fn()>,
    ) -> Self {
        let (ends, mut ended) = unbounded::<(Source, String)>();
        let local = Self(Rc::new(Inner {
            engine,
            turns: turns.clone(),
            session,
            known: RefCell::default(),
            changed,
            ends,
        }));
        let own = Rc::downgrade(&local.0);
        turns.spawn(async move {
            while let Some((source, track)) = ended.next().await {
                let Some(own) = own.upgrade() else { return };
                Self(own).ended(source, &track).await;
            }
        });
        local
    }

    /// Does this beside what else the call's thread does.
    pub fn beside(&self, work: impl Future<Output = ()> + 'static) {
        self.0.turns.spawn(work);
    }

    pub fn own(&self) -> Own {
        let known = self.0.known.borrow();
        let held = |control: Control| {
            if !known.tracks.contains_key(&control.source()) {
                Held::Off
            } else if control == Control::Microphone && known.muted {
                Held::Muted
            } else {
                Held::On
            }
        };
        Own {
            microphone: held(Control::Microphone),
            camera: held(Control::Camera),
            screen: held(Control::Screen),
            busy: known.busy.clone(),
            tracks: known.tracks.clone(),
            chosen: known.choice.clone(),
            problem: known.problem.clone(),
        }
    }

    fn changed(&self) {
        (self.0.changed)();
    }

    /// The person joins with these turned on and these devices chosen.
    pub fn join(&self, on: &[Control], choice: Choice) {
        {
            let mut known = self.0.known.borrow_mut();
            known.wanted = on.to_vec();
            known.choice = choice;
        }
        self.changed();
        self.follow();
    }

    /// What the call's rules let this person publish now.
    pub fn allow(&self, sources: Vec<Source>) {
        self.0.known.borrow_mut().allowed = Some(sources);
    }

    /// Looks at the session, which said that it changed.
    pub fn follow(&self) {
        let media = self.0.session.media();
        let mut released = false;
        for source in Source::ALL {
            let reason = media.stopped.get(&source);
            let mut known = self.0.known.borrow_mut();
            let Some(reason) = reason else {
                known.acted.remove(&source);
                continue;
            };
            if known.acted.get(&source) == Some(reason) {
                continue;
            }
            known.acted.insert(source, reason.clone());
            let open = known.tracks.contains_key(&source);
            drop(known);
            if open {
                // What stopped without this person's asking is no longer captured either.
                self.release(Control::of(source));
                released = true;
            }
        }
        // Nothing is sent any more: nothing is captured any more.
        if media.phase == Phase::Ended && !self.0.known.borrow().tracks.is_empty() {
            self.release_all();
            released = true;
        }
        if released {
            self.changed();
        }
        if media.phase == Phase::Live {
            let wanted = std::mem::take(&mut self.0.known.borrow_mut().wanted);
            for control in wanted {
                let may = {
                    let known = self.0.known.borrow();
                    let source = control.source();
                    let may = match &known.allowed {
                        Some(allowed) => allowed.contains(&source),
                        None => media.actions.iter().any(|it| it == source.action()),
                    };
                    may && !known.tracks.contains_key(&source)
                };
                if may {
                    let local = self.clone();
                    self.0.turns.spawn(async move {
                        let work = |local: Self| async move { local.turn_on(control, None).await };
                        local.act(control, work).await;
                    });
                }
            }
        }
    }

    /// Turns the microphone or the camera on or off.
    pub async fn toggle(&self, control: Control) {
        self.act(control, |local| async move {
            let source = control.source();
            let open = local.0.known.borrow().tracks.contains_key(&source);
            if !open {
                return local.turn_on(control, None).await;
            }
            if control != Control::Microphone {
                return local.turn_off(control).await;
            }
            // Muting takes effect here at once; unmuting only once the server agreed.
            let muted = !local.0.known.borrow().muted;
            local.0.known.borrow_mut().muted = muted;
            local.changed();
            let settled = local.settle().await;
            if settled.is_err() && local.0.known.borrow().tracks.contains_key(&source) {
                local.0.known.borrow_mut().muted = true;
            }
            settled
        })
        .await;
    }

    /// Shares this screen or window, or what the person chooses in the system where that lists them itself.
    pub async fn share(&self, screen: Option<String>) {
        self.act(Control::Screen, |local| async move {
            local.turn_on(Control::Screen, screen).await
        })
        .await;
    }
    pub async fn stop_sharing(&self) {
        self.act(Control::Screen, |local| async move {
            local.turn_off(Control::Screen).await
        })
        .await;
    }

    /// Chooses the microphone or the camera; one that is on is replaced at once.
    pub async fn choose(&self, control: Control, device: Option<String>) {
        let open = self.0.known.borrow().tracks.contains_key(&control.source());
        if !open {
            let mut known = self.0.known.borrow_mut();
            match control {
                Control::Microphone => known.choice.microphone = device,
                Control::Camera => known.choice.camera = device,
                Control::Screen => {}
            }
            drop(known);
            return self.changed();
        }
        self.act(control, |local| async move {
            local.switch(control, device).await
        })
        .await;
    }
    pub fn play_on(&self, speaker: Option<String>) {
        let played = self.0.engine.speaker(speaker.as_deref());
        let mut known = self.0.known.borrow_mut();
        match played {
            Ok(()) => known.choice.speaker = speaker,
            Err(failure) => {
                known.problem = Some(Problem {
                    control: Control::Microphone,
                    why: Why::Device(failure),
                });
            }
        }
        drop(known);
        self.changed();
    }

    /// A person read what went wrong.
    pub fn forgive(&self) {
        self.0.known.borrow_mut().problem = None;
        self.changed();
    }

    /// The call is over for this device: everything captured is stopped, and nothing is captured any more.
    pub fn stop(&self) {
        let mut known = self.0.known.borrow_mut();
        known.over = true;
        known.wanted.clear();
        drop(known);
        self.release_all();
        self.changed();
    }

    /// Stops capturing what a control stands for.
    fn release(&self, control: Control) {
        let mut known = self.0.known.borrow_mut();
        for source in control.sources() {
            if let Some(track) = known.tracks.remove(source) {
                track.stop();
            }
        }
        if control == Control::Microphone {
            known.muted = false;
        }
    }
    fn release_all(&self) {
        for control in [Control::Microphone, Control::Camera, Control::Screen] {
            self.release(control);
        }
    }

    /// The device is gone, or the share was ended in the system.
    async fn ended(&self, source: Source, track: &str) {
        let now = self.0.known.borrow().tracks.get(&source).cloned();
        if now.is_none_or(|now| now.id() != track) {
            return;
        }
        let control = Control::of(source);
        let gone: &[Source] = if source == Source::ScreenAudio {
            self.0.known.borrow_mut().tracks.remove(&source);
            &[Source::ScreenAudio]
        } else {
            self.release(control);
            if control != Control::Screen {
                self.0.known.borrow_mut().problem = Some(Problem {
                    control,
                    why: Why::Ended,
                });
            }
            control.sources()
        };
        self.changed();
        for source in gone {
            let _ = self.0.session.unpublish(*source).await;
        }
    }

    /// Brings what the session sends of the microphone in line with whether it is muted.
    async fn settle(&self) -> Result<(), Undone> {
        let muted = self.0.known.borrow().muted;
        let sent = self.0.session.media().local;
        let Some(sent) = sent.get(&Source::Microphone) else {
            return Ok(());
        };
        if sent.paused == muted {
            return Ok(());
        }
        if muted {
            self.0.session.pause(Source::Microphone).await?;
        } else {
            self.0.session.resume(Source::Microphone).await?;
        }
        Ok(())
    }

    /// Opens what a control stands for. Whoever drops what is answered closes it.
    async fn capture(
        &self,
        control: Control,
        screen: Option<String>,
    ) -> Result<Vec<(Source, Arc<dyn Track>)>, Failure> {
        let choice = self.0.known.borrow().choice.clone();
        let engine = &self.0.engine;
        Ok(match control {
            Control::Microphone => {
                let wish = Microphone {
                    device: choice.microphone,
                    quiet: true,
                };
                vec![(Source::Microphone, engine.microphone(wish).await?)]
            }
            Control::Camera => {
                let wish = Camera {
                    device: choice.camera,
                };
                vec![(Source::Camera, engine.camera(wish).await?)]
            }
            Control::Screen => {
                let wish = Screen {
                    id: screen,
                    sound: true,
                };
                let shared = engine.screen(wish).await?;
                let sound = shared.sound.map(|sound| (Source::ScreenAudio, sound));
                let mut all = vec![(Source::Screen, shared.picture)];
                all.extend(sound);
                all
            }
        })
    }

    fn keep(&self, source: Source, track: &Arc<dyn Track>) {
        let (ends, id) = (self.0.ends.clone(), track.id());
        track.on_ended(Box::new(move |()| {
            let _ = ends.unbounded_send((source, id.clone()));
        }));
        let mut known = self.0.known.borrow_mut();
        known.tracks.insert(source, track.clone());
    }

    /// Opens a device or a screen and publishes it. Whatever does not get published is closed again.
    async fn turn_on(&self, control: Control, screen: Option<String>) -> Result<(), Undone> {
        if self.0.known.borrow().tracks.contains_key(&control.source()) {
            return Ok(());
        }
        let captured = self.capture(control, screen).await?;
        // The call went on without this meanwhile: what was opened for it is closed.
        if self.0.known.borrow().over {
            captured.iter().for_each(|(_, track)| track.stop());
            return Ok(());
        }
        for (source, track) in &captured {
            self.keep(*source, track);
        }
        self.changed();
        for (source, track) in captured {
            let published = self.0.session.publish(source, track.clone()).await;
            let Err(trouble) = published else { continue };
            // A screen is shared without its sound where the call takes only the picture.
            if source == Source::ScreenAudio {
                self.0.known.borrow_mut().tracks.remove(&source);
                track.stop();
                continue;
            }
            self.release(control);
            return Err(trouble.into());
        }
        Ok(())
    }

    async fn turn_off(&self, control: Control) -> Result<(), Undone> {
        let sent: Vec<_> = {
            let known = self.0.known.borrow();
            let all = control.sources().iter().copied();
            all.filter(|it| known.tracks.contains_key(it)).collect()
        };
        self.release(control);
        self.changed();
        for source in sent {
            self.0.session.unpublish(source).await?;
        }
        Ok(())
    }

    /// Sends another device's track in place of the one that is on. A muted microphone stays muted.
    async fn switch(&self, control: Control, device: Option<String>) -> Result<(), Undone> {
        let source = control.source();
        let before = self.0.known.borrow().tracks.get(&source).cloned();
        let Some(before) = before else { return Ok(()) };
        before.stop();
        let choice = self.0.known.borrow().choice.clone();
        {
            let mut known = self.0.known.borrow_mut();
            match control {
                Control::Microphone => known.choice.microphone = device,
                Control::Camera => known.choice.camera = device,
                Control::Screen => {}
            }
        }
        let captured = self.capture(control, None).await;
        let current = {
            let known = self.0.known.borrow();
            let now = known.tracks.get(&source);
            !known.over && now.is_some_and(|now| now.id() == before.id())
        };
        let next = captured.map(|mut all| all.remove(0).1);
        if !current {
            if let Ok(next) = next {
                next.stop();
            }
            return Ok(());
        }
        let next = match next {
            Ok(next) => next,
            Err(failure) => {
                // The chosen device could not be opened, and the one before is closed: the source is off.
                self.0.known.borrow_mut().choice = choice;
                self.release(control);
                let _ = self.0.session.unpublish(source).await;
                return Err(failure.into());
            }
        };
        self.keep(source, &next);
        self.changed();
        if let Err(trouble) = self.0.session.replace(source, next).await {
            self.release(control);
            let _ = self.0.session.unpublish(source).await;
            return Err(trouble.into());
        }
        if control == Control::Microphone {
            self.settle().await?;
        }
        Ok(())
    }

    /// One act at a time on a control: a second press while the first is under way does nothing.
    async fn act<F: Future<Output = Result<(), Undone>>>(
        &self,
        control: Control,
        work: impl FnOnce(Self) -> F,
    ) {
        {
            let mut known = self.0.known.borrow_mut();
            if known.over || !known.busy.insert(control) {
                return;
            }
            known.problem = None;
        }
        self.changed();
        let done = work(self.clone()).await;
        let mut known = self.0.known.borrow_mut();
        known.busy.remove(&control);
        if let Err(trouble) = done {
            known.problem = why(trouble).map(|why| Problem { control, why });
        }
        drop(known);
        self.changed();
    }
}

#[cfg(test)]
#[path = "local_tests.rs"]
mod tests;
