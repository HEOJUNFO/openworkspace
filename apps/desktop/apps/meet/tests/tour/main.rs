//! Meet, walked through as a person: `OWS_TOUR=… OWS_TOUR_COOKIE=… cargo test -p ows-meet --test tour -- --ignored`.
//!
//! A recording needs a call that was recorded, which a tour cannot make by itself. `OWS_TOUR_MEET` is a file that names
//! what is there to be read: `{"weekly": "<meeting>", "ready": "<recording>", …}`. Without it those walks end at once.

mod after;
mod details;
mod places;
mod routes;

use gpui::px;
use ows_shell::testing::tour;
use ows_ui::{Language, Route, Workspace, tour::Tour};
use serde_json::{Value, json};
use std::time::Duration;

/// How the client looks on a walk, and what it speaks.
type Style = (&'static str, Language);
const CHINESE: Style = ("slack:light", Language::Chinese);
const ENGLISH: Style = ("slack.emerald:dark", Language::English);

fn begin((look, language): Style) -> Option<Tour> {
    let mut tour = tour(
        "meet",
        look,
        language,
        (1280., 800.),
        vec![ows_meet::entry()],
    )?;
    tour.wait("place meetings");
    Some(tour)
}

/// The id of something that was prepared.
fn prepared(name: &str) -> Option<String> {
    let file = std::env::var("OWS_TOUR_MEET").ok()?;
    let ids: Value = serde_json::from_str(&std::fs::read_to_string(file).ok()?).ok()?;
    Some(ids[name].as_str()?.to_owned())
}

/// What the client says, to find a choice by.
fn said((_, language): Style, id: &str) -> String {
    let texts = match language {
        Language::Chinese => include_str!("../../texts/zh-CN.json"),
        Language::English => include_str!("../../texts/en.json"),
    };
    let texts: Value = serde_json::from_str(texts).unwrap();
    texts[id].as_str().expect("a text").to_owned()
}

/// Asks the workspace itself, to see that something was done.
fn ask(tour: &mut Tour, capability: &str, input: Value) -> Value {
    let api = tour.update(|_, cx| Workspace::of(cx).api.clone());
    match api.call_value(capability, &input) {
        Ok(answer) => answer,
        Err(error) => panic!("{capability} answers {error:?}"),
    }
}

/// Waits until the workspace says so.
fn until_told(tour: &mut Tour, capability: &str, input: Value, told: impl Fn(&Value) -> bool) {
    for _ in 0..20 {
        let answer = ask(tour, capability, input.clone());
        if told(&answer) {
            return;
        }
        tour.pass(Duration::from_millis(250));
    }
    let answer = ask(tour, capability, input);
    panic!("{capability} still answers {answer}");
}

fn meeting(tour: &mut Tour, id: &str) -> Value {
    ask(tour, "meet.meeting.get", json!({ "meeting": id }))["meeting"].clone()
}

fn open(tour: &mut Tour, address: &str) {
    let route = Route::parse(&format!("#/meet/{address}"), "").expect("a route");
    tour.update(|window, cx| ows_ui::open(route, window, cx));
}

fn moment(tour: &mut Tour) {
    tour.pass(Duration::from_millis(400));
}

/// What was handed to the browser, once something was.
fn handed(tour: &mut Tour) -> String {
    for _ in 0..40 {
        if let Some(address) = tour.opened().pop() {
            return address;
        }
        moment(tour);
    }
    panic!("nothing was opened in the browser");
}

/// Scrolls down to something and presses it.
fn press(tour: &mut Tour, within: &str, name: &str) {
    reach(tour, within, name);
    tour.click(name);
}

/// Scrolls down until something is well in view.
fn reach(tour: &mut Tour, within: &str, name: &str) {
    for _ in 0..30 {
        if tour.sees(name) && tour.wait(name).bottom() < px(770.) {
            return;
        }
        tour.scroll(within, 160.);
        tour.pass(Duration::from_millis(60));
    }
    panic!(
        "{name} does not come into view; there are {:?}",
        tour.names()
    );
}

/// Walks each of these in both languages and looks.
macro_rules! walks {
    ($($walk:ident: $chinese:ident, $english:ident;)*) => {$(
        #[test]
        #[ignore = "needs a workspace that runs"]
        fn $chinese() {
            $walk(crate::CHINESE);
        }
        #[test]
        #[ignore = "needs a workspace that runs"]
        fn $english() {
            $walk(crate::ENGLISH);
        }
    )*};
}
pub(crate) use walks;
