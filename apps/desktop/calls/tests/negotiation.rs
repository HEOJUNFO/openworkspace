//! The media device against the page's, call by call: `scripts/desktop-negotiation.ts` wrote down what the page's
//! device asked of the browser and of the server through a call, and what the browser answered. This device is given the
//! same answers and must ask the same.

use ows_calls::{
    contract::{Consumer, Dtls, Ice, IceServer, Source, Transport},
    device::{Handlers, MediaDevice, MediaTransport, Produced, Received, Trouble},
    engine::*,
    rtp::{Capabilities, Encoding, Kind, Sent},
    run::Turns,
    signaling::Soon,
};
use serde_json::{Value, json};
use std::{
    cell::RefCell,
    collections::HashMap,
    rc::Rc,
    sync::{Arc, Mutex},
};

/// What was written down, and how far it has been played.
struct Script {
    rows: Vec<Value>,
    at: usize,
}
type Shared = Arc<Mutex<Script>>;

fn next(script: &Shared, what: &str, name: &str) -> Value {
    let mut script = script.lock().unwrap();
    let at = script.at;
    let row = script.rows.get(at).cloned().unwrap_or_default();
    assert_eq!(row[what], name, "row {at} is {}", short(&row));
    script.at += 1;
    row
}
fn short(row: &Value) -> String {
    row.to_string().chars().take(200).collect()
}
fn ready<T: Send + 'static>(value: T) -> Later<T> {
    Box::pin(std::future::ready(Ok(value)))
}
fn read<T: serde::de::DeserializeOwned>(value: &Value) -> T {
    serde_json::from_value(value.clone()).unwrap_or_else(|error| panic!("{error}: {value}"))
}

struct Played(Shared);
impl Engine for Played {
    fn connection(
        &self,
        servers: &[IceServer],
        relay_only: bool,
        _told: Tell<State>,
    ) -> Result<Arc<dyn Connection>, Failure> {
        let row = next(&self.0, "call", "new");
        assert_eq!(read::<Vec<IceServer>>(&row["servers"]), servers);
        assert_eq!(row["policy"] == "relay", relay_only);
        Ok(Arc::new(Line {
            script: self.0.clone(),
            local: Mutex::default(),
            sections: Arc::default(),
        }))
    }
    fn devices(&self) -> Vec<Device> {
        vec![]
    }
    fn on_devices(&self, _: Tell<()>) -> Watch {
        Watch::none()
    }
    fn screens(&self) -> Later<Vec<Shareable>> {
        ready(vec![])
    }
    fn microphone(&self, _: Microphone) -> Later<Arc<dyn Track>> {
        unreachable!()
    }
    fn camera(&self, _: Camera) -> Later<Arc<dyn Track>> {
        unreachable!()
    }
    fn screen(&self, _: Screen) -> Later<ows_calls::engine::Shared> {
        unreachable!()
    }
    fn speaker(&self, _: Option<&str>) -> Result<(), Failure> {
        Ok(())
    }
    fn chime(&self, _: Option<&str>) -> Result<(), Failure> {
        Ok(())
    }
    fn say(&self, _: Sound, _: Option<&str>, _: Tell<()>) -> Result<Watch, Failure> {
        unreachable!()
    }
    fn measure(&self, _: Arc<dyn Track>) -> Watch {
        Watch::none()
    }
    fn listen(&self, _: Arc<dyn Track>, _: Tell<Vec<i16>>) -> Watch {
        Watch::none()
    }
}

