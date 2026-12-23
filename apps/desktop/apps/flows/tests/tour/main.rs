//! Flows, walked through as a person: `OWS_TOUR=… OWS_TOUR_COOKIE=… cargo test -p ows-flows --test tour -- --ignored`.

/// Every walk goes twice: once in English on light ground, once in Chinese on dark.
macro_rules! walks {
    ($($walk:ident),+) => {
        mod light_in_english {
            $(#[test]
            #[ignore = "needs a workspace that runs"]
            fn $walk() {
                super::$walk("slack:light", ows_ui::Language::English);
            })+
        }
        mod dark_in_chinese {
            $(#[test]
            #[ignore = "needs a workspace that runs"]
            fn $walk() {
                super::$walk("slack:dark", ows_ui::Language::Chinese);
            })+
        }
    };
}

mod beginning;
mod blocks;
mod edit;
mod files;
mod keeping;
mod outside;
mod own;
mod runs;
mod start;
mod steps;
mod trying;

use ows_client::{Address, Api, Client};
use ows_shell::testing::tour;
use ows_ui::{Language, Route, tour::Tour};
use serde_json::{Value, json};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

fn begin(name: &str, look: &str, language: Language) -> Option<Tour> {
    let entries = vec![ows_flows::entry()];
    let mut tour = tour(name, look, language, (1360., 860.), entries)?;
    tour.wait("card flows");
    tour.click("card flows");
    Some(tour)
}

/// The workspace itself, to prepare what a tour looks at and to see what it changed.
struct Server(Api);
impl Server {
    fn new() -> Self {
        let (_, cookie) = Tour::at().expect("a workspace to tour");
        Self::with(&cookie)
    }
    /// The same workspace as another person sees it.
    fn with(cookie: &str) -> Self {
        let (address, _) = Tour::at().expect("a workspace to tour");
        let address = Address::parse(&address).expect("OWS_TOUR is an address");
        Self(Api::with_cookie(
            &Client::default(),
            address.unencrypted(),
            cookie,
            "en-US",
        ))
    }
    fn call(&self, id: &str, input: Value) -> Value {
        let answer = self.0.call_value(id, &input);
        answer.unwrap_or_else(|error| panic!("{id}: {error}"))
    }
    /// Saves a flow of these steps, which is off.
    fn flow(&self, name: &str, more: Value, steps: Value) -> String {
        let mut definition = json!({
            "document": { "dsl": "1.0.0", "namespace": "default", "name": "tour", "version": "1.0.0", "title": name },
        });
        let definition_map = definition.as_object_mut().expect("an object");
        definition_map.extend(more.as_object().cloned().unwrap_or_default());
        definition_map.insert("do".into(), steps);
        let made = self.call(
            "automation.flow.create",
            json!({ "name": name, "definition": definition }),
        );
        made["id"].as_str().expect("an id").to_owned()
    }
    fn remove(&self, id: &str) {
        let _ = self
            .0
            .call_value("automation.flow.turnoff", &json!({ "id": id }));
        self.call("automation.flow.delete", json!({ "id": id }));
    }
    fn definition(&self, name: &str) -> (String, i64, Value) {
        let flows = self.call("automation.flow.list", json!({ "format": "document" }));
        let flows = flows.as_array().cloned().unwrap_or_default();
        let flow = flows.into_iter().find(|flow| flow["name"] == name);
        let flow = flow.unwrap_or_else(|| panic!("{name} is not saved"));
        let id = flow["id"].as_str().expect("an id").to_owned();
        let flow = self.call("automation.flow.get", json!({ "id": id }));
        let revision = flow["draftRevision"].as_i64().expect("a revision");
        (id, revision, flow["definition"].clone())
    }
}

/// A name nobody else gives, so that a tour throws away only what it made.
fn own_name(what: &str) -> String {
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    let second = now.map(|time| time.as_millis()).unwrap_or_default();
    format!("Tour of flows {what} {second}")
}
fn go<const N: usize>(tour: &mut Tour, places: [&str; N]) {
    let route = Route::of(places);
    tour.update(|window, cx| ows_ui::open(route, window, cx));
}
/// Chooses in a menu by the words of the option.
fn choose(tour: &mut Tour, button: &str, label: &str) {
    tour.wait(button);
    tour.click(button);
    let option = format!("choose {label}");
    tour.wait(&option);
    tour.click(&option);
    tour.wait_gone(&option);
}
/// The first thing on the screen whose name begins so.
fn named(tour: &Tour, start: &str) -> String {
    let names = tour.names();
    let name = names.iter().find(|name| name.starts_with(start)).cloned();
    name.unwrap_or_else(|| panic!("no {start} among {names:?}"))
}
/// Presses the button of a dialog that does what it says, once the dialog stands still.
fn confirm(tour: &mut Tour) {
    tour.wait("confirm");
    tour.pass(Duration::from_millis(400));
    tour.click("confirm");
    tour.wait_gone("confirm");
}
/// Takes something out of a dialog that lists what there is, once the dialog stands still.
fn take(tour: &mut Tour, value: &str) {
    let option = format!("option {value}");
    tour.wait(&option);
    tour.pass(Duration::from_millis(400));
    tour.click(&option);
    tour.wait_gone(&option);
}
/// Fills a field, in place of what stood in it.
fn fill(tour: &mut Tour, name: &str, words: &str) {
    tour.wait(name);
    tour.click(name);
    tour.keys("secondary-a");
    tour.write(words);
}
/// Waits until the draft is saved and checked.
fn saved(tour: &mut Tour) {
    tour.pass(Duration::from_millis(1800));
}

/// The home, the lists and the library, without changing anything.
fn look_around(look: &str, language: Language) {
    let Some(mut tour) = begin("flows-around", look, language) else {
        return;
    };
    tour.wait("scratch");
    tour.pass(Duration::from_millis(500));
    tour.shot("discover");
    for place in ["mine", "activity", "traces", "catalog"] {
        tour.click(&format!("place {place}"));
        tour.pass(Duration::from_millis(900));
        tour.shot(place);
    }
    for tab in ["mine", "shared", "catalog", "nodes"] {
        tour.click(&format!("place connections/{tab}"));
        tour.pass(Duration::from_millis(700));
        tour.shot(&format!("connections-{tab}"));
    }
}

walks!(look_around);
