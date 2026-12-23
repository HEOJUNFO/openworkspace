//! A list that is real: the open to-dos of the person, filtered by a word, and each of those that are left done in turn.

use crate::{Server, begin, choose, edit, fill, go, named, own_name, saved, take};
use ows_ui::{Language, tour::Tour};
use serde_json::{Value, json};
use std::time::Duration;

/// Finds one among many in a dialog, and takes it.
fn find(tour: &mut Tour, button: &str, words: &str, value: &str) {
    tour.wait(button);
    tour.click(button);
    tour.wait("search");
    tour.pass(Duration::from_millis(400));
    tour.write(words);
    take(tour, value);
}

fn lists(look: &str, language: Language) {
    let Some(mut tour) = begin("flows-lists", look, language) else {
        return;
    };
    let server = Server::new();
    let name = own_name("lists");
    for what in ["water the plants", "water the lawn", "read a book"] {
        let title = format!("{name}: {what}");
        server.call("todos.item.create", json!({ "title": title }));
    }
    let steps = json!([
        { "all": { "call": "todos.item.list:1@default", "with": { "view": "open" }, "export": { "as": "${ $context + { all: . } }" } } },
    ]);
    let id = server.flow(&name, json!({}), steps);
    go(&mut tour, ["flows", "f", &id]);
    edit::add(&mut tour, "/do#1", "", "filter");
    find(&mut tour, "variable list", "items", "$context.all.items");
    find(&mut tour, "filter-field", "title", "title");
    choose(
        &mut tour,
        "filter-operator",
        &language.text("flows.operator.contains"),
    );
    let wanted = format!("{name}: water");
    fill(&mut tour, "filter-value", &wanted);
    saved(&mut tour);
    tour.shot("filter");
    edit::add(&mut tour, "/do#2", "", "loop");
    tour.wait("variable /do/2/forEach/for/in");
    tour.click("variable /do/2/forEach/for/in");
    tour.wait("search");
    tour.shot("lists");
    let kept = named(&tour, "option $context.filter");
    take(&mut tour, kept.trim_start_matches("option "));
    saved(&mut tour);
    tour.shot("loop");
    edit::add(&mut tour, "/do/2/forEach/do#0", "", "todos.item.complete");
    let item = "/do/2/forEach/do/0/itemComplete/with/item";
    find(&mut tour, &format!("variable {item}"), "id", "$item.id");
    saved(&mut tour);
    tour.click("fit");
    tour.shot("inside");
    let (_, revision, definition) = server.definition(&name);
    let checked = server.call(
        "automation.flow.verify",
        json!({ "id": id, "revision": revision }),
    );
    assert_eq!(checked["findings"], json!([]), "{checked} {definition}");

    let run = server.run(&id);
    let ended = server.ended(&run);
    assert_eq!(ended["state"], "done", "{ended}");
    let steps = ended["steps"].as_array().into_iter().flatten();
    let passes = steps.filter(|step| step["name"] == "itemComplete").count();
    assert_eq!(passes, 2, "{ended}");
    go(&mut tour, ["flows", "r", &run]);
    tour.wait("state done");
    tour.click("step filter");
    tour.shot("kept");
    tour.click("step itemComplete");
    tour.shot("passes");
    // The next pass stands under the first.
    while !tour.sees("pass 2") {
        tour.scroll("detail", 150.);
    }
    tour.scroll("detail", 400.);
    tour.shot("second-pass");
    let mut left: Vec<Value> = server.tasks(&name);
    left.retain(|one| one["state"] == "open");
    assert_eq!(left.len(), 1, "{left:?}");
    assert_eq!(left[0]["title"], format!("{name}: read a book"));
    server.remove(&id);
    server.forget_tasks(&name);
}

walks!(lists);
