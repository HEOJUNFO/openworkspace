//! Notifications and requests, walked through as a person: `OWS_TOUR=… OWS_TOUR_COOKIE=… cargo test -p ows-notices
//! --test tour -- --ignored`. `OWS_TOUR_OTHER` names the file with the cookie of a second person, and
//! `OWS_TOUR_PROGRAM` the file with the token of a program the first person let in. `OWS_TOUR_MODEL` is the address of
//! `tests/support/model-stub.mjs`, where the workspace's model stands in. What needs them is left out without them.

use jiff::Timestamp;
use ows_client::{Address, Api, Client};
use ows_shell::testing::tour;
use ows_ui::{Language, Route, Workspace, tour::Tour};
use serde_json::{Value, json};
use std::{
    cell::RefCell,
    io::{Read, Write},
    net::TcpStream,
    sync::{
        Mutex, MutexGuard, PoisonError,
        atomic::{AtomicI64, Ordering},
    },
    time::Duration,
};

#[path = "tour/acts.rs"]
mod acts;
#[path = "tour/approvals.rs"]
mod approvals;
#[path = "tour/card.rs"]
mod card;
#[path = "tour/inbox.rs"]
mod inbox;
#[path = "tour/plans.rs"]
mod plans;
#[path = "tour/requests.rs"]
mod requests;
#[path = "tour/wishes.rs"]
mod wishes;

