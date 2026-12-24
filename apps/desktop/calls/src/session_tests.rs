//! The session against a call a test plays and a device that makes no connection: what is asked of the server, in
//! which order, and what the person is told. The scenarios are those of the page's `session.test.ts`.

use super::*;
use crate::{
    contract::Source::{Camera, Microphone, Screen},
    engine::{Frame, Tell, Watch},
    rtp::Codec,
};
use serde_json::json;

fn seconds(seconds: u64) -> Duration {
    Duration::from_secs(seconds)
}
fn producer(id: &str, source: Source, endpoint: &str) -> Producer {
    Producer {
        id: id.into(),
        participant: format!("p-{endpoint}"),
        endpoint: endpoint.into(),
        source,
        kind: source.kind(),
        paused: false,
    }
}
fn bob(id: &str, source: Source) -> Producer {
    producer(id, source, "bob-desk")
}
fn paused(mut producer: Producer) -> Producer {
    producer.paused = true;
    producer
}
fn formats(names: &[&str]) -> Capabilities {
    let codecs = names.iter().map(|name| Codec {
        kind: crate::rtp::kind_of(name).unwrap(),
        mime_type: (*name).into(),
        ..Codec::default()
    });
    Capabilities {
        codecs: codecs.collect(),
        ..Capabilities::default()
    }
}
const ALL: &[&str] = &["audio/opus", "video/VP8", "video/H264"];

struct Named(String);
impl Track for Named {
    fn id(&self) -> String {
        self.0.clone()
    }
    fn kind(&self) -> Kind {
        Kind::Audio
    }
    fn enabled(&self) -> bool {
        true
    }
    fn enable(&self, _: bool) {}
    fn size(&self) -> Option<(u32, u32)> {
        None
    }
    fn level(&self) -> f32 {
        0.
    }
    fn stop(&self) {
        panic!("a track is its owner's");
    }
    fn ended(&self) -> bool {
        false
    }
    fn on_ended(&self, _: Tell<()>) {}
    fn watch(&self, _: Tell<Frame>) -> Watch {
        Watch::none()
    }
}
fn track(id: &str) -> Arc<dyn Track> {
    Arc::new(Named(id.into()))
}

type Says = Rc<dyn Fn(Said)>;

/// The call as the server would answer it, the device that is used, and everything both were asked, in order.
#[derive(Default)]
struct World {
    asked: RefCell<Vec<String>>,
    did: RefCell<Vec<String>>,
    refuse: RefCell<HashMap<String, Refused>>,
    opened: RefCell<Vec<Value>>,
    epoch: Cell<u64>,
    version: Cell<u64>,
    producers: RefCell<Vec<Producer>>,
    transports: RefCell<Vec<String>>,
    made: Cell<u32>,
    tell: RefCell<Option<Says>>,
    handlers: RefCell<HashMap<String, Rc<dyn Handlers>>>,
    held: Cell<bool>,
    refresh: RefCell<Option<Rc<dyn Fn()>>>,
    cannot_consume: Cell<Option<&'static str>>,
    cannot_restart: Cell<bool>,
    told: RefCell<Vec<Told>>,
    rejoins: Cell<u32>,
    gone: Cell<bool>,
    formats: RefCell<Capabilities>,
    /// What the server says every device of the call can use.
    shared: RefCell<Vec<&'static str>>,
    /// The connection is lost when a producer is asked for.
    cuts: Cell<bool>,
    /// The formats of what is no longer sent.
    closed: RefCell<Vec<&'static str>>,
    /// What happens on the server right before a producer is closed there.
    before_close: RefCell<Vec<Change>>,
}

