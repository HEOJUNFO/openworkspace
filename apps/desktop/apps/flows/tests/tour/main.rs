//! Flows, walked through as a person: `OWS_TOUR=… OWS_TOUR_COOKIE=… cargo test -p ows-flows --test tour -- --ignored`.
//! Some tours need more than a workspace, which variables name: see `needs`. A tour that lacks it says `SKIPPED`, though
//! the harness counts it as passed.

/// Every walk goes twice: once in Chinese on light ground, once in English on dark, in another palette.
macro_rules! walks {
    ($($walk:ident),+) => {
        mod light_in_chinese {
            $(#[test]
            #[ignore = "needs a workspace that runs"]
            fn $walk() {
                super::$walk("slack:light", ows_ui::Language::Chinese);
            })+
        }
        mod dark_in_english {
            $(#[test]
            #[ignore = "needs a workspace that runs"]
            fn $walk() {
                super::$walk("slack.emerald:dark", ows_ui::Language::English);
            })+
        }
    };
}

mod beginning;
mod blocks;
mod edit;
mod files;
mod keeping;
mod lists;
mod nodes;
mod outside;
mod own;
mod runs;
mod sources;
mod start;
mod steps;
mod timing;
mod trying;
mod unanswered;

use ows_client::{Address, Api, Client};
use ows_shell::testing::tour;
use ows_ui::{Language, Route, tour::Tour};
use serde_json::{Value, json};
use std::{
    env,
    io::{Write, stderr},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

const SIZE: (f32, f32) = (1360., 860.);

/// Says that a tour is left out, and why, past the harness: that would keep it to itself and count the tour as passed.
fn left_out(name: &str, look: &str, variable: &str, what: &str) {
    let said = format!(
        "SKIPPED {name} in {look}, nothing was tested: {variable} is not set, which {what}.\n"
    );
    // In one piece, as the harness writes in between.
    let _ = stderr().write_all(said.as_bytes());
}

/// What a tour needs beside the workspace, by the variable that names it. None leaves the tour out.
fn needs(name: &str, look: &str, variable: &str) -> Option<String> {
    let found = env::var(variable).ok();
    if found.is_none() {
        let what = match variable {
            "OWS_TOUR_MODEL" => "names the stand-in for a model, `tests/support/model-stub.mjs`",
            "OWS_TOUR_SERVICE" => {
                "names the stand-in for a service, `tests/support/mcp-service.mjs`"
            }
            "OWS_TOUR_DATA" => "names a service that answers rows as JSON without asking who calls",
            "OWS_TOUR_OTHER_COOKIE" => "names the file with the session of a second person",
            "OWS_TOUR_ALONE" => {
                "says that nobody else uses the workspace, whose settings the tour changes"
            }
            _ => "names what the tour needs",
        };
        left_out(name, look, variable, what);
    }
    found
}

/// Where the workspace is, and who tours it.
fn place(name: &str, look: &str) -> Option<(String, String)> {
    let place = Tour::at();
    if place.is_none() {
        let what = "name the workspace to tour and the session of whoever tours it";
        left_out(name, look, "OWS_TOUR or OWS_TOUR_COOKIE", what);
    }
    place
}

fn begin(name: &str, look: &str, language: Language) -> Option<Tour> {
    place(name, look)?;
    let mut tour = tour(name, look, language, SIZE, vec![ows_flows::entry()])?;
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
    /// Deletes a flow, and leaves nobody asked for a decision about it.
    fn remove(&self, id: &str) {
        let asked = self.call("automation.decision.list", json!({ "state": "pending" }));
        let asked = asked.as_array().into_iter().flatten();
        for one in asked.filter(|one| one["flow"] == id) {
            let answer = json!({ "id": one["id"], "approved": false });
            self.call("automation.decision.answer", answer);
        }
        let _ = self
            .0
            .call_value("automation.flow.turnoff", &json!({ "id": id }));
        self.call("automation.flow.delete", json!({ "id": id }));
    }
    /// Turns a flow's draft on and runs it as it is.
    fn run(&self, id: &str) -> String {
        let flow = self.call("automation.flow.get", json!({ "id": id }));
        let revision = &flow["draftRevision"];
        self.call(
            "automation.flow.turnon",
            json!({ "id": id, "revision": revision }),
        );
        self.run_again(id)
    }
    fn run_again(&self, id: &str) -> String {
        let input = json!({ "id": id, "mode": "live", "input": {} });
        let run = self.call("automation.flow.run", input);
        run["run"].as_str().expect("a run").to_owned()
    }
    /// Asks until the answer holds, as for what is done after the answer to the call that asked for it.
    fn until(&self, id: &str, input: &Value, holds: impl Fn(&Value) -> bool) -> Value {
        for _ in 0..60 {
            let answer = self.call(id, input.clone());
            if holds(&answer) {
                return answer;
            }
            std::thread::sleep(Duration::from_millis(250));
        }
        panic!(
            "{id} did not come to say it: {}",
            self.call(id, input.clone())
        );
    }
    fn ended(&self, run: &str) -> Value {
        let ended = |run: &Value| {
            let state = run["state"].as_str().unwrap_or_default();
            ["done", "failed", "cancelled"].contains(&state)
        };
        self.until("automation.run.get", &json!({ "id": run }), ended)
    }
    /// The to-dos whose titles begin so.
    fn tasks(&self, start: &str) -> Vec<Value> {
        let all = self.call("todos.item.list", json!({}));
        let all = all["items"].as_array().cloned().unwrap_or_default();
        let begins = |one: &Value| {
            one["title"]
                .as_str()
                .is_some_and(|it| it.starts_with(start))
        };
        all.into_iter().filter(begins).collect()
    }
    fn forget_tasks(&self, start: &str) {
        for one in self.tasks(start) {
            self.call("todos.item.delete", json!({ "item": one["id"] }));
        }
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
/// Waits until something keeps its place. A page shows what it kept, then what the workspace says now, and what
/// the second answer leaves out moves the rest.
fn still(tour: &mut Tour, name: &str) {
    let mut place = tour.wait(name);
    let mut passes = 0;
    while passes < 12 {
        tour.pass(Duration::from_millis(60));
        let now = tour.wait(name);
        passes = if now == place { passes + 1 } else { 0 };
        place = now;
    }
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
