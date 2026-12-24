//! A device's media in a call: what it publishes, what it receives, and the order both are negotiated in. This is
//! `modules/meet/client/call/session.ts`, rule by rule.
//!
//! - The order is the one media needs: the session, the device loaded with what the router speaks, the receiving
//!   transport, a consumer for each track, the transport's connection when the device first needs it, and only then
//!   the consumer's resume, once its track is there, so that no first picture is lost.
//! - A track this device cannot use is not shown as if it worked: its tile says why.
//! - A track a host stopped is gone, and is said to be. Publishing again is the person's own act.
//! - When the server places the media again, everything is set up again under the new epoch, and what was published is
//!   published again. When the connection is lost, the same endpoint asks for a new grant and resumes.
//! - A muted source stays this device's and sends nothing. Muting is done at once; unmuting is asked of the server
//!   first, which may refuse it.
//! - When the device's own connection fails, ICE is restarted in place. Only where that does not bring it back does
//!   the endpoint join again and set everything up anew.
//! - Nothing is captured here, and no track is stopped here: both are the person's own acts.

mod connections;
mod formats;
mod received;

use crate::{
    contract::{
        Change, Consumer, Dtls, Formats, Ice, IceServer, LiveMessage, Producer, Refused, Snapshot,
        Source, Transport, VIDEOS, carries,
    },
    device::{Handlers, Trouble},
    engine::{State as Link, Track},
    rtp::{Capabilities, Kind, Sent},
    run::{Queue, Timer, Turns},
    signaling::{Dial, Line, Method, Place, Said, Soon},
};
use serde_json::{Value, json};
use std::{
    cell::{Cell, RefCell},
    collections::{BTreeMap, HashMap, HashSet},
    rc::{Rc, Weak},
    sync::Arc,
    time::Duration,
};

/// What the media device does for a session: `MediaDevice`, or a test's own.
pub trait Device {
    /// Takes what the call's router speaks, and answers what this device can receive.
    fn load(&self, router: &Capabilities) -> Soon<Result<Capabilities, Trouble>>;
    fn can_send(&self, kind: Kind) -> bool;
    /// Whether it can send in a format, as `video/vp8`.
    fn sends(&self, format: &str) -> bool;
    /// Goes through a relay from now on. Answers whether that is new.
    fn relay(&self) -> bool;
    fn sending(
        &self,
        description: &Transport,
        handlers: Rc<dyn Handlers>,
    ) -> Result<Rc<dyn Sends>, Trouble>;
    /// `held` is called when a picture was put on hold, or shown again, because the computer could not keep up.
    fn receiving(
        &self,
        description: &Transport,
        handlers: Rc<dyn Handlers>,
        held: Rc<dyn Fn()>,
    ) -> Result<Rc<dyn Receives>, Trouble>;
}
/// One of the device's connections.
pub trait Connects {
    /// Takes the server's new parameters, and the servers to use from now on.
    fn restart(&self, ice: Ice, servers: Option<Vec<IceServer>>) -> Soon<Result<(), Trouble>>;
    fn close(&self);
}
pub trait Sends: Connects {
    fn produce(
        &self,
        track: Arc<dyn Track>,
        source: Source,
        formats: Vec<String>,
    ) -> Soon<Result<Rc<dyn Produces>, Trouble>>;
}
pub trait Receives: Connects {
    fn consume(&self, consumer: Consumer) -> Soon<Result<Rc<dyn Consumes>, Trouble>>;
}
/// A track that is sent.
pub trait Produces {
    /// The format it goes out in.
    fn format(&self) -> String;
    fn pause(&self);
    fn resume(&self);
    fn replace(&self, track: Arc<dyn Track>) -> Soon<Result<(), Trouble>>;
    fn close(&self);
}
/// A track that is received.
pub trait Consumes {
    fn track(&self) -> Arc<dyn Track>;
    /// Its picture waits, because the computer cannot show all of them.
    fn held(&self) -> bool;
    fn close(&self);
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Phase {
    /// The session is being opened.
    #[default]
    Connecting,
    /// Media can be published and received.
    Live,
    /// The connection was lost, or the media is being placed again.
    Reconnecting,
    /// This client has nothing that carries media: it follows the call.
    NoDevice,
    /// The device has none of the formats a call carries.
    Unsupported,
    Ended,
}

/// Why a track is not there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    UnsupportedCodec,
    /// It is one video too many.
    Limit,
    Failed,
}