struct Server(Rc<World>, Cell<u64>);
impl Line for Server {
    fn request(&self, method: Method, payload: Value) -> Soon<Result<Value, Refused>> {
        let world = &self.0;
        let text = |name: &str| payload[name].as_str().map(str::to_owned);
        let onto = text("transport")
            .filter(|_| matches!(method, Method::ConnectTransport | Method::RestartIce));
        let muted = (payload["paused"] == true).then(|| "paused".to_owned());
        let words = [
            Some(method.name().to_owned()),
            text("direction"),
            text("source"),
            muted,
            text("producer").or(text("consumer")).or(onto),
        ];
        let what = words.into_iter().flatten().collect::<Vec<_>>().join(" ");
        world.asked.borrow_mut().push(match self.1.get() {
            1 => what.clone(),
            epoch => format!("{what} @{epoch}"),
        });
        let refuse = world.refuse.borrow();
        let mut refused = refuse.get(&what).or(refuse.get(method.name())).cloned();
        if method == Method::CreateProducer && world.cuts.take() {
            refused = Some(lost());
            let tell = world.tell.borrow().clone().unwrap();
            tell(Said::Closed(None));
        }
        if method == Method::CloseProducer && !world.before_close.borrow().is_empty() {
            world.version.set(world.version.get() + 1);
            let tell = world.tell.borrow().clone().unwrap();
            tell(Said::Changes {
                version: world.version.get(),
                changes: world.before_close.take(),
            });
        }
        let answer = match (refused, method) {
            (Some(refused), _) => Err(refused),
            (None, Method::Open) => {
                world.opened.borrow_mut().push(payload.clone());
                Ok(world.snapshot())
            }
            (None, Method::Sync) => Ok(json!({ "snapshot": world.snapshot() })),
            (None, Method::CreateTransport) => {
                let id = format!("{}-{}", text("direction").unwrap(), world.number());
                world.transports.borrow_mut().push(id.clone());
                Ok(
                    json!({ "transport": { "id": id, "iceParameters": {}, "iceCandidates": [], "dtlsParameters": {} } }),
                )
            }
            (None, Method::CreateProducer) => {
                let id = format!("mine-{}-{}", text("source").unwrap(), world.number());
                Ok(json!({ "producer": id }))
            }
            (None, Method::CreateConsumer) => {
                let producers = world.producers.borrow();
                let wanted = text("producer").unwrap();
                let of = producers.iter().find(|it| it.id == wanted).unwrap();
                Ok(json!({ "consumer": {
                    "id": format!("c-{}", of.id), "producer": of.id, "source": of.source, "kind": of.kind, "rtpParameters": {},
                } }))
            }
            (None, Method::RestartIce) => Ok(json!({
                "iceParameters": { "usernameFragment": format!("fresh-{}", text("transport").unwrap()) },
                "iceServers": [{ "urls": ["turn:turn.test"], "username": "9999", "credential": "c" }],
            })),
            _ => Ok(json!({})),
        };
        Box::pin(std::future::ready(answer))
    }
    fn follow(&self, epoch: u64) {
        self.1.set(epoch);
    }
    fn close(&self) {}
}

impl World {
    fn number(&self) -> u32 {
        self.made.set(self.made.get() + 1);
        self.made.get()
    }
    fn snapshot(&self) -> Value {
        let own: Vec<_> = self
            .transports
            .borrow()
            .iter()
            .map(|id| json!({ "id": id }))
            .collect();
        json!({
            "you": { "actions": ["media.publishAudio"] }, "producers": *self.producers.borrow(),
            "own": { "transports": own }, "mediaEpoch": self.epoch.get(), "mediaVersion": self.version.get(),
            "codecs": { "audio": ["audio/opus"], "video": *self.shared.borrow() },
        })
    }
    fn did(&self, what: impl Into<String>) {
        self.did.borrow_mut().push(what.into());
    }
}

