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

walks!(keeping);