#[derive(Clone)]
pub struct Remote {
    pub producer: Producer,
    pub track: Option<Arc<dyn Track>>,
    pub problem: Option<Problem>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Local {
    pub producer: String,
    pub paused: bool,
}

/// What is known of a call's media now.
#[derive(Clone, Default)]
pub struct Media {
    pub phase: Phase,
    /// Why the session ended, in the server's words.
    pub reason: Option<String>,
    /// Every track of the call, one's own too, as the server lists them.
    pub producers: Vec<Producer>,
    /// The others' tracks, each with what is received of it or why nothing is.
    pub remote: Vec<Remote>,
    /// What this device publishes.
    pub local: BTreeMap<Source, Local>,
    /// Sources that stopped without the person's asking, with why: `stopped` by a host, `policy`, `handover`.
    pub stopped: BTreeMap<Source, String>,
    pub actions: Vec<String>,
}

/// What a session tells whoever started it.
#[derive(Clone, Debug, PartialEq)]
pub enum Told {
    /// `Session::media` answers something else now.
    Changed,
    /// The call's people, rules or state changed: it is to be read again.
    Call,
    Live(Vec<LiveMessage>),
    /// The direct way did not work, and a relay is used from now on.
    Relayed,
}

/// A new grant for the same endpoint, or nothing where the call is over for this device.
pub type Rejoin = Rc<dyn Fn() -> Soon<Result<Option<(String, u64)>, Refused>>>;

/// How long a restarted connection may take, and how long a disconnected one is waited for. Both are ours, as the
/// page's are.
#[derive(Clone, Copy, Debug)]
pub struct Waits {
    pub restart: Duration,
    pub disconnected: Duration,
}
impl Default for Waits {
    fn default() -> Self {
        Self {
            restart: Duration::from_secs(10),
            disconnected: Duration::from_secs(2),
        }
    }
}

pub struct Options {
    pub place: Place,
    pub grant: String,
    pub device: Option<Rc<dyn Device>>,
    pub dial: Dial,
    pub rejoin: Rejoin,
    pub tell: Rc<dyn Fn(Told)>,
    pub waits: Waits,
}

const RETRIES: [Duration; 3] = [
    Duration::from_secs(1),
    Duration::from_secs(2),
    Duration::from_secs(4),
];
/// Within this long, a device whose connection keeps failing is set up again as often as there are `RETRIES`.
const RENEW_WINDOW: Duration = Duration::from_secs(60);

/// An open line, told apart from the ones before it.
#[derive(Clone)]
struct Channel {
    number: u64,
    line: Rc<dyn Line>,
}

struct Way<T: ?Sized> {
    id: String,
    transport: Rc<T>,
}
impl<T: ?Sized> Clone for Way<T> {
    fn clone(&self) -> Self {
        Self {
            id: self.id.clone(),
            transport: self.transport.clone(),
        }
    }
}

/// What this device has of one track of the others.
#[derive(Clone, Default)]
struct Entry {
    /// Tells it from one that took its place.
    number: u64,
    consumer: Option<String>,
    device: Option<Rc<dyn Consumes>>,
    problem: Option<Problem>,
}

/// What this device publishes from one source.
struct Published {
    producer: RefCell<String>,
    device: Rc<dyn Produces>,
    /// Kept to publish it again after the media was placed again.
    track: RefCell<Arc<dyn Track>>,
    paused: Cell<bool>,
}

#[derive(Default)]
struct Known {
    channel: Option<Channel>,
    phase: Phase,
    reason: Option<String>,
    producers: Vec<Producer>,
    actions: Vec<String>,
    version: u64,
    left: bool,
    capabilities: Option<Capabilities>,
    recv: Option<Way<dyn Receives>>,
    send: Option<Way<dyn Sends>>,
    received: HashMap<String, Entry>,
    /// Only the videos that play count toward the limit: those who wait can greatly outnumber them.
    playing: HashMap<String, Source>,
    published: BTreeMap<Source, Rc<Published>>,
    stopped: BTreeMap<Source, String>,
    /// The producer the server made for a source, while the device's transport was producing.
    made: HashMap<Source, String>,
    /// The formats of pictures that every device of the call can show, as the server last said.
    formats: Vec<String>,
    /// By source: the producer that is closed right before another one of the same track takes its place.
    replaced: HashMap<Source, String>,
    /// Producers this device closed to put another one in their place.
    given_up: HashSet<String>,
    /// A track is kept that the server has no producer of: the next connection sets everything up again.
    unfinished: bool,
    /// Sources that are published muted: the server is told with the producer, so that not one packet is forwarded.
    start_paused: HashSet<Source>,
    renewals: Vec<Duration>,
    restarts: Vec<Duration>,
    /// By transport: how its own connection is, as the device last said.
    links: HashMap<String, Link>,
    /// By transport: the restart under way, given up when its wait runs out.
    restarting: HashMap<String, Timer>,
    waiting: HashMap<String, Timer>,
}

/// This device's media in one call. Its copies are the same session.
#[derive(Clone)]
pub struct Session(Rc<Inner>);
struct Inner {
    turns: Turns,
    options: Options,
    steps: Queue,
    known: RefCell<Known>,
    next: Cell<u64>,
}

fn unavailable() -> Trouble {
    Trouble::Refused(Refused::new(
        "unavailable",
        Some("media_unavailable"),
        "Audio and video are not set up for this call yet.",
    ))
}
fn lost() -> Refused {
    Refused::new("unavailable", None, "The connection to the call was lost.")
}
fn read<T: serde::de::DeserializeOwned>(value: Value) -> Result<T, Refused> {
    serde_json::from_value(value)
        .map_err(|error| Refused::new("unavailable", None, &error.to_string()))
}
impl From<Refused> for Trouble {
    fn from(refused: Refused) -> Self {
        Self::Refused(refused)
    }
}
impl Trouble {
    pub fn message(&self) -> &str {
        match self {
            Self::Unsupported => "This device has no format calls use for this.",
            Self::Refused(refused) => &refused.message,
            Self::Failed(why) => why,
        }
    }
    fn because(&self, reason: &str) -> bool {
        matches!(self, Self::Refused(refused) if refused.because(reason))
    }
}

impl Session {
    pub fn start(turns: &Turns, options: Options) -> Self {
        let inner = Rc::new(Inner {
            turns: turns.clone(),
            options,
            steps: Queue::default(),
            known: RefCell::default(),
            next: Cell::new(1),
        });
        inner.step(|inner| async move {
            let (grant, epoch) = (inner.options.grant.clone(), inner.options.place.epoch);
            if let Err(trouble) = inner.connect(grant, epoch, false).await {
                {
                    let mut known = inner.known.borrow_mut();
                    if known.left {
                        return;
                    }
                    known.phase = Phase::Ended;
                    known.reason = Some(trouble.message().to_owned());
                }
                inner.changed();
            }
        });
        Self(inner)
    }