/// A device that connects a transport the first time it is used, as the library does, and makes no connection.
struct Pretended(Rc<World>);
struct Way {
    world: Rc<World>,
    id: String,
    handlers: Rc<dyn Handlers>,
    connected: Rc<Cell<bool>>,
}
struct Sending(Rc<World>, Source, &'static str);
struct Receiving(Rc<World>, String, Source);

impl Device for Pretended {
    fn load(&self, _: &Capabilities) -> Soon<Result<Capabilities, Trouble>> {
        self.0.did("load");
        Box::pin(std::future::ready(Ok(self.0.formats.borrow().clone())))
    }
    fn can_send(&self, kind: Kind) -> bool {
        carries(&self.0.formats.borrow(), kind)
    }
    fn sends(&self, format: &str) -> bool {
        let own = self.0.formats.borrow();
        let mut own = own.codecs.iter();
        own.any(|codec| codec.mime_type.eq_ignore_ascii_case(format))
    }
    fn relay(&self) -> bool {
        false
    }
    fn sending(
        &self,
        description: &Transport,
        handlers: Rc<dyn Handlers>,
    ) -> Result<Rc<dyn Sends>, Trouble> {
        Ok(Rc::new(self.way(description, handlers)))
    }
    fn receiving(
        &self,
        description: &Transport,
        handlers: Rc<dyn Handlers>,
        held: Rc<dyn Fn()>,
    ) -> Result<Rc<dyn Receives>, Trouble> {
        *self.0.refresh.borrow_mut() = Some(held);
        Ok(Rc::new(self.way(description, handlers)))
    }
}
impl Pretended {
    fn way(&self, description: &Transport, handlers: Rc<dyn Handlers>) -> Way {
        let id = description.id.clone();
        let mut all = self.0.handlers.borrow_mut();
        all.insert(id.clone(), handlers.clone());
        Way {
            world: self.0.clone(),
            id,
            handlers,
            connected: Rc::default(),
        }
    }
}
impl Way {
    fn connect(&self) -> Soon<Result<(), Trouble>> {
        if self.connected.replace(true) {
            return Box::pin(std::future::ready(Ok(())));
        }
        self.handlers.connect(Dtls::default())
    }
}
impl Connects for Way {
    fn restart(&self, ice: Ice, servers: Option<Vec<IceServer>>) -> Soon<Result<(), Trouble>> {
        let name = servers.and_then(|servers| servers[0].username.clone());
        let name = name.unwrap_or_default();
        let done = if self.world.cannot_restart.get() {
            Err(Trouble::Failed("it could not restart".into()))
        } else {
            let fresh = &ice.username_fragment;
            self.world
                .did(format!("restart {} {fresh} {name}", self.id));
            Ok(())
        };
        Box::pin(std::future::ready(done))
    }
    fn close(&self) {
        self.world.did(format!("close {}", self.id));
    }
}
impl Sends for Way {
    fn produce(
        &self,
        track: Arc<dyn Track>,
        source: Source,
        formats: Vec<String>,
    ) -> Soon<Result<Rc<dyn Produces>, Trouble>> {
        let (world, handlers, connect) =
            (self.world.clone(), self.handlers.clone(), self.connect());
        Box::pin(async move {
            connect.await?;
            handlers.produce(source, Sent::default()).await?;
            // The best one there is, as a strong computer does.
            let sharp = formats.is_empty() || formats.contains(&"video/h264".to_owned());
            let format = if sharp { "video/H264" } else { "video/VP8" };
            world.did(format!("send {} {}", source.name(), track.id()));
            Ok(Rc::new(Sending(world, source, format)) as Rc<dyn Produces>)
        })
    }
}
impl Receives for Way {
    fn consume(&self, consumer: Consumer) -> Soon<Result<Rc<dyn Consumes>, Trouble>> {
        if self.world.cannot_consume.get() == Some(consumer.producer.as_str()) {
            return Box::pin(std::future::ready(Err(Trouble::Unsupported)));
        }
        let (world, connect) = (self.world.clone(), self.connect());
        Box::pin(async move {
            connect.await?;
            world.did(format!("track {}", consumer.producer));
            let made = Receiving(world, consumer.producer, consumer.source);
            Ok(Rc::new(made) as Rc<dyn Consumes>)
        })
    }
}
impl Produces for Sending {
    fn format(&self) -> String {
        self.2.to_owned()
    }
    fn pause(&self) {
        self.0.did(format!("pause {}", self.1.name()));
    }
    fn resume(&self) {
        self.0.did(format!("resume {}", self.1.name()));
    }
    fn replace(&self, track: Arc<dyn Track>) -> Soon<Result<(), Trouble>> {
        let source = self.1.name();
        self.0.did(format!("replace {source} {}", track.id()));
        Box::pin(std::future::ready(Ok(())))
    }
    fn close(&self) {
        self.0.did(format!("stop {}", self.1.name()));
        self.0.closed.borrow_mut().push(self.2);
    }
}
impl Consumes for Receiving {
    fn track(&self) -> Arc<dyn Track> {
        track(&self.1)
    }
    fn held(&self) -> bool {
        self.2 == Camera && self.0.held.get()
    }
    fn close(&self) {
        self.0.did(format!("drop {}", self.1));
    }
}

struct Call {
    world: Rc<World>,
    turns: Turns,
    media: Session,
}
impl Call {
    fn new(producers: Vec<Producer>) -> Self {
        Self::with(producers, true, ALL, |_| {})
    }
    fn with(
        producers: Vec<Producer>,
        device: bool,
        own: &[&str],
        set: impl FnOnce(&World),
    ) -> Self {
        let world = Rc::new(World::default());
        world.epoch.set(1);
        world.version.set(5);
        *world.producers.borrow_mut() = producers;
        *world.formats.borrow_mut() = formats(own);
        set(&world);
        let turns = Turns::played();
        let (dials, rejoins, tells) = (world.clone(), world.clone(), world.clone());
        let media = Session::start(
            &turns,
            Options {
                place: Place {
                    call: "call".into(),
                    endpoint: "ada-desk".into(),
                    epoch: 1,
                },
                grant: "grant-1".into(),
                device: device.then(|| Rc::new(Pretended(world.clone())) as Rc<dyn Device>),
                dial: Rc::new(move |place, tell| {
                    *dials.tell.borrow_mut() = Some(tell);
                    Rc::new(Server(dials.clone(), Cell::new(place.epoch)))
                }),
                rejoin: Rc::new(move || {
                    rejoins.rejoins.set(rejoins.rejoins.get() + 1);
                    let again = ("grant-2".to_owned(), rejoins.epoch.get());
                    let again = (!rejoins.gone.get()).then_some(again);
                    Box::pin(std::future::ready(Ok(again)))
                }),
                tell: Rc::new(move |told| tells.told.borrow_mut().push(told)),
                waits: Waits::default(),
            },
        );
        turns.settle();
        Self {
            world,
            turns,
            media,
        }
    }
    fn say(&self, changes: &[Change]) {
        self.world.version.set(self.world.version.get() + 1);
        let tell = self.world.tell.borrow().clone().unwrap();
        tell(Said::Changes {
            version: self.world.version.get(),
            changes: changes.to_vec(),
        });
    }
    fn drop(&self, refused: Option<Refused>) {
        let tell = self.world.tell.borrow().clone().unwrap();
        tell(Said::Closed(refused));
    }
    fn link(&self, transport: &str, link: Link) {
        let handlers = self.world.handlers.borrow()[transport].clone();
        handlers.state(link);
    }
    fn done<T: 'static>(&self, work: Soon<T>) -> T {
        self.turns.run(work)
    }
    fn publish(&self, source: Source, id: &str) -> Result<(), Trouble> {
        self.done(self.media.publish(source, track(id)))
    }
    fn asked(&self) -> Vec<String> {
        self.world.asked.borrow().clone()
    }
    fn did(&self) -> Vec<String> {
        self.world.did.borrow().clone()
    }
    fn count(&self) -> usize {
        self.world.asked.borrow().len()
    }
    fn phase(&self) -> Phase {
        self.media.media().phase
    }
    /// Each of the others' tracks, with what is received of it or why nothing is.
    fn remote(&self) -> Vec<(String, bool, Option<Problem>)> {
        let remote = self.media.media().remote.into_iter();
        remote
            .map(|it| (it.producer.id, it.track.is_some(), it.problem))
            .collect()
    }
    fn local(&self) -> Vec<(Source, bool)> {
        let local = self.media.media().local.into_iter();
        local.map(|(source, it)| (source, it.paused)).collect()
    }
    fn mine(&self, source: Source) -> String {
        self.media.media().local[&source].producer.clone()
    }
    fn playing(&self) -> Vec<String> {
        let shown = self.remote().into_iter().filter(|(_, there, _)| *there);
        shown.map(|(id, _, _)| id).collect()
    }
    fn placed_again(&self) {
        self.world.epoch.set(2);
        self.world.transports.borrow_mut().clear();
        self.say(&[Change::Epoch { media_epoch: 2 }]);
    }
}
fn added(producer: Producer) -> Change {
    Change::Producer { producer }
}
fn removed(id: &str, reason: &str) -> Change {
    Change::Removed {
        producer: id.into(),
        reason: reason.into(),
    }
}
fn refused(code: &str, reason: Option<&str>, message: &str) -> Refused {
    Refused::new(code, reason, message)
}

