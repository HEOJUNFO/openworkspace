//! A flow that is tried, turned on, run by hand, looked at afterwards, and answered where it waits.

use crate::{Server, begin, fill, go, own_name, saved};
use ows_ui::Language;
use serde_json::json;
use std::time::Duration;

fn trying(look: &str, language: Language) {
    let Some(mut tour) = begin("flows-try", look, language) else {
        return;
    };
    let server = Server::new();
    let name = own_name("trying");
    let input = json!({ "input": { "schema": { "document": { "type": "object",
        "properties": { "amount": { "type": "number" }, "note": { "type": "string", "description": "What it is for" } }, "required": ["amount"] } } } });
    let steps = json!([
        { "remember": { "set": { "sum": "${ $workflow.input.amount }" } } },
        { "ask": { "call": "automation.decision.ask:1@default", "with": { "message": "Is this right?" },
            "export": { "as": "${ $context + { ask: . } }" } } },
        { "makeTask": { "call": "todos.item.create:1@default", "with": { "title": format!("${{ \"{name}: pay \\($workflow.input.note)\" }}") } } },
    ]);
    let id = server.flow(&name, input, steps);
    go(&mut tour, ["flows", "f", &id]);
    tour.wait("step starter");
    saved(&mut tour);
    tour.click("checks");
    tour.pass(Duration::from_millis(500));
    tour.shot("checks");
    tour.click("test");
    fill(&mut tour, "value amount", "150");
    fill(&mut tour, "value note", "paper");
    tour.shot("test");
    tour.click("start-test");
    tour.pass(Duration::from_millis(2500));
    tour.shot("test-asks");
    // The approval is this person's own to give.
    let answer = if tour.sees("confirm-step") {
        "confirm-step"
    } else {
        "approve"
    };
    tour.click(answer);
    tour.pass(Duration::from_millis(2500));
    tour.shot("test-goes-on");
    if tour.sees("approve") {
        tour.click("approve");
        tour.pass(Duration::from_millis(2500));
    }
    if tour.sees("confirm-step") {
        tour.click("confirm-step");
        tour.pass(Duration::from_millis(2500));
    }
    tour.shot("test-done");
    // On, and run by hand from the list.
    tour.click("turn");
    tour.pass(Duration::from_millis(1500));
    tour.shot("on");
    go(&mut tour, ["flows", "mine"]);
    let run = format!("run {name}");
    // What is said in the corner covers the end of a long list for a while.
    fill(&mut tour, "search-flows", &name);
    tour.wait(&run);
    tour.shot("listed");
    tour.click(&run);
    fill(&mut tour, "value amount", "7");
    tour.shot("run-asks");
    tour.click("confirm");
    tour.pass(Duration::from_millis(3000));
    tour.shot("run");
    go(&mut tour, ["flows", "activity"]);
    tour.pass(Duration::from_millis(1200));
    tour.shot("activity");
    go(&mut tour, ["flows", "f", &id]);
    tour.wait("runs");
    tour.click("runs");
    tour.pass(Duration::from_millis(1200));
    tour.shot("history");
    server.remove(&id);
    server.forget_tasks(&name);
}

walks!(trying);