    pub fn media(&self) -> Media {
        let known = self.0.known.borrow();
        let own = &self.0.options.place.endpoint;
        let others = known
            .producers
            .iter()
            .filter(|producer| producer.endpoint != *own);
        Media {
            phase: known.phase,
            reason: known.reason.clone(),
            producers: known.producers.clone(),
            remote: others
                .map(|producer| {
                    let entry = known.received.get(&producer.id);
                    let device = entry.and_then(|entry| entry.device.as_ref());
                    Remote {
                        producer: producer.clone(),
                        track: device.filter(|it| !it.held()).map(|it| it.track()),
                        problem: entry.and_then(|entry| entry.problem),
                    }
                })
                .collect(),
            local: known
                .published
                .iter()
                .map(|(source, local)| {
                    let local = Local {
                        producer: local.producer.borrow().clone(),
                        paused: local.paused.get(),
                    };
                    (*source, local)
                })
                .collect(),
            stopped: known.stopped.clone(),
            actions: known.actions.clone(),
        }
    }

    #[cfg(feature = "testing")]
    pub(crate) fn hear(&self, changes: Vec<Change>) {
        let version = self.0.known.borrow().version;
        self.0.apply(version, changes);
    }

    /// Publishes a track the person captured. Refused where the call does not let them.
    pub fn publish(&self, source: Source, track: Arc<dyn Track>) -> Soon<Result<(), Trouble>> {
        self.queued(move |inner| async move {
            let device = {
                let known = inner.known.borrow();
                let ready = known.phase == Phase::Live && known.channel.is_some();
                let device = inner.options.device.clone().filter(|_| ready);
                if known.published.contains_key(&source) && device.is_some() {
                    return Ok(());
                }
                device.ok_or_else(unavailable)?
            };
            // Nothing converts: a device without a format of the call says so, and asks nothing.
            if !device.can_send(source.kind()) {
                return Err(Trouble::Refused(Refused::new(
                    "unsupported",
                    Some("unsupported_codec"),
                    "This device has no format calls use to send this.",
                )));
            }
            let published = inner.produce(source, track, false).await;
            inner.changed();
            published
        })
    }

