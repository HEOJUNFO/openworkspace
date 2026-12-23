//! What the tours share: the client on the test workspace, and what the model stand-in answers there.

#![allow(dead_code)]

use ows_shell::testing::tour;
use ows_ui::{Language, tour::Tour};
use serde_json::{Value, json};

pub fn start(name: &str, look: &str, language: Language) -> Option<Tour> {
    start_with(name, look, language, vec![])
}
/// With other apps beside these.
pub fn start_with(
    name: &str,
    look: &str,
    language: Language,
    others: Vec<ows_ui::Entry>,
) -> Option<Tour> {
    let mut entries = vec![ows_copilot::copilot(), ows_copilot::agent()];
    entries.extend(others);
    let tour = tour(name, look, language, (1280., 800.), entries)?;
    rest();
    Some(tour)
}

/// Lets the agent finish what an earlier tour gave it, and forgets the answers nobody asked for: each would be taken
/// for one that is meant for this tour.
fn rest() {
    if let Some(model) = model() {
        let reset = ureq::post(format!("{model}/stub/reset")).send_empty();
        reset.expect("the stand-in forgets");
    }
    for _ in 0..40 {
        let status = call("copilot.agent.status", json!({}));
        let busy = |run: &Value| run["state"] == "running";
        if !status["current"]
            .as_array()
            .is_some_and(|all| all.iter().any(busy))
        {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(250));
    }
}

/// Opens an address, as a link does.
pub fn go(tour: &mut Tour, address: &str) {
    let route = ows_ui::Route::parse(&format!("#/{address}"), "").expect("an address");
    tour.update(|window, cx| ows_ui::open(route, window, cx));
}

/// Whether there is a model to script: `OWS_TOUR_MODEL` is the address of `tests/support/model-stub.mjs`.
pub fn model() -> Option<String> {
    std::env::var("OWS_TOUR_MODEL").ok()
}

/// Says what the model answers next, in order. `promptIncludes` in an answer keeps it for the call that says so.
pub fn script(answers: Value) {
    let Some(model) = model() else {
        return;
    };
    let body = json!({ "model": "gpt-4.1", "responses": answers });
    ureq::post(format!("{model}/stub/script"))
        .send_json(body)
        .expect("the stand-in takes its script");
}

/// A word that is this run's own.
pub fn stamp() -> String {
    let now = std::time::SystemTime::UNIX_EPOCH.elapsed().unwrap();
    (now.as_millis() % 100_000_000).to_string()
}

/// Calls the workspace as the tour's person, to make what a stop needs or to see what it did.
pub fn call(id: &str, input: Value) -> Value {
    let (address, cookie) = Tour::at().expect("a workspace that runs");
    let answer = ureq::post(format!("{address}/workspace-api/capabilities/{id}"))
        .header("cookie", cookie.trim())
        .header("origin", &address)
        .send_json(input);
    let mut answer = answer.unwrap_or_else(|error| panic!("{id}: {error}"));
    answer.body_mut().read_json().unwrap_or(Value::Null)
}
/// One call of a tool the model may make. The first of a run has to be the search that offers the others.
pub fn tool(name: &str, arguments: Value) -> Value {
    json!({ "toolCalls": [{ "name": name, "arguments": arguments }] })
}
pub fn finds(query: &str) -> Value {
    tool("find_workspace_tools", json!({ "query": query }))
}
/// The answers of one run, each kept for the run that says `mark`.
pub fn answers(mark: &str, answers: impl IntoIterator<Item = Value>) {
    let answers = answers.into_iter().map(|mut answer| {
        answer["promptIncludes"] = mark.into();
        answer
    });
    script(answers.collect());
}

/// Waits for the server to have done something.
pub fn until(what: &str, done: impl Fn() -> bool) {
    for _ in 0..80 {
        if done() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(250));
    }
    panic!("{what}");
}
