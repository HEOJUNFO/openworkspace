//! What a person does with the flows they have: a favorite, on and off, what the list shows, an approval, and a trace.

use crate::{Server, begin, choose, confirm, fill, go, own_name};
use ows_ui::Language;
use serde_json::{Value, json};
use std::time::Duration;

fn keeping(look: &str, language: Language) {
    let Some(mut tour) = begin("flows-keeping", look, language) else {
        return;
    };
    let server = Server::new();
    let name = own_name("keeping");
    let steps = json!([
        { "ask": { "call": "automation.decision.ask:1@default", "with": { "message": format!("May {name} go on?") } } },
        { "after": { "set": { "note": "done" } } },
    ]);
    let id = server.flow(&name, json!({}), steps);
    let flow = || server.call("automation.flow.get", json!({ "id": id }));
    go(&mut tour, ["flows", "mine"]);
    fill(&mut tour, "search-flows", &name);
    tour.wait(&format!("star {name}"));
    tour.click(&format!("star {name}"));
    choose(
        &mut tour,
        "filter-view",
        &language.text("flows.catalog.favorites"),
    );
    tour.wait(&format!("on {name}"));
    tour.click(&format!("on {name}"));
    tour.pass(Duration::from_millis(1200));
    tour.shot("favorite-on");
    assert_eq!(flow()["enabled"], true);
    // A run is started by hand from the list, and waits for an answer.
    tour.click(&format!("run {name}"));
    confirm(&mut tour);
    tour.wait("approve");
    go(&mut tour, ["flows", "activity"]);
    let approve = format!("approve May {name} go on?");
    tour.wait(&approve);
    tour.shot("asked");
    tour.click(&approve);
    tour.pass(Duration::from_millis(2000));
    tour.shot("answered");
    let runs = server.call(
        "automation.run.list",
        json!({ "flow": id, "format": "document" }),
    );
    let run = &runs[0];
    assert_eq!(run["state"], "done", "{runs}");
    let run = run["id"].as_str().expect("a run").to_owned();
    go(&mut tour, ["flows", "r", &run]);
    tour.wait("open-trace");
    tour.shot("done");
    tour.click("open-trace");
    tour.wait("timeline");
    tour.shot("trace");
    go(&mut tour, ["flows", "mine"]);
    fill(&mut tour, "search-flows", &name);
    tour.wait(&format!("on {name}"));
    tour.click(&format!("on {name}"));
    tour.pass(Duration::from_millis(1200));
    assert_eq!(flow()["enabled"], false);
    choose(
        &mut tour,
        "filter-status",
        &language.text("flows.editor.on"),
    );
    tour.wait("clear-filters");
    tour.pass(Duration::from_millis(400));
    tour.shot("none-found");
    tour.click("clear-filters");
    fill(&mut tour, "search-flows", &name);
    tour.wait(&format!("star {name}"));
    tour.click(&format!("star {name}"));
    server.remove(&id);
    tour.wait_gone(&format!("flow {name}"));
    let left: Value = server.call("automation.flow.list", json!({ "format": "document" }));
    assert!(!left.to_string().contains(&name));
}

/// A no, given in Activity and on the page of the run, and the trace of a run found by what names it.
fn declining(look: &str, language: Language) {
    let Some(mut tour) = begin("flows-declining", look, language) else {
        return;
    };
    let server = Server::new();
    let name = own_name("declining");
    let steps = json!([
        { "ask": { "call": "automation.decision.ask:1@default", "with": { "message": format!("May {name} go out?") },
            "export": { "as": "${ $context + { ask: . } }" } } },
        { "answered": { "set": { "approved": "${ $context.ask.approved }" } } },
    ]);
    let id = server.flow(&name, json!({}), steps);
    let answer = |run: &Value| run["steps"][0]["outputValue"]["approved"].clone();
    let first = server.run(&id);
    go(&mut tour, ["flows", "activity"]);
    let decline = format!("decline May {name} go out?");
    tour.wait(&decline);
    tour.shot("asked");
    tour.click(&decline);
    tour.wait_gone(&decline);
    tour.shot("declined");
    let ended = server.ended(&first);
    assert_eq!(
        (&ended["state"], answer(&ended)),
        (&json!("done"), json!(false))
    );
    let second = server.run(&id);
    go(&mut tour, ["flows", "r", &second]);
    tour.wait("decline");
    tour.shot("run-asks");
    tour.click("decline");
    tour.wait("state done");
    tour.click("step ask");
    tour.shot("run-declined");
    assert_eq!(answer(&server.ended(&second)), json!(false));

    // The first run is not the newest trace, which is the one shown by itself.
    let traces = server.call("automation.trace.list", json!({ "flowRunId": first }));
    let trace = &traces["traces"][0];
    let text = |key: &str| trace[key].as_str().expect(key).to_owned();
    go(&mut tour, ["flows", "traces"]);
    tour.wait("timeline");
    let found = format!("trace {}", text("traceId"));
    assert!(!tour.sees(&found));
    fill(&mut tour, "trace-search", &text("traceId"));
    tour.click("open-trace");
    tour.wait(&found);
    tour.shot("trace-found");
    // A trace nobody has says so, and a whole `traceparent` leads back.
    fill(&mut tour, "trace-search", &"ab".repeat(16));
    tour.keys("enter");
    tour.wait_gone(&found);
    tour.shot("trace-unknown");
    fill(&mut tour, "trace-search", &text("traceparent"));
    tour.keys("enter");
    tour.wait(&found);
    server.remove(&id);
}

walks!(keeping, declining);