type Sections = Arc<Mutex<Vec<Arc<Section>>>>;
struct Line {
    script: Shared,
    local: Mutex<Option<String>>,
    sections: Sections,
}
struct Section {
    script: Shared,
    mid: Mutex<Option<String>>,
    received: Mutex<String>,
}
impl Line {
    fn described(&self, name: &str, description: Described) -> Later<()> {
        let row = next(&self.script, "call", name);
        let (kind, sdp) = match &description {
            Described::Offer(sdp) => ("offer", sdp),
            Described::Answer(sdp) => ("answer", sdp),
            Described::Rollback => panic!("nothing was taken back"),
        };
        assert_eq!(row["type"], kind);
        let theirs = row["sdp"].as_str().unwrap();
        if name == "remote" {
            let own = |sdp: &str| sdp.split("\r\n").map(plain).collect::<Vec<_>>();
            assert_eq!(
                own(sdp),
                own(theirs),
                "row {}",
                self.script.lock().unwrap().at
            );
        } else {
            // The page writes its own answer anew, in another order: the lines of each section are the same.
            assert_eq!(
                sorted(sdp),
                sorted(theirs),
                "row {}",
                self.script.lock().unwrap().at
            );
        }
        let after = &row["after"];
        if let Some(local) = after["local"].as_str() {
            *self.local.lock().unwrap() = Some(local.to_owned());
        }
        let mut sections = self.sections.lock().unwrap();
        for (at, now) in after["transceivers"].as_array().unwrap().iter().enumerate() {
            // One that was stopped is gone from the browser's list.
            let mid = now["mid"].as_str().map(str::to_owned);
            let track = now["receives"].as_str().unwrap().to_owned();
            let known = sections
                .iter()
                .any(|section| *section.mid.lock().unwrap() == mid);
            if known {
                continue;
            }
            match sections
                .iter()
                .find(|section| section.mid.lock().unwrap().is_none())
            {
                Some(section) => *section.mid.lock().unwrap() = mid,
                None => {
                    let section = Arc::new(Section::new(&self.script));
                    *section.mid.lock().unwrap() = mid;
                    *section.received.lock().unwrap() = track;
                    let last = sections.len();
                    sections.insert(at.min(last), section);
                }
            }
        }
        ready(())
    }
}
/// A line without who wrote it, and with a format's parameters in one order: theirs says nothing.
fn plain(line: &str) -> String {
    if let Some(rest) = line.strip_prefix("o=") {
        return rest.split_once(' ').unwrap().1.to_owned();
    }
    let format = line.strip_prefix("a=fmtp:");
    match format.and_then(|rest| rest.split_once(' ')) {
        Some((payload, parameters)) => {
            let mut parameters: Vec<_> = parameters.split(';').collect();
            parameters.sort_unstable();
            format!("a=fmtp:{payload} {}", parameters.join(";"))
        }
        // The page's writer leaves a second space in one line.
        None => line.replace("  ", " "),
    }
}
fn sorted(sdp: &str) -> Vec<String> {
    let mut lines: Vec<String> = vec![];
    let mut section = 0;
    for line in sdp.lines() {
        section += usize::from(line.starts_with("m="));
        lines.push(format!("{section:02} {}", plain(line.trim_end())));
    }
    lines.sort();
    lines
}
impl Section {
    fn new(script: &Shared) -> Self {
        Self {
            script: script.clone(),
            mid: Mutex::default(),
            received: Mutex::default(),
        }
    }
}
impl Connection for Line {
    fn offer(&self, restart: bool) -> Later<String> {
        let row = next(&self.script, "call", "offer");
        assert_eq!(row["restart"], restart);
        ready(row["sdp"].as_str().unwrap().to_owned())
    }
    fn answer(&self) -> Later<String> {
        let row = next(&self.script, "call", "answer");
        ready(row["sdp"].as_str().unwrap().to_owned())
    }
    fn set_local(&self, description: Described) -> Later<()> {
        self.described("local", description)
    }
    fn set_remote(&self, description: Described) -> Later<()> {
        self.described("remote", description)
    }
    fn local(&self) -> Option<String> {
        self.local.lock().unwrap().clone()
    }
    fn waits_for_answer(&self) -> bool {
        false
    }
    fn add(
        &self,
        what: Sending,
        sends: bool,
        _stream: &str,
        encodings: &[Encoding],
    ) -> Result<Arc<dyn Transceiver>, Failure> {
        let row = next(&self.script, "call", "add");
        let (kind, track) = match &what {
            Sending::Any(kind) => (*kind, Value::Null),
            Sending::Track(track) => (track.kind(), track.id().into()),
        };
        assert_eq!((&row["kind"], &row["track"]), (&json!(kind), &track));
        assert_eq!(
            row["direction"],
            if sends { "sendonly" } else { "recvonly" }
        );
        let theirs = read::<Option<Vec<Encoding>>>(&row["encodings"]).unwrap_or_default();
        assert_eq!(encodings, theirs);
        let section = Arc::new(Section::new(&self.script));
        self.sections.lock().unwrap().push(section.clone());
        Ok(section)
    }
    fn transceivers(&self) -> Vec<Arc<dyn Transceiver>> {
        let sections = self.sections.lock().unwrap();
        sections
            .iter()
            .map(|section| section.clone() as Arc<dyn Transceiver>)
            .collect()
    }
    fn remove(&self, transceiver: &dyn Transceiver) -> Result<(), Failure> {
        // The page takes the track off first. Here that is part of removing.
        let row = next(&self.script, "call", "replace");
        assert_eq!(
            (&row["mid"], &row["track"]),
            (&json!(transceiver.mid()), &Value::Null)
        );
        let row = next(&self.script, "call", "remove");
        assert_eq!(row["mid"], json!(transceiver.mid()));
        Ok(())
    }
    fn configure(&self, servers: &[IceServer], relay_only: bool) -> Result<(), Failure> {
        let row = next(&self.script, "call", "configure");
        assert_eq!(read::<Vec<IceServer>>(&row["servers"]), servers);
        assert_eq!(row["policy"] == "relay", relay_only);
        Ok(())
    }
    fn statistics(&self) -> Later<Statistics> {
        ready(Statistics::default())
    }
    fn close(&self) {
        next(&self.script, "call", "close");
    }
}
impl Transceiver for Section {
    fn mid(&self) -> Option<String> {
        self.mid.lock().unwrap().clone()
    }
    fn stop(&self) {
        let row = next(&self.script, "call", "stop");
        assert_eq!(row["mid"], json!(self.mid()));
    }
    fn replace(&self, track: Arc<dyn Track>) -> Result<(), Failure> {
        let row = next(&self.script, "call", "replace");
        assert_eq!(row["mid"], json!(self.mid()));
        assert_eq!(row["track"], json!(track.id()));
        Ok(())
    }
    fn received(&self) -> Arc<dyn Track> {
        let id = self.received.lock().unwrap().clone();
        Arc::new(Captured(id, Kind::Audio, None))
    }
    fn encodings(&self) -> Vec<Encoding> {
        vec![]
    }
    fn set_encodings(&self, _: Vec<Encoding>) -> Result<(), Failure> {
        Ok(())
    }
    fn delay(&self, _: u32) {}
}