#[test]
fn a_consumer_resumes_only_once_its_track_is_there() {
    let call = Call::new(vec![
        bob("mic", Microphone),
        bob("cam", Camera),
        producer("own", Microphone, "ada-desk"),
    ]);
    assert_eq!(
        call.asked(),
        [
            "session.open",
            "transport.create recv",
            "consumer.create mic",
            "transport.connect recv-1",
            "consumer.resume c-mic",
            "consumer.create cam",
            "consumer.resume c-cam",
        ]
    );
    assert_eq!(call.did(), ["load", "track mic", "track cam"]);
    assert_eq!(*call.world.opened.borrow(), [json!({ "grant": "grant-1" })]);
    assert_eq!(call.phase(), Phase::Live);
    assert_eq!(call.playing(), ["mic", "cam"]);
    assert_eq!(
        call.media.media().producers.len(),
        3,
        "one's own is listed, not received"
    );

    // Publishing: the sending transport, its connection when it is first needed, then the producer.
    call.publish(Microphone, "local").unwrap();
    call.publish(Microphone, "local").unwrap();
    assert_eq!(
        call.asked()[7..],
        [
            "transport.create send",
            "transport.connect send-2",
            "producer.create microphone"
        ]
    );
    assert_eq!(call.mine(Microphone), "mine-microphone-3");
    // A track that comes later is received the same way; one that goes is dropped at the device too.
    call.world
        .producers
        .borrow_mut()
        .push(bob("screen", Screen));
    call.say(&[added(bob("screen", Screen))]);
    call.turns.settle();
    assert_eq!(
        call.asked()[10..],
        ["consumer.create screen", "consumer.resume c-screen"]
    );
    call.say(&[
        removed("cam", "closed"),
        Change::ConsumerClosed {
            consumer: "c-mic".into(),
            producer: "mic".into(),
        },
    ]);
    assert_eq!(call.playing(), ["screen"]);
    assert!(
        call.did()
            .ends_with(&["drop cam".into(), "drop mic".into()])
    );
    call.done(call.media.unpublish(Microphone)).unwrap();
    assert!(call.local().is_empty());
    assert_eq!(
        call.asked().last().unwrap(),
        "producer.close mine-microphone-3"
    );
    assert_eq!(call.did().last().unwrap(), "stop microphone");
    call.done(call.media.leave());
    assert_eq!(call.phase(), Phase::Ended);
    assert_eq!(call.asked().last().unwrap(), "session.leave");
}

