//! Two clients in one call of a real workspace with a real media service, with everything of the library between them
//! and made-up devices at its ends. It is left out unless somebody names a workspace:
//!
//! ```text
//! OWS_CALLS=http://127.0.0.1:3331 OWS_CALLS_COOKIES=<folder with ada.cookie and grace.cookie> \
//!   cargo test -p ows-engine --features webrtc,testing --test call -- --ignored --nocapture
//! ```
//!
//! The workspace has a media service (`services/media`) that this computer reaches, and both people belong to it.
//! `OWS_PICTURES` names a folder for what each of them saw.

use futures_util::FutureExt;
use ows_calls::{
    call::{Call, News, Start},
    contract::{IceServer, Refused, Source},
    engine::{
        Camera, Connection, Device, Engine, Failure, Frame, Later, Microphone, Screen, Shareable,
        Shared, Sound, State, Statistics, Tell, Track, Watch,
    },
    local::{Choice, Control, Held},
    session::{Phase, Problem},
    signaling::Place,
};
use ows_client::{Address, Api, Client, testing::Relay};
use serde_json::{Value, json};
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

/// An engine whose connections a test may ask how they are.
struct Asked {
    engine: Arc<dyn Engine>,
    /// What this computer does not have, although the library names it.
    without: &'static [&'static str],
    lines: Mutex<Vec<Arc<dyn Connection>>>,
}
impl Asked {
    fn statistics(&self) -> Statistics {
        let mut all = Statistics::default();
        for line in self.lines.lock().unwrap().iter() {
            let Ok(read) = blocked(line.statistics()) else {
                continue;
            };
            all.sent.extend(read.sent);
            all.received.extend(read.received);
            all.round_trip = all.round_trip.or(read.round_trip);
        }
        all
    }
}
impl Engine for Asked {
    fn connection(
        &self,
        servers: &[IceServer],
        relay_only: bool,
        told: Tell<State>,
    ) -> Result<Arc<dyn Connection>, Failure> {
        let line = self.engine.connection(servers, relay_only, told)?;
        self.lines.lock().unwrap().push(line.clone());
        Ok(line)
    }
    fn without(&self) -> &[&str] {
        match self.without {
            [] => self.engine.without(),
            without => without,
        }
    }
    fn devices(&self) -> Vec<Device> {
        self.engine.devices()
    }
    fn on_devices(&self, told: Tell<()>) -> Watch {
        self.engine.on_devices(told)
    }
    fn screens(&self) -> Later<Vec<Shareable>> {
        self.engine.screens()
    }
    fn microphone(&self, wish: Microphone) -> Later<Arc<dyn Track>> {
        self.engine.microphone(wish)
    }
    fn camera(&self, wish: Camera) -> Later<Arc<dyn Track>> {
        self.engine.camera(wish)
    }
    fn screen(&self, wish: Screen) -> Later<Shared> {
        self.engine.screen(wish)
    }
    fn speaker(&self, device: Option<&str>) -> Result<(), Failure> {
        self.engine.speaker(device)
    }
    fn chime(&self, device: Option<&str>) -> Result<(), Failure> {
        self.engine.chime(device)
    }
    fn say(&self, sound: Sound, device: Option<&str>, over: Tell<()>) -> Result<Watch, Failure> {
        self.engine.say(sound, device, over)
    }
    fn measure(&self, track: Arc<dyn Track>) -> Watch {
        self.engine.measure(track)
    }
    fn listen(&self, track: Arc<dyn Track>, told: Tell<Vec<i16>>) -> Watch {
        self.engine.listen(track, told)
    }
}

