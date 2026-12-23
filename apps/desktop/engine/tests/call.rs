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
        Shared, State, Statistics, Tell, Track, Watch,
    },
    local::{Choice, Control, Held},
    session::Phase,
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
    fn measure(&self, track: Arc<dyn Track>) -> Watch {
        self.engine.measure(track)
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

fn enter(name: &'static str, at: &Address, code: &str, wall: [u8; 3], hertz: f32) -> Person {
    let folder = PathBuf::from(std::env::var_os("OWS_CALLS_COOKIES").unwrap());
    let cookie = std::fs::read_to_string(folder.join(format!("{name}.cookie"))).unwrap();
    let api = Api::with_cookie(&Client::default(), at.clone(), cookie.trim(), "en-US");
    let joined = join(&api, code, None);
    assert_eq!(joined["media"]["state"], "ready", "{joined}");
    let endpoint = joined["endpoint"].as_str().unwrap().to_owned();
    let engine = Arc::new(Asked {
        engine: ows_engine::pretended(wall, hertz),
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

#[test]
#[ignore = "needs a workspace with a media service"]
fn two_people_see_and_hear_each_other() {
    let to = std::env::var("OWS_CALLS").expect("OWS_CALLS names a workspace");
    let direct = Address::parse(&to).unwrap().unencrypted();
    let relay = Relay::to(to.trim_start_matches("http://"));
    let folder = PathBuf::from(std::env::var_os("OWS_CALLS_COOKIES").unwrap());
    let cookie = std::fs::read_to_string(folder.join("ada.cookie")).unwrap();
    let host = Api::with_cookie(&Client::default(), direct.clone(), cookie.trim(), "en-US");
    let made = host.call_value("meet.meeting.create", &json!({ "title": "Two clients" }));
    let code = made.unwrap()["meeting"]["code"]
        .as_str()
        .unwrap()
        .to_owned();

    let ada = enter("ada", &direct, &code, [138, 180, 248], 440.);
    let grace = enter("grace", &relay.address, &code, [129, 201, 149], 660.);
    for person in [&ada, &grace] {
        until(&format!("{} is live", person.name), 20, || {
            person.call.media().phase == Phase::Live
        });
        until(&format!("{} sends both", person.name), 20, || {
            person.call.media().local.len() == 2
        });
    }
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