#[test]
fn what_a_device_cannot_use_is_said_and_never_asked_for() {
    let call = Call::with(
        vec![bob("mic", Microphone), bob("cam", Camera)],
        true,
        ALL,
        |world| {
            let none = refused("unsupported", Some("unsupported_codec"), "None.");
            let mut refuse = world.refuse.borrow_mut();
            refuse.insert("consumer.create cam".into(), none);
        },
    );
    let unsupported = Some(Problem::UnsupportedCodec);
    assert_eq!(
        call.remote(),
        [
            ("mic".into(), true, None),
            ("cam".into(), false, unsupported)
        ]
    );
    assert!(!call.asked().contains(&"consumer.resume c-cam".into()));

    // A device with none of a call's formats asks for nothing.
    let old = Call::with(
        vec![bob("mic", Microphone)],
        true,
        &["audio/PCMU", "video/AV1"],
        |_| {},
    );
    assert_eq!(old.phase(), Phase::Unsupported);
    assert_eq!(old.asked(), ["session.open"]);
    let trouble = old.publish(Microphone, "local").unwrap_err();
    assert!(trouble.because("media_unavailable"));

    // A client that carries no media follows the call: it knows who publishes what.
    let bare = Call::with(vec![bob("mic", Microphone)], false, ALL, |_| {});
    bare.say(&[added(bob("cam", Camera))]);
    bare.turns.settle();
    assert_eq!(bare.phase(), Phase::NoDevice);
    assert_eq!(bare.media.media().producers.len(), 2);
    assert_eq!(bare.asked(), ["session.open"]);

    // The library refuses a track the server let through: no consumer stays behind.
    let call = Call::with(
        vec![bob("mic", Microphone), bob("cam", Camera)],
        true,
        ALL,
        |world| world.cannot_consume.set(Some("cam")),
    );
    assert_eq!(call.remote()[1], ("cam".into(), false, unsupported));
    let about: Vec<_> = call
        .asked()
        .into_iter()
        .filter(|it| it.contains("c-cam"))
        .collect();
    assert_eq!(about, ["consumer.close c-cam"]);

    // Without a picture format a camera is not published, and nothing is asked for it.
    let voice = Call::with(vec![], true, &["audio/opus"], |_| {});
    let before = voice.count();
    assert!(
        voice
            .publish(Camera, "local")
            .unwrap_err()
            .because("unsupported_codec")
    );
    assert_eq!(voice.count(), before);
    voice.publish(Microphone, "local").unwrap();
    assert_eq!(voice.local(), [(Microphone, false)]);
}