fn blocked<T>(mut work: Later<T>) -> Result<T, Failure> {
    let until = Instant::now() + Duration::from_secs(5);
    loop {
        if let Some(done) = work.as_mut().now_or_never() {
            return done;
        }
        assert!(Instant::now() < until, "the library answers");
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn until(what: &str, seconds: u64, mut holds: impl FnMut() -> bool) {
    let began = Instant::now();
    while !holds() {
        let waited = began.elapsed();
        assert!(waited < Duration::from_secs(seconds), "{what}");
        std::thread::sleep(Duration::from_millis(50));
    }
    println!("  {what}: after {} ms", began.elapsed().as_millis());
}

struct Person {
    name: &'static str,
    api: Api,
    engine: Arc<Asked>,
    call: Call,
    news: Arc<Mutex<Vec<News>>>,
    participant: String,
}

fn join(api: &Api, code: &str, endpoint: Option<&str>) -> Value {
    let mut input = json!({ "code": code, "clientKind": "page" });
    if let Some(endpoint) = endpoint {
        input["endpoint"] = endpoint.into();
    }
    let answer = api.call_value("meet.session.join", &input);
    answer.unwrap()["join"].take()
}

const ADA: (&str, [u8; 3], f32) = ("ada", [138, 180, 248], 440.);
const GRACE: (&str, [u8; 3], f32) = ("grace", [129, 201, 149], 660.);

fn enter(
    (name, wall, hertz): (&'static str, [u8; 3], f32),
    at: &Address,
    code: &str,
    without: &'static [&'static str],
) -> Person {
    let folder = PathBuf::from(std::env::var_os("OWS_CALLS_COOKIES").unwrap());
    let cookie = std::fs::read_to_string(folder.join(format!("{name}.cookie"))).unwrap();
    let api = Api::with_cookie(&Client::default(), at.clone(), cookie.trim(), "en-US");
    let joined = join(&api, code, None);
    assert_eq!(joined["media"]["state"], "ready", "{joined}");
    let endpoint = joined["endpoint"].as_str().unwrap().to_owned();
    let engine = Arc::new(Asked {
        engine: ows_engine::pretended(wall, hertz),
        without,
        lines: Mutex::default(),
    });
    let news = Arc::<Mutex<Vec<News>>>::default();
    let (heard, again) = (
        news.clone(),
        (api.clone(), code.to_owned(), endpoint.clone()),
    );
    let start = Start {
        api: api.clone(),
        engine: engine.clone(),
        place: Place {
            call: joined["call"]["id"].as_str().unwrap().into(),
            endpoint,
            epoch: joined["call"]["mediaEpoch"].as_u64().unwrap(),
        },
        grant: joined["grant"].as_str().unwrap().into(),
        servers: serde_json::from_value(joined["iceServers"].clone()).unwrap_or_default(),
        meeting: true,
        again: Arc::new(move || {
            let (api, code, endpoint) = &again;
            let input = json!({ "code": code, "clientKind": "page", "endpoint": endpoint });
            let joined = api.call_value("meet.session.join", &input);
            let joined =
                joined.map_err(|error| Refused::new("unavailable", None, &error.to_string()))?;
            let joined = &joined["join"];
            let epoch = joined["call"]["mediaEpoch"].as_u64().unwrap_or_default();
            Ok(joined["grant"]
                .as_str()
                .map(|grant| (grant.to_owned(), epoch)))
        }),
        on: vec![Control::Microphone, Control::Camera],
        choice: Choice::default(),
    };
    Person {
        name,
        api,
        engine,
        call: Call::start(start, move |said| heard.lock().unwrap().push(said)),
        news,
        participant: joined["participant"].as_str().unwrap().into(),
    }
}

impl Person {
    /// What this person receives of the other one from a source.
    fn hears(&self, other: &Person, source: Source) -> Option<Arc<dyn Track>> {
        let mut all = self.call.media().remote.into_iter();
        let remote = all.find(|remote| {
            remote.producer.participant == other.participant && remote.producer.source == source
        });
        remote?.track
    }
    /// Sees that pictures arrive which are not all the same, and keeps the last one.
    fn sees(&self, other: &Person, source: Source, name: &str) -> Frame {
        until(&format!("{} is sent {name}", self.name), 20, || {
            self.hears(other, source).is_some()
        });
        let track = self.hears(other, source).unwrap();
        let seen = Arc::<Mutex<Vec<Frame>>>::default();
        let kept = seen.clone();
        let watch = track.watch(Box::new(move |frame| {
            let mut seen = kept.lock().unwrap();
            seen.push(frame);
            if seen.len() > 40 {
                seen.remove(1);
            }
        }));
        until(&format!("{} sees {name} move", self.name), 30, || {
            let seen = seen.lock().unwrap();
            seen.len() > 30 && seen[0].points != seen[seen.len() - 1].points
        });
        drop(watch);
        let last = seen.lock().unwrap().pop().unwrap();
        println!("  {} sees {name}: {last:?}", self.name);
        if let Some(folder) = std::env::var_os("OWS_PICTURES") {
            let path = PathBuf::from(folder).join(format!("call-{}-{name}.png", self.name));
            let mut points = last.points.as_ref().clone();
            points.chunks_mut(4).for_each(|point| point.swap(0, 2));
            image::save_buffer(
                path,
                &points,
                last.width,
                last.height,
                image::ColorType::Rgba8,
            )
            .unwrap();
        }
        last
    }
    fn hears_a_tone(&self, other: &Person) {
        until(&format!("{} hears {}", self.name, other.name), 20, || {
            self.hears(other, Source::Microphone)
                .is_some_and(|track| track.level() > 0.05)
        });
    }
    fn numbers(&self) -> (u64, f64, u64) {
        let read = self.engine.statistics();
        let frames = read.received.iter().filter_map(|it| it.frames).sum();
        let level = read.received.iter().filter_map(|it| it.level);
        let sent = read.sent.iter().filter_map(|it| it.frames).sum();
        (frames, level.fold(0., f64::max), sent)
    }
}

/// The workspace, whoever made a meeting in it, and the meeting's code.
fn meeting() -> (String, Address, Api, String) {
    let to = std::env::var("OWS_CALLS").expect("OWS_CALLS names a workspace");
    let direct = Address::parse(&to).unwrap().unencrypted();
    let folder = PathBuf::from(std::env::var_os("OWS_CALLS_COOKIES").unwrap());
    let cookie = std::fs::read_to_string(folder.join("ada.cookie")).unwrap();
    let host = Api::with_cookie(&Client::default(), direct.clone(), cookie.trim(), "en-US");
    let made = host.call_value("meet.meeting.create", &json!({ "title": "Two clients" }));
    let code = made.unwrap()["meeting"]["code"]
        .as_str()
        .unwrap()
        .to_owned();
    (to, direct, host, code)
}

fn both_are_there(ada: &Person, grace: &Person) {
    for person in [ada, grace] {
        until(&format!("{} is live", person.name), 20, || {
            person.call.media().phase == Phase::Live
        });
        until(&format!("{} sends both", person.name), 20, || {
            person.call.media().local.len() == 2
        });
    }
}

/// Nothing on the way converts a picture. One of the two has no H.264, as our client on Windows and Linux.
#[test]
#[ignore = "needs a workspace with a media service"]
fn who_has_no_h264_sees_the_others_once_the_call_shares_vp8() {
    let (_, at, host, code) = meeting();
    let ada = enter(ADA, &at, &code, &[]);
    let producer = |source| {
        let local = ada.call.media().local;
        local.get(&source).map(|local| local.producer.clone())
    };
    until("ada sends her camera, alone in H.264", 30, || {
        producer(Source::Camera).is_some_and(|producer| !producer.is_empty())
    });
    let (before, own) = (
        producer(Source::Camera),
        ada.call.own().tracks[&Source::Camera].clone(),
    );
    ada.news.lock().unwrap().clear();
    let grace = enter(GRACE, &at, &code, &["video/h264"]);
    both_are_there(&ada, &grace);
    // The server's word, written by hand: what every device that receives can use.
    let shares = |video: &[&str]| {
        let change = json!({ "type": "codecs.changed", "codecs": { "audio": ["audio/opus"], "video": video } });
        for person in [&ada, &grace] {
            let change = serde_json::from_value(change.clone()).unwrap();
            person.call.hear(vec![change]);
        }
    };
    let grace_cannot = |source| {
        let remote = grace.call.media().remote.into_iter();
        let mut of = remote.filter(|it| it.producer.source == source);
        of.any(|it| it.track.is_none() && it.problem == Some(Problem::UnsupportedCodec))
    };
    ada.sees(&grace, Source::Camera, "the camera of grace in vp8");
    if producer(Source::Camera) == before {
        until("grace has no picture of ada, who sends H.264", 10, || {
            grace_cannot(Source::Camera)
        });
        println!("the call shares VP8 from now on");
        shares(&["video/vp8"]);
    } else {
        println!("the server said itself that the call shares VP8 from now on");
    }
    grace.sees(&ada, Source::Camera, "the camera of ada in vp8");
    assert_ne!(producer(Source::Camera), before);
    assert!(!grace_cannot(Source::Camera));
    // For ada nothing happened: the camera is the same one, on, and nothing is said to have stopped.
    let media = ada.call.media();
    assert!(!own.ended() && media.stopped.is_empty() && media.local.len() == 2);
    assert_eq!(ada.call.own().camera, Held::On);
    assert_eq!(ada.call.own().tracks[&Source::Camera].id(), own.id());
    assert!(ada.call.own().problem.is_none());
    grace.hears_a_tone(&ada);

    println!("a screen is shared, and H.264 comes back");
    ada.call.share(Some("screen:1".into()));
    grace.sees(&ada, Source::Screen, "the screen of ada");
    let running = (producer(Source::Camera), producer(Source::Screen));
    shares(&["video/vp8", "video/h264"]);
    std::thread::sleep(Duration::from_secs(1));
    let still = (producer(Source::Camera), producer(Source::Screen));
    assert_eq!(running, still, "what runs is left as it is");
    grace.sees(&ada, Source::Camera, "the camera of ada, still in vp8");
    let input = json!({ "code": code });
    let made = host.call_value("meet.meeting.get", &input).unwrap();
    let call = json!({ "call": made["meeting"]["call"]["id"] });
    host.call_value("rtc.call.end", &call).unwrap();
}

#[test]
#[ignore = "needs a workspace with a media service"]
fn two_people_see_and_hear_each_other() {
    let (to, direct, host, code) = meeting();
    let relay = Relay::to(to.trim_start_matches("http://"));
    let ada = enter(ADA, &direct, &code, &[]);
    let grace = enter(GRACE, &relay.address, &code, &[]);
    both_are_there(&ada, &grace);
    for (one, other) in [(&ada, &grace), (&grace, &ada)] {
        one.sees(
            other,
            Source::Camera,
            &format!("the camera of {}", other.name),
        );
        one.hears_a_tone(other);
        let (frames, level, sent) = one.numbers();
        println!(
            "  {}: {frames} pictures decoded, {sent} sent, level {level:.3}",
            one.name
        );
        assert!(frames > 30 && sent > 30);
    }

    println!("muting");
    ada.call.toggle(Control::Microphone);
    until("ada is muted", 5, || {
        ada.call.own().microphone == Held::Muted
    });
    until("grace knows it", 5, || {
        let all = grace.call.media().producers;
        all.iter().any(|it| {
            it.participant == ada.participant && it.source == Source::Microphone && it.paused
        })
    });
    std::thread::sleep(Duration::from_millis(600));
    let track = grace.hears(&ada, Source::Microphone);
    let loudest = (0..30).map(|_| {
        std::thread::sleep(Duration::from_millis(100));
        track.as_ref().map_or(0., |track| track.level())
    });
    assert!(
        loudest.fold(0., f32::max) < 0.01,
        "grace hears nothing of ada"
    );
    ada.call.toggle(Control::Microphone);
    grace.hears_a_tone(&ada);

    println!("the camera is off and on again");
    let own = ada.call.own().tracks[&Source::Camera].clone();
    ada.call.toggle(Control::Camera);
    until("grace no longer has ada's camera", 5, || {
        grace.hears(&ada, Source::Camera).is_none()
    });
    assert!(own.ended());
    ada.call.toggle(Control::Camera);
    grace.sees(&ada, Source::Camera, "the camera of ada again");

    println!("sharing a screen");
    grace.call.share(Some("screen:1".into()));
    let page = ada.sees(&grace, Source::Screen, "the screen of grace");
    assert!(
        page.width * 800 == page.height * 1280,
        "the screen keeps its shape: {page:?}"
    );
    grace.call.stop_sharing();
    until("the share is over", 5, || {
        ada.hears(&grace, Source::Screen).is_none()
    });

    println!("a connection that is lost and comes back");
    relay.cut();
    until("grace is told", 20, || {
        grace.call.media().phase == Phase::Reconnecting
    });
    std::thread::sleep(Duration::from_secs(2));
    relay.mend();
    until("grace is live again", 30, || {
        grace.call.media().phase == Phase::Live
    });
    grace.sees(&ada, Source::Camera, "the camera of ada after the break");
    grace.hears_a_tone(&ada);
    ada.sees(
        &grace,
        Source::Camera,
        "the camera of grace after the break",
    );
    ada.hears_a_tone(&grace);

    println!("leaving");
    let tracks = grace.call.own().tracks;
    grace.call.leave();
    until("grace captures nothing", 5, || {
        tracks.values().all(|track| track.ended())
    });
    until("ada no longer has anything of grace", 10, || {
        ada.call.media().remote.is_empty()
    });
    until("grace's call is over", 5, || {
        grace.news.lock().unwrap().contains(&News::Over)
    });
    let call = host
        .call_value("meet.meeting.get", &json!({ "code": code }))
        .unwrap();
    let id = &call["meeting"]["call"]["id"];
    // The place in the call is given up beside its media, as the app does.
    grace
        .api
        .call_value("rtc.call.leave", &json!({ "call": id }))
        .unwrap();
    let again = join(&grace.api, &code, None);
    assert_eq!(again["media"]["state"], "ready", "who left may come again");
    host.call_value("rtc.call.end", &json!({ "call": id }))
        .unwrap();
    until("ada hears that the call ended", 10, || {
        ada.call.media().phase == Phase::Ended
    });
}