    /// Stops publishing a source. Whoever captures it stops that.
    pub fn unpublish(&self, source: Source) -> Soon<Result<(), Trouble>> {
        self.queued(move |inner| async move {
            let Some(local) = inner.known.borrow_mut().published.remove(&source) else {
                return Ok(());
            };
            local.device.close();
            inner.changed();
            let producer = local.producer.borrow().clone();
            if !producer.is_empty() {
                let payload = json!({ "producer": producer });
                let _ = inner.ask(Method::CloseProducer, payload).await;
            }
            Ok(())
        })
    }

    /// Sends nothing of a source for now, at once.
    pub fn pause(&self, source: Source) -> Soon<Result<(), Trouble>> {
        self.queued(move |inner| async move {
            let Some(local) = inner.local(source).filter(|local| !local.paused.get()) else {
                return Ok(());
            };
            // Nothing more is sent from this moment, whatever becomes of the request.
            local.device.pause();
            local.paused.set(true);
            inner.changed();
            let producer = local.producer.borrow().clone();
            let open = inner.known.borrow().channel.is_some();
            if open && !producer.is_empty() {
                let payload = json!({ "producer": producer });
                inner.ask(Method::PauseProducer, payload).await?;
            }
            Ok(())
        })
    }

    /// Sends a muted source again, once the server agrees.
    pub fn resume(&self, source: Source) -> Soon<Result<(), Trouble>> {
        self.queued(move |inner| async move {
            let Some(local) = inner.local(source).filter(|local| local.paused.get()) else {
                return Ok(());
            };
            {
                let known = inner.known.borrow();
                if known.phase != Phase::Live || known.channel.is_none() {
                    return Err(unavailable());
                }
            }
            let producer = local.producer.borrow().clone();
            if !producer.is_empty() {
                let payload = json!({ "producer": producer });
                inner.ask(Method::ResumeProducer, payload).await?;
            }
            // It may have been stopped while the server was asked: then there is nothing to send again.
            let still = inner.local(source);
            if still.is_some_and(|still| Rc::ptr_eq(&still, &local)) {
                local.device.resume();
                local.paused.set(false);
                inner.changed();
            }
            Ok(())
        })
    }

    /// Sends another track from the same producer, as when another microphone is chosen.
    pub fn replace(&self, source: Source, track: Arc<dyn Track>) -> Soon<Result<(), Trouble>> {
        self.queued(move |inner| async move {
            let local = inner.local(source).ok_or_else(unavailable)?;
            local.device.replace(track.clone()).await?;
            *local.track.borrow_mut() = track;
            Ok(())
        })
    }