#[test]
fn what_a_host_stopped_is_gone_and_turning_it_on_again_may_be_refused() {
    let call = Call::new(vec![]);
    call.publish(Microphone, "local").unwrap();
    let mine = call.mine(Microphone);
    call.say(&[added(producer(&mine, Microphone, "ada-desk"))]);
    call.say(&[removed(&mine, "stopped"), Change::Call]);
    assert!(call.local().is_empty());
    assert_eq!(call.media.media().stopped[&Microphone], "stopped");
    assert_eq!(call.did().last().unwrap(), "stop microphone");
    assert!(call.world.told.borrow().contains(&Told::Call));
    let no = refused("forbidden", Some("stopped"), "A host stopped this.");
    call.world
        .refuse
        .borrow_mut()
        .insert("producer.create".into(), no);
    let trouble = call.publish(Microphone, "local").unwrap_err();
    assert_eq!(trouble.message(), "A host stopped this.");
    assert_eq!(call.media.media().stopped[&Microphone], "stopped");
    call.world.refuse.borrow_mut().clear();
    call.publish(Microphone, "local").unwrap();
    assert!(call.media.media().stopped.is_empty());
}

#[test]
fn media_that_was_placed_again_is_set_up_again_and_a_lost_connection_resumes() {
    let call = Call::new(vec![bob("mic", Microphone)]);
    call.publish(Camera, "local").unwrap();
    let before = call.count();
    *call.world.producers.borrow_mut() = vec![bob("mic-2", Microphone)];
    call.placed_again();
    assert_eq!(call.phase(), Phase::Reconnecting);
    call.turns.settle();
    assert_eq!(
        call.asked()[before..],
        [
            "session.sync @2",
            "transport.create recv @2",
            "consumer.create mic-2 @2",
            "transport.connect recv-4 @2",
            "consumer.resume c-mic-2 @2",
            "transport.create send @2",
            "transport.connect send-5 @2",
            "producer.create camera @2",
        ]
    );
    assert!(call.did().contains(&"close recv-1".into()));
    assert!(call.did().contains(&"close send-2".into()));
    assert_eq!(
        (call.phase(), call.local()),
        (Phase::Live, vec![(Camera, false)])
    );
    assert_eq!(call.playing(), ["mic-2"]);

    // The connection is lost: the endpoint joins again and resumes with what it kept.
    let kept = call.count();
    call.world.producers.borrow_mut().push(bob("late", Screen));
    call.drop(None);
    assert_eq!(call.phase(), Phase::Reconnecting);
    call.turns.pass(seconds(1));
    let last = call.world.opened.borrow().last().cloned();
    assert_eq!(last, Some(json!({ "grant": "grant-2", "resume": true })));
    assert_eq!(
        call.asked()[kept..],
        [
            "session.open @2",
            "consumer.create late @2",
            "consumer.resume c-late @2"
        ]
    );
    assert_eq!((call.phase(), call.playing().len()), (Phase::Live, 2));

    // The server ends the session: there is no coming back, and the reason is the server's.
    call.drop(Some(refused(
        "forbidden",
        Some("stale_session"),
        "Taken over.",
    )));
    call.turns.pass(seconds(60));
    let media = call.media.media();
    assert_eq!(
        (media.phase, media.reason.as_deref()),
        (Phase::Ended, Some("Taken over."))
    );
    assert_eq!(call.world.opened.borrow().len(), 2);

    // Where joining again is refused, the session ends after it was tried.
    let gone = Call::with(vec![], true, ALL, |world| world.gone.set(true));
    gone.drop(None);
    gone.turns.pass(seconds(60));
    assert_eq!((gone.phase(), gone.world.rejoins.get()), (Phase::Ended, 1));
}