struct Captured(String, Kind, Option<(u32, u32)>);
impl Track for Captured {
    fn id(&self) -> String {
        self.0.clone()
    }
    fn kind(&self) -> Kind {
        self.1
    }
    fn enabled(&self) -> bool {
        true
    }
    fn enable(&self, _: bool) {}
    fn size(&self) -> Option<(u32, u32)> {
        self.2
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

struct Server(Shared);
impl Handlers for Server {
    fn connect(&self, dtls: Dtls) -> Soon<Result<(), Trouble>> {
        let row = next(&self.0, "server", "connect");
        assert_eq!(json!(dtls), row["dtls"]);
        Box::pin(std::future::ready(Ok(())))
    }
    fn produce(&self, source: Source, sent: Sent) -> Soon<Result<String, Trouble>> {
        let row = next(&self.0, "server", "produce");
        assert_eq!(row["source"], source.name());
        let mut theirs: Sent = read(&row["parameters"]);
        // Which stream a track belongs to is a random name on both sides.
        let track = |sent: &Sent| {
            sent.msid
                .as_ref()
                .unwrap()
                .split_once(' ')
                .unwrap()
                .1
                .to_owned()
        };
        assert_eq!(track(&sent), track(&theirs));
        theirs.msid = sent.msid.clone();
        assert_eq!(sent, theirs);
        assert_eq!(json!(sent), json!(theirs));
        Box::pin(std::future::ready(Ok(format!("made-{}", source.name()))))
    }
    fn state(&self, _: State) {}
}

struct Test {
    turns: Turns,
    script: Shared,
    given: Value,
    device: MediaDevice,
    transport: Rc<MediaTransport>,
}

fn begin(recorded: &str) -> Test {
    let recorded: Value = serde_json::from_str(recorded).unwrap();
    let given = recorded["given"].clone();
    let script: Shared = Arc::new(Mutex::new(Script {
        rows: read(&recorded["log"]),
        at: 0,
    }));
    let turns = Turns::played();
    let engine = Arc::new(Played(script.clone()));
    let servers = vec![read(&given["relay"])];
    let device = MediaDevice::with_cores(engine, turns.clone(), servers, true, 8);
    let router: Capabilities = read(&given["router"]);
    let own = turns.run({
        let device = device.clone();
        async move { device.load(&router).await.unwrap() }
    });
    let loaded = next(&script, "step", "load");
    let theirs: Capabilities = read(&loaded["answered"]);
    assert_eq!(own, theirs);
    assert!(device.can_send(Kind::Audio) && device.can_send(Kind::Video));
    let described: Transport = read(&given["transport"]);
    let handlers = Rc::new(Server(script.clone()));
    let transport = device.transport(&described, handlers).unwrap();
    Test {
        turns,
        script,
        given,
        device,
        transport,
    }
}

impl Test {
    fn step(&self) -> Value {
        self.turns.settle();
        let mut script = self.script.lock().unwrap();
        let (at, row) = (script.at, script.rows[script.at].clone());
        assert!(
            row["step"].is_string(),
            "row {at} was not asked for: {}",
            short(&row)
        );
        script.at += 1;
        row
    }
    fn restart(&self, sends: bool) {
        let (transport, ice) = (self.transport.clone(), read::<Ice>(&self.given["again"]));
        let servers = sends.then(|| vec![read(&self.given["relay"])]);
        self.turns
            .run(async move { transport.restart(ice, servers, sends).await })
            .unwrap();
    }
    fn end(self) {
        self.transport.close();
        self.turns.settle();
        let script = self.script.lock().unwrap();
        assert_eq!(script.at, script.rows.len(), "everything was played");
        assert!(self.transport.closed() && !self.device.can_send_nothing());
    }
}
trait Nothing {
    fn can_send_nothing(&self) -> bool;
}
impl Nothing for MediaDevice {
    fn can_send_nothing(&self) -> bool {
        !self.can_send(Kind::Audio) && !self.can_send(Kind::Video)
    }
}

#[test]
fn what_is_sent_is_negotiated_as_the_page_does_it() {
    let test = begin(include_str!("negotiation/sending.json"));
    let made: Rc<RefCell<HashMap<Source, Rc<Produced>>>> = Rc::default();
    loop {
        let step = test.step();
        let source = || read::<Source>(&step["source"]);
        let track = || -> Arc<dyn Track> {
            let size = step["width"].as_u64().zip(step["height"].as_u64());
            let size = size.map(|(width, height)| (width as u32, height as u32));
            Arc::new(Captured(read(&step["track"]), source().kind(), size))
        };
        match step["step"].as_str().unwrap() {
            "publish" => {
                let (transport, source, track) = (test.transport.clone(), source(), track());
                let produced = test
                    .turns
                    .run(async move { transport.produce(track, source, &[]).await })
                    .unwrap();
                made.borrow_mut().insert(source, produced);
            }
            "replace" => {
                let (produced, track) = (made.borrow()[&source()].clone(), track());
                test.turns
                    .run(async move { produced.replace(track).await })
                    .unwrap();
            }
            "close" => made.borrow_mut().remove(&source()).unwrap().close(),
            "restart" => test.restart(true),
            "end" => break,
            other => panic!("{other}"),
        }
    }
    test.end();
}

#[test]
fn what_is_received_is_negotiated_as_the_page_does_it() {
    let test = begin(include_str!("negotiation/receiving.json"));
    let consumers: Vec<Consumer> = read(&test.given["consumers"]);
    let made: Rc<RefCell<HashMap<String, Received>>> = Rc::default();
    loop {
        let step = test.step();
        let named = || read::<Vec<String>>(&step["consumers"]);
        match step["step"].as_str().unwrap() {
            "receive" => {
                for id in named() {
                    let consumer = consumers.iter().find(|consumer| consumer.id == id).unwrap();
                    let (transport, consumer) = (test.transport.clone(), consumer.clone());
                    let made = made.clone();
                    test.turns.spawn(async move {
                        let received = transport.consume(consumer).await.ok().unwrap();
                        assert!(!received.track.id().is_empty());
                        made.borrow_mut().insert(id, received);
                    });
                }
                test.turns.settle();
                assert!(named().iter().all(|id| made.borrow().contains_key(id)));
            }
            "close" => {
                for id in named() {
                    made.borrow()[&id].close();
                }
            }
            "restart" => test.restart(false),
            "end" => break,
            other => panic!("{other}"),
        }
    }
    test.end();
}