    /// Leaves the call's media and closes the session. Leaving the call itself is `rtc.call.leave`.
    pub fn leave(&self) -> Soon<()> {
        let inner = self.0.clone();
        let channel = {
            let mut known = inner.known.borrow_mut();
            known.left = true;
            known.phase = Phase::Ended;
            known.published.clear();
            known.channel.take()
        };
        inner.tear_down();
        inner.changed();
        Box::pin(async move {
            if let Some(channel) = channel {
                let _ = channel.line.request(Method::Leave, json!({})).await;
                channel.line.close();
            }
        })
    }

    fn queued<T: 'static, W: Future<Output = T> + 'static>(
        &self,
        work: impl FnOnce(Rc<Inner>) -> W + 'static,
    ) -> Soon<T> {
        let inner = self.0.clone();
        let steps = inner.steps.clone();
        Box::pin(steps.step(async move { work(inner).await }))
    }
}

impl Inner {
    fn changed(&self) {
        (self.options.tell)(Told::Changed);
    }
    fn number(&self) -> u64 {
        self.next.replace(self.next.get() + 1)
    }

    /// Does this after everything that is under way: negotiation is one thing after another.
    fn step<W: Future<Output = ()> + 'static>(
        self: &Rc<Self>,
        work: impl FnOnce(Rc<Self>) -> W + 'static,
    ) {
        let inner = self.clone();
        self.turns
            .spawn(self.steps.step(async move { work(inner).await }));
    }

    async fn ask(&self, method: Method, payload: Value) -> Result<Value, Refused> {
        let channel = self.known.borrow().channel.clone();
        let channel = channel.ok_or_else(lost)?;
        channel.line.request(method, payload).await
    }

    fn local(&self, source: Source) -> Option<Rc<Published>> {
        self.known.borrow().published.get(&source).cloned()
    }

    /// Closing a transport closes what was made on it, at the device as at the server.
    fn tear_down(&self) {
        let (recv, send) = {
            let mut known = self.known.borrow_mut();
            let timers: Vec<_> = known.restarting.drain().map(|(_, timer)| timer).collect();
            let waiting: Vec<_> = known.waiting.drain().map(|(_, timer)| timer).collect();
            for timer in timers.into_iter().chain(waiting) {
                self.turns.stop(timer);
            }
            known.links.clear();
            known.received.clear();
            known.playing.clear();
            known.given_up.clear();
            known.unfinished = false;
            (known.recv.take(), known.send.take())
        };
        if let Some(recv) = recv {
            recv.transport.close();
        }
        if let Some(send) = send {
            send.transport.close();
        }
    }

    async fn sending(self: &Rc<Self>) -> Result<Way<dyn Sends>, Trouble> {
        if let Some(send) = &self.known.borrow().send {
            return Ok(send.clone());
        }
        let device = self.options.device.clone().ok_or_else(unavailable)?;
        let payload = json!({ "direction": "send" });
        let mut answer = self.ask(Method::CreateTransport, payload).await?;
        let description: Transport = read(answer["transport"].take())?;
        let send = Way {
            transport: device.sending(&description, self.watching(&description.id))?,
            id: description.id,
        };
        self.known.borrow_mut().send = Some(send.clone());
        Ok(send)
    }

    /// Publishes a track: the device connects the sending transport when it first needs it, then asks for the
    /// producer.
    async fn produce(
        self: &Rc<Self>,
        source: Source,
        track: Arc<dyn Track>,
        paused: bool,
    ) -> Result<(), Trouble> {
        {
            let mut known = self.known.borrow_mut();
            known.made.remove(&source);
            if paused {
                known.start_paused.insert(source);
            } else {
                known.start_paused.remove(&source);
            }
        }
        let send = self.sending().await?;
        let formats = self.known.borrow().formats.clone();
        let made = send.transport.produce(track.clone(), source, formats);
        let device = made.await?;
        if paused {
            device.pause();
        }
        let mut known = self.known.borrow_mut();
        let producer = known.made.get(&source).cloned().unwrap_or_default();
        let published = Published {
            producer: RefCell::new(producer),
            device,
            track: RefCell::new(track),
            paused: Cell::new(paused),
        };
        known.published.insert(source, Rc::new(published));
        known.stopped.remove(&source);
        Ok(())
    }