#[test]
fn muting_is_done_at_once_and_unmuting_when_the_server_agrees() {
    let call = Call::new(vec![]);
    call.publish(Microphone, "local").unwrap();
    let mine = call.mine(Microphone);
    call.done(call.media.pause(Microphone)).unwrap();
    call.done(call.media.pause(Microphone)).unwrap();
    let pauses = call
        .asked()
        .into_iter()
        .filter(|it| it.starts_with("producer.pause"));
    assert_eq!(
        pauses.collect::<Vec<_>>(),
        [format!("producer.pause {mine}")]
    );
    assert_eq!(call.did().last().unwrap(), "pause microphone");
    // An older word of the server's does not unmute it.
    call.say(&[added(producer(&mine, Microphone, "ada-desk"))]);
    assert_eq!(call.local(), [(Microphone, true)]);
    let no = refused("forbidden", None, "The rules do not let you.");
    call.world
        .refuse
        .borrow_mut()
        .insert("producer.resume".into(), no);
    assert!(call.done(call.media.resume(Microphone)).is_err());
    assert_eq!(call.did().last().unwrap(), "pause microphone");
    assert_eq!(call.local(), [(Microphone, true)]);
    call.world.refuse.borrow_mut().clear();
    call.done(call.media.resume(Microphone)).unwrap();
    assert_eq!(call.did().last().unwrap(), "resume microphone");
    assert_eq!(call.local(), [(Microphone, false)]);

    // Another camera: another track, the same producer, and nothing asked of the server.
    call.publish(Camera, "front").unwrap();
    let (camera, before) = (call.mine(Camera), call.count());
    call.done(call.media.replace(Camera, track("back")))
        .unwrap();
    assert_eq!(call.did().last().unwrap(), "replace camera back");
    assert_eq!((call.mine(Camera), call.count()), (camera, before));
    assert!(
        call.done(call.media.replace(Screen, track("none")))
            .is_err()
    );

    // The media is placed again: what was muted goes out muted, and the camera with the track it has now.
    call.done(call.media.pause(Microphone)).unwrap();
    call.placed_again();
    call.turns.settle();
    let made = call
        .asked()
        .into_iter()
        .filter(|it| it.starts_with("producer.create") && it.ends_with("@2"));
    assert_eq!(
        made.collect::<Vec<_>>(),
        [
            "producer.create microphone paused @2",
            "producer.create camera @2"
        ]
    );
    let did = call.did();
    assert_eq!(
        did[did.len() - 3..],
        [
            "send microphone local",
            "pause microphone",
            "send camera back"
        ]
    );
    assert_eq!(call.local(), [(Microphone, true), (Camera, false)]);
}

#[test]
fn a_connection_that_failed_is_restarted_in_place_and_set_up_anew_only_when_that_fails() {
    let call = Call::new(vec![bob("mic", Microphone)]);
    call.publish(Microphone, "local").unwrap();
    let (opened, before) = (call.world.opened.borrow().len(), call.count());
    call.link("recv-1", Link::Failed);
    assert_eq!(call.phase(), Phase::Reconnecting);
    call.turns.settle();
    assert_eq!(call.asked()[before..], ["transport.restartIce recv-1"]);
    assert_eq!(
        call.did().last().unwrap(),
        "restart recv-1 fresh-recv-1 9999"
    );
    call.link("recv-1", Link::Connected);
    assert_eq!((call.phase(), call.playing().len()), (Phase::Live, 1));
    assert_eq!(call.world.opened.borrow().len(), opened, "no new session");

    // One that is disconnected for a moment is left alone; one that stays so is restarted.
    let restarts = || {
        call.did()
            .into_iter()
            .filter(|it| it.starts_with("restart"))
            .count()
    };
    call.link("send-2", Link::Disconnected);
    call.turns.pass(seconds(1));
    call.link("send-2", Link::Connected);
    call.turns.pass(seconds(5));
    assert_eq!(restarts(), 1);
    call.link("send-2", Link::Disconnected);
    call.turns.pass(seconds(2));
    assert_eq!(
        call.did().last().unwrap(),
        "restart send-2 fresh-send-2 9999"
    );
    call.link("send-2", Link::Connected);
    assert_eq!(call.phase(), Phase::Live);

    // A restart that does not bring it back within its wait gives way to setting everything up anew.
    call.world.transports.borrow_mut().clear();
    call.link("recv-1", Link::Failed);
    call.turns.pass(seconds(11));
    let last = call.world.opened.borrow().last().cloned();
    assert_eq!(
        last,
        Some(json!({ "grant": "grant-2" })),
        "opened without resuming"
    );
    assert_eq!(call.world.opened.borrow().len(), opened + 1);
    assert!(call.did().contains(&"close recv-1".into()));
    assert_eq!(
        (call.phase(), call.local()),
        (Phase::Live, vec![(Microphone, false)])
    );

    // A library that cannot restart sets up anew at once. What was given up already has nothing left to fail.
    call.turns.pass(seconds(61));
    call.world.cannot_restart.set(true);
    call.world.transports.borrow_mut().clear();
    let recv = call.asked().iter().rev().find_map(|it| {
        it.strip_prefix("transport.connect recv")
            .map(|rest| format!("recv{rest}"))
    });
    call.link(&recv.unwrap(), Link::Failed);
    call.turns.pass(seconds(1));
    assert_eq!(call.world.opened.borrow().len(), opened + 2);
    call.link("recv-1", Link::Failed);
    call.turns.pass(seconds(20));
    assert_eq!(call.world.opened.borrow().len(), opened + 2);
}

