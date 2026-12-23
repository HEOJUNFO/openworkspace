//! A flow made from nothing, changed in every way the chart and the panel have, and thrown away again.

use crate::{Server, begin, choose, fill, named, own_name, saved, take};
use ows_ui::{Language, tour::Tour};
use std::time::Duration;

/// Begins a flow from nothing and names it.
pub fn make(tour: &mut Tour, what: &str) -> String {
    tour.wait("scratch");
    tour.click("scratch");
    let name = own_name(what);
    fill(tour, "flow-name", &name);
    tour.keys("enter");
    name
}
/// Puts a step in at a place of the chart, found by the words typed.
pub fn add(tour: &mut Tour, place: &str, words: &str, entry: &str) {
    let place = format!("place {place}");
    tour.wait(&place);
    tour.click(&place);
    tour.wait("search-steps");
    tour.write(if words.is_empty() { entry } else { words });
    let entry = format!("entry {entry}");
    tour.wait(&entry);
    tour.click(&entry);
    tour.wait_gone("add-step");
}
pub fn throw_away(tour: &mut Tour) {
    tour.click("more");
    tour.wait("trash");
    tour.click("trash");
    tour.wait("place mine");
}

fn edit(look: &str, language: Language) {
    let Some(mut tour) = begin("flows-edit", look, language) else {
        return;
    };
    let server = Server::new();
    let name = make(&mut tour, "editing");
    tour.shot("empty");
    tour.click("place /do#0");
    tour.wait("search-steps");
    tour.shot("library");
    tour.keys("escape");
    tour.wait_gone("add-step");
    // A value the flow asks for, for the steps to read.
    tour.wait("add-value");
    tour.click("add-value");
    fill(&mut tour, "value 0", "amount");
    tour.wait("kind 0");
    choose(&mut tour, "kind 0", &language.text("flows.type.number"));
    tour.shot("values");
    add(&mut tour, "/do#0", "todos.item.create", "todos.item.create");
    tour.pass(Duration::from_millis(900));
    tour.shot("step");
    let title = tour
        .names()
        .into_iter()
        .find(|name| name.ends_with("/with/title"));
    let title = title.expect("a title");
    fill(&mut tour, &title, "Check the sum of ");
    tour.click(&format!("variable {title}"));
    tour.pass(Duration::from_millis(500));
    tour.shot("variables");
    tour.keys("enter");
    saved(&mut tour);
    tour.shot("filled");
    // A choice, with a condition on the value and a step on its first path.
    add(&mut tour, "/do#1", "", "checkIf");
    tour.pass(Duration::from_millis(500));
    tour.shot("choice");
    let left = named(&tour, "variable left ");
    tour.click(&left);
    take(&mut tour, "$workflow.input.amount");
    let operator = named(&tour, "operator ");
    choose(&mut tour, &operator, &language.text("flows.operator.more"));
    let right = named(&tour, "right ");
    fill(&mut tour, &right, "100");
    let rule = named(&tour, "add-rule ");
    tour.click(&rule);
    tour.pass(Duration::from_millis(300));
    tour.shot("condition");
    let drop = tour
        .names()
        .into_iter()
        .filter(|name| name.starts_with("drop "));
    let drop = drop.last().expect("a second rule");
    tour.click(&drop);
    saved(&mut tour);
    tour.shot("branches");
    // Order, a copy, and what is undone.
    tour.click("step itemCreate");
    tour.wait("copy-step");
    tour.click("copy-step");
    tour.wait("step itemCreate2");
    tour.click("move-down");
    saved(&mut tour);
    tour.shot("moved");
    tour.click("move-to");
    tour.pass(Duration::from_millis(400));
    tour.shot("move-to");
    tour.keys("escape");
    tour.click("remove-step");
    tour.wait_gone("step itemCreate2");
    tour.click("undo");
    tour.wait("step itemCreate2");
    tour.click("redo");
    tour.wait_gone("step itemCreate2");
    saved(&mut tour);
    let (id, revision, definition) = server.definition(&name);
    let choice = definition["do"][1].to_string();
    assert!(choice.contains("$workflow.input.amount > 100"), "{choice}");
    let checked = server.call(
        "automation.flow.verify",
        serde_json::json!({ "id": id, "revision": revision }),
    );
    assert_eq!(checked["findings"], serde_json::json!([]), "{checked}");
    // What the flow keeps of itself.
    tour.click("more");
    tour.wait("versions");
    tour.shot("more");
    tour.click("versions");
    tour.pass(Duration::from_millis(700));
    tour.shot("versions");
    tour.click("more");
    tour.wait("export");
    tour.click("export");
    tour.wait("json");
    tour.pass(Duration::from_millis(500));
    tour.shot("export");
    let place = std::env::temp_dir().join(format!("{name}.yaml"));
    tour.answer([place.clone()]);
    tour.click("save-document");
    tour.wait_gone("save-document");
    let kept = std::fs::read_to_string(&place).expect("the document is saved");
    assert!(kept.contains("amount"), "{kept}");
    let _ = std::fs::remove_file(&place);
    tour.click("zoom-out");
    tour.click("zoom-out");
    tour.shot("zoomed");
    tour.click("fit");
    throw_away(&mut tour);
}

walks!(edit);