    /// Sets the media up from a snapshot: the device, the receiving transport, every track, and what was published.
    async fn negotiate(self: &Rc<Self>, snapshot: Snapshot) -> Result<(), Trouble> {
        self.take(&snapshot);
        let Some(device) = self.options.device.clone() else {
            self.known.borrow_mut().phase = Phase::NoDevice;
            self.changed();
            return Ok(());
        };
        let own = self.known.borrow().capabilities.clone();
        let own = match own {
            Some(own) => own,
            None => device.load(&snapshot.router_rtp_capabilities).await?,
        };
        self.known.borrow_mut().capabilities = Some(own.clone());
        if !carries(&own, Kind::Audio) && !carries(&own, Kind::Video) {
            self.known.borrow_mut().phase = Phase::Unsupported;
            self.changed();
            return Ok(());
        }
        let payload = json!({ "direction": "recv", "rtpCapabilities": own });
        let mut answer = self.ask(Method::CreateTransport, payload).await?;
        let description: Transport = read(answer["transport"].take())?;
        let weak = Rc::downgrade(self);
        let held: Rc<dyn Fn()> = Rc::new(move || {
            if let Some(inner) = weak.upgrade() {
                inner.changed();
            }
        });
        let transport = device.receiving(&description, self.watching(&description.id), held)?;
        {
            let mut known = self.known.borrow_mut();
            known.recv = Some(Way {
                transport,
                id: description.id,
            });
            known.phase = Phase::Live;
        }
        self.changed();
        for producer in snapshot.producers {
            self.receive(producer, true).await;
        }
        // What this device was publishing is published again, muted if it was.
        let before = std::mem::take(&mut self.known.borrow_mut().published);
        for (source, local) in before {
            let track = local.track.borrow().clone();
            if self
                .produce(source, track, local.paused.get())
                .await
                .is_err()
            {
                let mut known = self.known.borrow_mut();
                known.stopped.insert(source, "failed".into());
            }
        }
        self.changed();
        Ok(())
    }

    /// Reads the call's media anew, once everything before it is done.
    fn sync(self: &Rc<Self>) {
        self.step(|inner| async move {
            let synced = async {
                let mut answer = inner.ask(Method::Sync, json!({})).await?;
                if answer["snapshot"].is_object() {
                    inner.negotiate(read(answer["snapshot"].take())?).await?;
                }
                Ok::<_, Trouble>(())
            };
            if let Err(trouble) = synced.await {
                inner.failed(&trouble);
            }
        });
    }

    fn failed(&self, trouble: &Trouble) {
        {
            let mut known = self.known.borrow_mut();
            if known.left || known.phase == Phase::Ended {
                return;
            }
            // A request that found the session gone ends it. Anything else leaves the call followed, without media.
            if trouble.because("stale_session") {
                known.phase = Phase::Ended;
                known.reason = Some(trouble.message().to_owned());
            }
        }
        self.changed();
    }
}

impl Known {
    /// How many videos of this source play.
    fn places(&self, source: Source) -> usize {
        self.playing
            .values()
            .filter(|playing| **playing == source)
            .count()
    }
    fn still(&self, producer: &str, number: u64) -> bool {
        let entry = self.received.get(producer);
        entry.is_some_and(|entry| entry.number == number)
    }
    fn current(&self, transport: &str) -> bool {
        self.recv.as_ref().is_some_and(|recv| recv.id == transport)
            || self.send.as_ref().is_some_and(|send| send.id == transport)
    }
    fn connection(&self, transport: &str) -> Option<Rc<dyn Connects>> {
        let recv = self.recv.as_ref().filter(|recv| recv.id == transport);
        let send = self.send.as_ref().filter(|send| send.id == transport);
        match (recv, send) {
            (Some(recv), _) => Some(recv.transport.clone()),
            (None, Some(send)) => Some(send.transport.clone()),
            (None, None) => None,
        }
    }
}

#[cfg(test)]
#[path = "session_tests.rs"]
mod tests;
