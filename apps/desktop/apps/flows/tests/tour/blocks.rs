//! Steps that hold steps, wait or choose from a list, and a message that is written with its preview.

use crate::{Server, begin, edit, fill, go, own_name, saved};
use ows_ui::Language;
use serde_json::json;
use std::time::Duration;

fn blocks(look: &str, language: Language) {
    let Some(mut tour) = begin("flows-blocks", look, language) else {
        return;
    };
    let name = edit::make(&mut tour, "blocks");
    let mut add = |place: &str, entry: &str, shot: &str| {
        edit::add(&mut tour, place, "", entry);
        tour.pass(Duration::from_millis(500));
        tour.click("fit");
        tour.pass(Duration::from_millis(300));
        tour.shot(shot);
    };
    add("/do#0", "loop", "loop");
    add("/do/0/forEach/do#0", "checkIf", "loop-choice");
    add("/do#1", "filter", "filter");
    add("/do#2", "wait", "wait");
    add("/do#3", "listen", "listen");
    add("/do#4", "try", "try");
    saved(&mut tour);
    tour.click("checks");
    tour.pass(Duration::from_millis(500));
    tour.shot("wrong");
    tour.click("go-to 0");
    tour.pass(Duration::from_millis(400));
    tour.shot("gone-to");
    let (id, _, definition) = Server::new().definition(&name);
    let kinds = definition["do"].as_array().expect("steps").iter();
    let kinds: Vec<_> = kinds
        .filter_map(|step| step.as_object()?.keys().next())
        .collect();
    assert_eq!(kinds, ["forEach", "filter", "wait", "waitFor", "tryThis"]);
    Server::new().remove(&id);
}

/// The keyboard and the pointer on the chart: the next step, a step dragged elsewhere, a step copied and deleted.
fn chart(look: &str, language: Language) {
    let Some(mut tour) = begin("flows-chart", look, language) else {
        return;
    };
    let server = Server::new();
    let make =
        |title: &str| json!({ "call": "todos.item.create:1@default", "with": { "title": title } });
    let steps =
        json!([{ "first": make("One") }, { "second": make("Two") }, { "third": make("Three") }]);
    let name = own_name("chart");
    let id = server.flow(&name, json!({}), steps);
    go(&mut tour, ["flows", "f", &id]);
    tour.wait("step first");
    tour.click("step first");
    tour.pass(Duration::from_millis(400));
    tour.keys("down");
    tour.pass(Duration::from_millis(400));
    tour.shot("next");
    tour.drag("step third", "place /do#0", |tour| {
        tour.pass(Duration::from_millis(100));
        tour.shot("dragged");
    });
    saved(&mut tour);
    tour.shot("dropped");
    let order = |definition: &serde_json::Value| -> Vec<String> {
        let steps = definition["do"].as_array().into_iter().flatten();
        steps
            .filter_map(|step| step.as_object()?.keys().next().cloned())
            .collect()
    };
    assert_eq!(
        order(&server.definition(&name).2),
        ["third", "first", "second"]
    );
    tour.click("step second");
    tour.keys("secondary-d");
    saved(&mut tour);
    tour.shot("copied");
    assert_eq!(
        order(&server.definition(&name).2),
        ["third", "first", "second", "second2"]
    );
    tour.click("step first");
    tour.keys("backspace");
    saved(&mut tour);
    assert_eq!(
        order(&server.definition(&name).2),
        ["third", "second", "second2"]
    );
    tour.keys("secondary-z");
    saved(&mut tour);
    assert_eq!(
        order(&server.definition(&name).2),
        ["third", "first", "second", "second2"]
    );
    tour.shot("back");
    // A change by another program shows by itself.
    let (_, revision, mut definition) = server.definition(&name);
    definition["do"] = json!([{ "elsewhere": make("Written elsewhere") }]);
    server.call(
        "automation.flow.update",
        json!({ "id": id, "expectedRevision": revision, "definition": definition }),
    );
    tour.wait("step elsewhere");
    tour.shot("refreshed");
    server.remove(&id);
}

fn message(look: &str, language: Language) {
    let Some(mut tour) = begin("flows-message", look, language) else {
        return;
    };
    let server = Server::new();
    let name = own_name("message");
    let input = json!({ "input": { "schema": { "document": { "type": "object",
        "properties": { "sum": { "type": "number" } }, "required": ["sum"] } } } });
    let id = server.flow(&name, input, json!([]));
    go(&mut tour, ["flows", "f", &id]);
    edit::add(&mut tour, "/do#0", "", "chat.flowmessage.send");
    tour.wait("recipient");
    tour.click("recipient");
    tour.write("gra");
    tour.pass(Duration::from_millis(1500));
    tour.shot("recipients");
    let first = tour
        .names()
        .into_iter()
        .find(|name| name.starts_with("recipient "));
    let first = first.expect("somebody to send to");
    tour.click(&first);
    tour.wait_gone(&first);
    fill(&mut tour, "message-text", "The sum is in: ");
    tour.pass(Duration::from_millis(300));
    saved(&mut tour);
    tour.shot("written");
    tour.click("preview-message");
    tour.pass(Duration::from_millis(900));
    tour.shot("preview");
    tour.click("apply-message");
    saved(&mut tour);
    let step = server.definition(&name).2["do"][0].to_string();
    assert!(step.contains("The sum is in"), "{step}");
    server.remove(&id);
}

walks!(blocks, chart, message);