#[test]
fn a_network_that_lets_no_media_through_ends_the_session_after_three_tries_in_a_minute() {
    let fail = |apart: Duration| {
        let call = Call::with(vec![], true, ALL, |world| world.cannot_restart.set(true));
        for _ in 0..5 {
            if call.phase() == Phase::Ended {
                break;
            }
            let recv = call.world.transports.borrow().last().cloned().unwrap();
            call.world.transports.borrow_mut().clear();
            call.link(&recv, Link::Failed);
            call.turns.pass(seconds(1) + apart);
        }
        (call.phase(), call.world.opened.borrow().len())
    };
    assert_eq!(fail(Duration::ZERO), (Phase::Ended, 4));
    assert_eq!(
        fail(seconds(61)),
        (Phase::Live, 6),
        "far apart, each is tried"
    );
}

#[test]
fn a_hundred_muted_people_cost_nothing_until_they_speak() {
    let muted = |at: usize| {
        let mic = producer(&format!("mic-{at}"), Microphone, &format!("seat-{at}"));
        paused(mic)
    };
    let call = Call::new((0..100).map(muted).collect());
    let consumers = || {
        let asked = call.asked().into_iter();
        asked
            .filter(|it| it.starts_with("consumer."))
            .collect::<Vec<_>>()
    };
    assert_eq!(call.remote().len(), 100);
    assert!(consumers().is_empty());
    let speaks = Producer {
        paused: false,
        ..muted(42)
    };
    call.say(&[added(speaks.clone())]);
    call.turns.settle();
    call.say(&[added(muted(42)), added(speaks)]);
    call.turns.settle();
    assert_eq!(
        consumers(),
        ["consumer.create mic-42", "consumer.resume c-mic-42"]
    );
}

#[test]
fn a_camera_that_leaves_a_full_grid_admits_the_next_one() {
    let camera = |at: usize| producer(&format!("cam-{at}"), Camera, &format!("seat-{at}"));
    let mut all: Vec<_> = (0..VIDEOS + 2).map(camera).collect();
    all.push(bob("slides", Screen));
    let call = Call::new(all);
    let shown = |from: usize, to: usize| {
        let mut names: Vec<_> = (from..to).map(|at| format!("cam-{at}")).collect();
        names.push("slides".into());
        names
    };
    assert_eq!(call.playing(), shown(0, VIDEOS));
    // One that pauses for a moment keeps its place and its consumer.
    for now in [paused(camera(2)), camera(2)] {
        call.say(&[added(now)]);
        call.turns.settle();
    }
    assert_eq!(call.playing(), shown(0, VIDEOS));
    let times = |what: &str| call.asked().iter().filter(|it| *it == what).count();
    assert_eq!(times("consumer.create cam-2"), 1);
    call.say(&[removed("cam-0", "closed")]);
    call.turns.settle();
    assert_eq!(call.playing(), shown(1, VIDEOS + 1));
    // One that waits muted is not admitted before it shows something.
    let last = VIDEOS + 1;
    call.say(&[added(paused(camera(last)))]);
    call.say(&[removed("cam-1", "closed")]);
    call.turns.settle();
    assert_eq!(call.playing(), shown(2, VIDEOS + 1));
    call.say(&[added(camera(last))]);
    call.turns.settle();
    assert_eq!(call.playing(), shown(2, VIDEOS + 2));
    assert_eq!(times("consumer.create slides"), 1);
}

#[test]
fn a_picture_on_hold_comes_back_without_asking_the_server() {
    let call = Call::new(vec![
        bob("mic", Microphone),
        bob("cam", Camera),
        bob("slides", Screen),
    ]);
    let (asked, told) = (call.count(), call.world.told.borrow().len());
    let refresh = call.world.refresh.borrow().clone().unwrap();
    call.world.held.set(true);
    refresh();
    assert_eq!(call.playing(), ["mic", "slides"], "what is shared stays");
    call.world.held.set(false);
    refresh();
    assert_eq!(call.playing(), ["mic", "cam", "slides"]);
    assert_eq!(
        (call.count(), call.world.told.borrow().len()),
        (asked, told + 2)
    );
}

#[path = "session/formats_tests.rs"]
mod formats;
