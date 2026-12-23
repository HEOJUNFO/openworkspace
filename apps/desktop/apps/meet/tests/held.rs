//! A meeting from where the person starts it to what it leaves behind, in real windows and with real media. The call
//! itself is walked through in `call.rs`; here it is what lies before and after it.
//!
//! ```text
//! OWS_TOUR=http://127.0.0.1:3341 OWS_TOUR_COOKIE=ada.cookie OWS_TOUR_OTHER=grace.cookie \
//!   cargo test -p ows-meet --features library --test held -- --ignored --test-threads=1
//! ```

use ows_calls::{
    call::{Call, Start},
    contract::Refused,
    local::{Choice, Control},
    session::Phase,
    signaling::Place,
};
use ows_client::{Address, Api, Client};
use ows_meet::call::{At, Desk};
use ows_shell::testing::tour;
use ows_ui::{Language, Route, Workspace, tour::Tour};
use serde_json::{Value, json};
use std::{
    sync::Arc,
    time::{Duration, Instant, SystemTime},
};

/// How the client looks on a walk, and what it speaks.
type Style = (&'static str, Language);
const CHINESE: Style = ("slack:light", Language::Chinese);
const ENGLISH: Style = ("slack.emerald:dark", Language::English);

fn begin((look, language): Style) -> Option<Tour> {
    let entries = vec![ows_meet::entry(), ows_todos::entry()];
    let mut tour = tour("meet", look, language, (1280., 800.), entries)?;
    let devices = ows_engine::pretended([138, 180, 248], 440.);
    tour.update(|_, cx| ows_meet::call::use_engine(devices, cx));
    tour.wait("new-meeting");
    Some(tour)
}

/// Whoever the tour is, asked of the workspace itself.
fn ada(tour: &mut Tour) -> Api {
    tour.update(|_, cx| Workspace::of(cx).api.clone())
}

/// The other one, who has no window.
fn grace() -> Api {
    let known = |name: &str| std::env::var(name).unwrap_or_else(|_| panic!("{name} is needed"));
    let cookie = std::fs::read_to_string(known("OWS_TOUR_OTHER")).unwrap();
    let address = Address::parse(&known("OWS_TOUR")).unwrap().unencrypted();
    Api::with_cookie(&Client::default(), address, cookie.trim(), "en-US")
}

fn ask(api: &Api, capability: &str, input: Value) -> Value {
    match api.call_value(capability, &input) {
        Ok(answer) => answer,
        Err(error) => panic!("{capability} answers {error:?}"),
    }
}

/// Grace in a meeting, seen and heard by the others.
struct Seat {
    call: Call,
    id: String,
    participant: String,
}
impl Seat {
    fn take(code: &str) -> Self {
        let api = grace();
        let input = json!({ "code": code, "clientKind": "page" });
        let joined = ask(&api, "meet.session.join", input)["join"].take();
        let text = |value: &Value| value.as_str().unwrap().to_owned();
        let id = text(&joined["call"]["id"]);
        let start = Start {
            api,
            engine: ows_engine::pretended([129, 201, 149], 660.),
            place: Place {
                call: id.clone(),
                endpoint: text(&joined["endpoint"]),
                epoch: joined["call"]["mediaEpoch"].as_u64().unwrap(),
            },
            grant: text(&joined["grant"]),
            servers: vec![],
            meeting: true,
            again: Arc::new(|| {
                Err(Refused::new(
                    "unavailable",
                    None,
                    "one grant is enough here",
                ))
            }),
            on: vec![Control::Microphone, Control::Camera],
            choice: Choice::default(),
        };
        let seat = Self {
            call: Call::start(start, |_| {}),
            id,
            participant: text(&joined["participant"]),
        };
        let began = Instant::now();
        while seat.call.media().phase != Phase::Live {
            assert!(began.elapsed() < Duration::from_secs(20), "Grace is not in");
            std::thread::sleep(Duration::from_millis(50));
        }
        seat
    }
}

fn moment(tour: &mut Tour) {
    tour.pass(Duration::from_millis(500));
}

fn follow(tour: &mut Tour, link: &str) {
    let route = Route::parse(link, "").expect("a route");
    tour.update(|window, cx| ows_ui::open(route, window, cx));
}

fn to_the_tasks(tour: &mut Tour) {
    tour.click("app all");
    tour.click("card tasks");
    tour.wait("view all");
}

/// Goes in from the lobby with microphone and camera, and is joined by Grace.
fn meet(tour: &mut Tour) -> Seat {
    let code = tour.until("the lobby of a meeting", |cx| {
        let room = Desk::of(cx).read(cx).room.clone()?;
        match &room.read(cx).at {
            At::Meeting(code) => Some(code.clone()),
            At::Call(_) => None,
        }
    });
    tour.wait("join");
    tour.click("microphone");
    tour.click("camera");
    tour.wait("seen myself");
    moment(tour);
    tour.shot("call-lobby");
    tour.click("join");
    tour.wait("leave");
    let grace = Seat::take(&code);
    tour.wait(&format!("seen {}", grace.participant));
    grace
}

/// Asks whether to leave or to end it, and does one of the two.
fn hang_up(tour: &mut Tour, how: &str) {
    tour.click("leave");
    tour.wait("end-for-all");
    moment(tour);
    tour.click(how);
}

/// Waits until a recording of the call is done with.
fn until_kept(api: &Api, call: &str) {
    for _ in 0..80 {
        let found = ask(api, "recording.recording.list", json!({ "call": call }));
        let state = found["recordings"][0]["state"].as_str().unwrap_or_default();
        if ["ready", "partial", "failed"].contains(&state) {
            return println!("The recording is {state}.");
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    panic!("the recording is never done");
}

/// Made at home, held by two and recorded, left, entered again and ended.
fn from_home(style: Style) {
    let Some(mut tour) = begin(style) else { return };
    let ada = ada(&mut tour);
    tour.click("new-meeting");
    tour.wait("instant");
    moment(&mut tour);
    tour.click("instant");
    let grace = meet(&mut tour);
    let call = json!({ "call": grace.id });
    ask(&ada, "recording.recording.start", call.clone());
    tour.pass(Duration::from_secs(5));
    tour.shot("call-of-two");
    ask(&ada, "recording.recording.stop", call);

    hang_up(&mut tour, "confirm");
    tour.wait("over meet.ended.left");
    until_kept(&ada, &grace.id);
    tour.pass(Duration::from_secs(5));
    tour.shot("left");
    tour.click("rejoin");
    tour.wait("join");
    tour.click("join");
    tour.wait(&format!("seen {}", grace.participant));
    hang_up(&mut tour, "end-for-all");
    tour.wait("over meet.ended.ended");
    moment(&mut tour);
    tour.shot("ended");
    tour.click("home");
    tour.wait("new-meeting");
    assert!(!tour.sees("strip"));
    // The lobby is left the way it was entered.
    tour.click("new-meeting");
    tour.wait("instant");
    moment(&mut tour);
    tour.click("instant");
    tour.wait("lobby");
    tour.click("back");
    tour.wait("new-meeting");
}

/// The event in the calendar names the meeting, and the calendar goes to the address of its code.
fn from_an_event(style: Style) {
    let Some(mut tour) = begin(style) else { return };
    let ada = ada(&mut tour);
    let me: Value = ada.get("/workspace-api/session").unwrap();
    let now = SystemTime::UNIX_EPOCH.elapsed().unwrap().as_millis() as i64;
    let (start, title) = (now - now % 1_800_000, format!("Release check {now}"));
    let made = json!({
        "title": title, "start": start, "end": start + 1_800_000, "timeZone": "UTC",
        "invitees": [me["principal"]["user"]["id"]], "calendarEvent": true,
    });
    ask(&grace(), "meet.meeting.create", made);
    let day = |time| jiff::Timestamp::from_millisecond(time).unwrap().to_string();
    let around = json!({ "from": day(start), "to": day(start + 1_800_000) });
    let events = ask(&ada, "calendar.event.list", around);
    let mut events = events["occurrences"].as_array().unwrap().iter();
    let event = events.find(|event| event["title"] == title.as_str());
    let event = json!({ "event": event.expect("the event")["event"] });
    let event = ask(&ada, "calendar.event.get", event);
    let meeting = json!({ "meeting": event["attachments"][0]["id"] });
    let meeting = ask(&ada, "meet.meeting.get", meeting);

    to_the_tasks(&mut tour);
    follow(&mut tour, meeting["meeting"]["link"].as_str().unwrap());
    let seat = meet(&mut tour);
    let call = json!({ "call": seat.id });
    // The other one ends it, and what is left of it opens by itself.
    ask(&grace(), "rtc.call.end", call);
    tour.wait("over meet.ended.ended");
    moment(&mut tour);
    tour.shot("ended-by-host");

    // While the person works on something else, they hear there that it is over.
    tour.click("rejoin");
    tour.wait("join");
    tour.click("join");
    tour.wait("leave");
    let call = tour.until("the call", |cx| {
        let room = Desk::of(cx).read(cx).room.clone()?;
        room.read(cx).id().map(str::to_owned)
    });
    to_the_tasks(&mut tour);
    tour.wait("strip");
    ask(&grace(), "rtc.call.end", json!({ "call": call }));
    tour.wait_gone("strip");
    moment(&mut tour);
    tour.shot("ended-elsewhere");
}

/// A call that rings while the person works on something else, and one in a window of its own.
fn ringing(style: Style) {
    let Some(mut tour) = begin(style) else { return };
    let (me, grace): (Value, _) = (
        ada(&mut tour).get("/workspace-api/session").unwrap(),
        grace(),
    );
    to_the_tasks(&mut tour);
    let users = json!({ "users": [me["principal"]["user"]["id"]] });
    let call = ask(&grace, "meet.call.start", users)["call"]["id"].take();
    tour.wait("ring");
    moment(&mut tour);
    tour.shot("ring");
    tour.click("accept");
    tour.wait("leave");
    moment(&mut tour);
    tour.shot("answered");
    // Its own window shows it, and the app's places are there meanwhile.
    tour.click("more");
    moment(&mut tour);
    tour.click("more window");
    tour.wait("show-window");
    tour.click("place calls");
    moment(&mut tour);
    tour.shot("apart");
    tour.click("bring-back-here");
    tour.wait("leave");
    ask(&grace, "rtc.call.end", json!({ "call": call }));
    tour.wait("over meet.ended.ended");
    moment(&mut tour);
    tour.shot("call-ended");
    tour.click("back");
    tour.wait(&format!("call {}", call.as_str().unwrap()));
    moment(&mut tour);
    tour.shot("in-the-calls");
}

macro_rules! walks {
    ($($walk:ident: $chinese:ident, $english:ident;)*) => {$(
        #[test]
        #[ignore = "needs a workspace with a media service"]
        fn $chinese() {
            $walk(CHINESE);
        }
        #[test]
        #[ignore = "needs a workspace with a media service"]
        fn $english() {
            $walk(ENGLISH);
        }
    )*};
}
walks! {
    from_home: from_home_in_chinese, from_home_in_english;
    from_an_event: from_an_event_in_chinese, from_an_event_in_english;
    ringing: ringing_in_chinese, ringing_in_english;
}
