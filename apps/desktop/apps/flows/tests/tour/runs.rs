//! Runs that did not go well, what another person shares, and the library of everything a flow can do.

use crate::{Server, begin, fill, go, needs, own_name, saved};
use ows_ui::Language;
use serde_json::{Value, json};
use std::time::Duration;

fn trouble(look: &str, language: Language) {
    let Some(mut tour) = begin("flows-trouble", look, language) else {
        return;
    };
    let server = Server::new();
    let failing = server.flow(
        &own_name("failing"),
        json!({}),
        json!([
            { "first": { "set": { "note": "ready" } } },
            { "change": { "call": "todos.item.update:1@default", "with": { "item": "no-such-item", "title": "New" } } },
            { "after": { "set": { "note": "done" } } },
        ]),
    );
    let failed = server.run(&failing);
    let asking = server.flow(
        &own_name("asking"),
        json!({}),
        json!([
            { "eachOne": { "for": { "each": "item", "in": "${ [1, 2, 3] }", "at": "index" },
                "do": [{ "keep": { "set": { "number": "${ $item }" } } }] } },
            { "ask": { "call": "automation.decision.ask:1@default", "with": { "message": "Go on?" } } },
        ]),
    );
    let waiting = server.run(&asking);
    go(&mut tour, ["flows", "r", &failed]);
    tour.wait("resume");
    tour.shot("failed");
    tour.click("resume");
    tour.pass(Duration::from_millis(2500));
    tour.wait("resume");
    tour.shot("failed-again");
    go(&mut tour, ["flows", "r", &waiting]);
    tour.wait("approve");
    tour.shot("asks");
    tour.click("step keep");
    tour.pass(Duration::from_millis(400));
    tour.shot("each-item");
    tour.click("cancel-run");
    tour.wait("state cancelled");
    tour.shot("cancelled");
    go(&mut tour, ["flows", "activity"]);
    tour.pass(Duration::from_millis(1200));
    tour.shot("listed");
    server.remove(&failing);
    server.remove(&asking);
}

/// A flow of another person: `OWS_TOUR_OTHER_COOKIE` is theirs.
fn shared(look: &str, language: Language) {
    let Some(cookie) = needs("flows-shared", look, "OWS_TOUR_OTHER_COOKIE") else {
        return;
    };
    let Some(mut tour) = begin("flows-shared", look, language) else {
        return;
    };
    let cookie = std::fs::read_to_string(cookie).expect("OWS_TOUR_OTHER_COOKIE names a file");
    let (mine, theirs) = (Server::new(), Server::with(cookie.trim()));
    let name = own_name("shared");
    let steps = json!([{ "makeTask": { "call": "todos.item.create:1@default", "with": { "title": "Water the plants" } } }]);
    let id = theirs.flow(&name, json!({}), steps);
    let me: Value = mine.0.get("/workspace-api/session").expect("a session");
    let me = &me["principal"]["user"]["id"];
    theirs.call(
        "drive.access.grant",
        json!({ "id": id, "subject": { "kind": "user", "id": me }, "role": "viewer" }),
    );
    go(&mut tour, ["flows", "mine"]);
    fill(&mut tour, "search-flows", &name);
    tour.wait(&format!("flow {name}"));
    tour.shot("listed");
    go(&mut tour, ["flows", "f", &id]);
    tour.wait("step makeTask");
    tour.click("step makeTask");
    tour.pass(Duration::from_millis(700));
    tour.shot("read-only");
    // A copy is one's own: it can be changed, and the flow it was made from stays as it is.
    let copy = [("name", (&name).into())];
    let copy = language.text_with("flows.editor.copyName", &copy);
    tour.click("make-copy");
    tour.wait_gone("make-copy");
    tour.wait("step makeTask");
    tour.click("step makeTask");
    fill(
        &mut tour,
        "/do/0/makeTask/with/title",
        "Water my own plants",
    );
    saved(&mut tour);
    tour.shot("copied");
    let (own, _, definition) = mine.definition(&copy);
    assert_eq!(
        definition["do"][0]["makeTask"]["with"]["title"],
        "Water my own plants"
    );
    let own = mine.call("automation.flow.get", json!({ "id": own }));
    assert_eq!((&own["owner"]["id"], &own["enabled"]), (me, &json!(false)));
    let before = theirs.call("automation.flow.get", json!({ "id": id }));
    let title = &before["definition"]["do"][0]["makeTask"]["with"]["title"];
    assert_eq!(title, "Water the plants");
    mine.remove(own["id"].as_str().expect("an id"));
    theirs.remove(&id);
}

/// More runs than are shown at once.
fn many(look: &str, language: Language) {
    let Some(mut tour) = begin("flows-many", look, language) else {
        return;
    };
    let server = Server::new();
    let name = own_name("many");
    let id = server.flow(
        &name,
        json!({}),
        json!([{ "note": { "set": { "note": 1 } } }]),
    );
    server.run(&id);
    for _ in 0..69 {
        server.run_again(&id);
    }
    let runs = json!({ "flow": id, "format": "document", "limit": 100 });
    let all = |runs: &Value| {
        let runs = runs.as_array().into_iter().flatten();
        runs.filter(|run| run["state"] == "done").count() == 70
    };
    server.until("automation.run.list", &runs, all);
    go(&mut tour, ["flows", "f", &id]);
    tour.wait("runs");
    tour.click("runs");
    tour.pass(Duration::from_millis(900));
    for _ in 0..6 {
        tour.scroll("panel", 900.);
    }
    tour.shot("first");
    tour.click("more-runs");
    tour.wait_gone("more-runs");
    for _ in 0..6 {
        tour.scroll("panel", 900.);
    }
    tour.shot("all");
    server.remove(&id);
}

fn library(look: &str, language: Language) {
    let Some(mut tour) = begin("flows-library", look, language) else {
        return;
    };
    let server = Server::new();
    go(&mut tour, ["flows", "catalog"]);
    tour.wait("search-steps");
    tour.click("search-steps");
    tour.write("todos.item.create");
    tour.wait("entry todos.item.create");
    tour.click("entry todos.item.create");
    tour.pass(Duration::from_millis(1500));
    tour.shot("entry");
    if tour.sees("technical") {
        tour.click("technical");
        tour.pass(Duration::from_millis(300));
        tour.shot("technical");
    }
    tour.wait("create-with");
    tour.click("create-with");
    tour.wait("step itemCreate");
    tour.shot("made");
    // It has no name of the tour's own yet: other tours make flows meanwhile.
    let name = own_name("library");
    fill(&mut tour, "flow-name", &name);
    tour.keys("enter");
    saved(&mut tour);
    let (id, _, definition) = server.definition(&name);
    assert_eq!(
        definition["do"][0]["itemCreate"]["call"],
        "todos.item.create:1@default"
    );
    server.remove(&id);
}

walks!(trouble, shared, many, library);