type How = (&'static str, Language);
const LIGHT: How = ("slack:light", Language::Chinese);
const DARK: How = ("slack.emerald:dark", Language::English);

/// One walk at a time: there is one list and one card for a person.
static ONE: Mutex<()> = Mutex::new(());
thread_local! {
    static HELD: RefCell<Option<MutexGuard<'static, ()>>> = const { RefCell::new(None) };
}

fn open(name: &str, (look, language): How) -> Option<Tour> {
    let mine = ONE.lock().unwrap_or_else(PoisonError::into_inner);
    HELD.with_borrow_mut(|held| *held = Some(mine));
    let entries = vec![ows_notices::entry()];
    let mut tour = tour(name, look, language, (1280., 860.), entries)?;
    tour.wait("bell");
    Some(tour)
}
/// Opens the client at a place of this app.
fn open_at(name: &str, how: How, link: &str) -> Option<Tour> {
    let mut tour = open(name, how)?;
    go(&mut tour, link);
    tour.wait("list decider");
    Some(tour)
}

/// A name nobody else gives to anything.
fn own(what: &str) -> String {
    // Two walks at once begin in the same moment.
    static MADE: AtomicI64 = AtomicI64::new(0);
    let one = MADE.fetch_add(1, Ordering::Relaxed);
    format!("Notices {what} {}", Timestamp::now().as_millisecond() + one)
}
fn api(tour: &mut Tour) -> Api {
    tour.update(|_, cx| Workspace::of(cx).api.clone())
}
/// The second person, and their id.
fn other() -> Option<(Api, String)> {
    let cookie = std::env::var("OWS_TOUR_OTHER").ok()?;
    let cookie = std::fs::read_to_string(cookie).expect("OWS_TOUR_OTHER names a file");
    let address = std::env::var("OWS_TOUR").ok()?;
    let address = Address::parse(&address)
        .expect("OWS_TOUR is an address")
        .unencrypted();
    let api = Api::with_cookie(&Client::default(), address, cookie.trim(), "en-US");
    let id = who(&api);
    Some((api, id))
}
fn who(api: &Api) -> String {
    let session: Value = api.get("/workspace-api/session").expect("a session");
    let id = session["principal"]["user"]["id"].as_str();
    id.or(session["user"]["id"].as_str())
        .expect("a person")
        .to_owned()
}
/// Posts JSON to a server on this machine. Answers the state and what was said.
fn post(address: &str, path: &str, token: Option<&str>, input: &Value) -> (u16, Value) {
    let host = address.trim_start_matches("http://").trim_end_matches('/');
    let body = input.to_string();
    let token = token.map(|token| format!("Authorization: Bearer {}\r\n", token.trim()));
    let mut stream = TcpStream::connect(host).expect("a server");
    // In this version of HTTP the answer ends with the connection.
    write!(
        stream,
        "POST {path} HTTP/1.0\r\nHost: {host}\r\n{}Content-Type: application/json\r\n\
         Content-Length: {}\r\n\r\n{body}",
        token.unwrap_or_default(),
        body.len()
    )
    .expect("a request");
    let mut answer = String::new();
    stream.read_to_string(&mut answer).expect("an answer");
    let (head, body) = answer.split_once("\r\n\r\n").expect("a body");
    let state = head.split(' ').nth(1).expect("a state");
    let state = state.parse().expect("a number");
    (state, serde_json::from_str(body).expect("JSON"))
}
/// Calls the workspace as the program does, with its token.
fn program(capability: &str, input: &Value) -> Option<(u16, Value)> {
    let token = std::env::var("OWS_TOUR_PROGRAM").ok()?;
    let token = std::fs::read_to_string(token).expect("OWS_TOUR_PROGRAM names a file");
    let address = std::env::var("OWS_TOUR").ok()?;
    let path = format!("/workspace-api/capabilities/{capability}");
    Some(post(&address, &path, Some(&token), input))
}
fn ask(api: &Api, capability: &str, input: Value) -> Value {
    let answer = api.call_value(capability, &input);
    answer.unwrap_or_else(|error| panic!("{capability}: {error}"))
}
fn text(of: &Value, name: &str) -> String {
    let text = of[name].as_str();
    text.unwrap_or_else(|| panic!("no {name} in {of}")).into()
}

/// Follows a link, as a message or another app holds it.
fn go(tour: &mut Tour, link: &str) {
    let route = Route::parse(link, "").expect("a place of the workspace");
    tour.update(|window, cx| ows_ui::open(route, window, cx));
}
/// Waits until the workspace says so.
fn settle(tour: &mut Tour, what: &str, done: impl Fn() -> bool) {
    for _ in 0..60 {
        if done() {
            return;
        }
        tour.pass(Duration::from_millis(150));
    }
    panic!("it never became so: {what}");
}
/// Something that waits for a decision comes up as a card as well. Escape puts it back into the list.
fn put_away(tour: &mut Tour) {
    for _ in 0..12 {
        if tour.sees("card P1") || tour.sees("card P2") {
            tour.keys("escape");
            tour.pass(Duration::from_millis(300));
            return;
        }
        tour.pass(Duration::from_millis(150));
    }
}

/// The workspace learns from what a person puts off and dismisses, and lowers its kind. This lets it begin anew.
fn hear(api: &Api, kind: &str) {
    let wanted = ask(api, "notifications.attention.preferences.get", json!({}));
    let lowered = wanted["kindAdjustments"][kind]["levelDelta"].as_i64();
    if lowered.is_none_or(|by| by >= 0) {
        return;
    }
    let muted = wanted["mutedKinds"].as_array().into_iter().flatten();
    let muted: Vec<_> = muted.filter(|one| *one != kind).collect();
    ask(
        api,
        "notifications.attention.mutekind",
        json!({ "kind": kind }),
    );
    let back = json!({ "mutedKinds": muted });
    ask(api, "notifications.attention.preferences.update", back);
}

/// What a walk made. It goes with the walk, also when that fails.
#[derive(Default)]
struct Made {
    /// Whose list the notifications are in, and which.
    notices: Vec<(Api, String)>,
    /// Calls that take back the rest.
    rest: Vec<(Api, &'static str, Value)>,
}
impl Made {
    fn notice(&mut self, api: &Api, id: &str) {
        self.notices.push((api.clone(), id.to_owned()));
    }
    fn then(&mut self, api: &Api, capability: &'static str, input: Value) {
        self.rest.push((api.clone(), capability, input));
    }
    /// A document of someone's own.
    fn file(&mut self, api: &Api, name: &str) -> String {
        let input = json!({ "kind": "doc", "name": name });
        let id = text(&ask(api, "office.document.create", input), "id");
        self.then(api, "drive.file.trash", json!({ "id": id }));
        id
    }
}
impl Drop for Made {
    fn drop(&mut self) {
        for (api, capability, input) in self.rest.drain(..).rev() {
            let _ = api.call_value(capability, &input);
        }
        for (api, id) in self.notices.drain(..) {
            let _ = api.call_value("notifications.notification.remove", &json!({ "ids": [id] }));
        }
    }
}
/// Puts something into the person's own list, as an app of the workspace does.
fn tell(api: &Api, made: &mut Made, input: Value) -> String {
    hear(api, input["kind"].as_str().unwrap_or_default());
    let answer = ask(api, "notifications.attention.create", input);
    let id = text(&answer["items"][0], "id");
    made.notice(api, &id);
    id
}
/// Where an item stands on the server.
fn item(api: &Api, id: &str) -> Value {
    ask(api, "notifications.attention.get", json!({ "id": id }))["item"].clone()
}
fn request(api: &Api, id: &str) -> Value {
    ask(api, "workspace.request.get", json!({ "id": id }))
}
/// Removes the notifications that lead to a request.
fn forget(api: &Api, made: &mut Made, request: &str) {
    let list = ask(
        api,
        "notifications.attention.list",
        json!({ "status": "all", "limit": 100 }),
    );
    for item in list["items"].as_array().into_iter().flatten() {
        if item["link"]
            .as_str()
            .is_some_and(|link| link.contains(request))
        {
            made.notice(api, &text(item, "id"));
        }
    }
}
