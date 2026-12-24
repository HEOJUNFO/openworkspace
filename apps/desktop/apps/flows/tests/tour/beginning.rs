//! Beginning a flow: the templates, a document that is imported, and what others shared.

use crate::{Server, begin, fill, go, own_name, saved, still};
use ows_ui::Language;
use serde_json::json;
use std::time::Duration;

fn templates(look: &str, language: Language) {
    let Some(mut tour) = begin("flows-templates", look, language) else {
        return;
    };
    tour.wait("use-featured");
    tour.click("search-templates");
    tour.write(if language == Language::Chinese {
        "议程"
    } else {
        "agenda"
    });
    tour.pass(Duration::from_millis(900));
    tour.shot("found");
    tour.scroll("search-templates", 500.);
    tour.wait("steps meeting-preparation");
    tour.click("steps meeting-preparation");
    tour.pass(Duration::from_millis(400));
    tour.shot("steps");
    tour.scroll("steps meeting-preparation", 200.);
    tour.wait("use meeting-preparation");
    tour.click("use meeting-preparation");
    tour.wait("flow-name");
    saved(&mut tour);
    tour.shot("taken");
    tour.click("fit");
    tour.pass(Duration::from_millis(400));
    tour.shot("whole");
    tour.click("more");
    tour.wait("trash");
    tour.click("trash");
    tour.wait("place mine");
}

fn import(look: &str, language: Language) {
    let Some(mut tour) = begin("flows-import", look, language) else {
        return;
    };
    let server = Server::new();
    let name = own_name("import");
    let kept = server.flow(
        &name,
        json!({}),
        json!([{ "makeTask": { "call": "todos.item.create:1@default", "with": { "title": "Water the plants" } } }]),
    );
    let document = server.call(
        "automation.flow.export",
        json!({ "id": kept, "format": "yaml" }),
    );
    let file = std::env::temp_dir().join(format!("{name}.yaml"));
    std::fs::write(&file, document["content"].as_str().expect("a document")).unwrap();
    tour.wait("import");
    tour.click("import");
    tour.wait("import-file");
    tour.pass(Duration::from_millis(400));
    tour.answer([file.clone()]);
    tour.click("import-file");
    tour.pass(Duration::from_millis(600));
    let copy = format!("{name} again");
    fill(&mut tour, "import-name", &copy);
    tour.shot("asks");
    tour.click("confirm");
    tour.wait("step makeTask");
    saved(&mut tour);
    tour.shot("imported");
    let (id, _, definition) = server.definition(&copy);
    assert_eq!(
        definition["do"],
        server.definition(&name).2["do"],
        "the steps are the same"
    );
    server.remove(&id);
    server.remove(&kept);
    let _ = std::fs::remove_file(&file);
    go(&mut tour, ["flows", "mine"]);
    tour.pass(Duration::from_millis(600));
    tour.shot("mine");
}

/// The review that is suggested to whoever has something overdue, and the approvals the approval center makes.
fn suggested(look: &str, language: Language) {
    let Some(mut tour) = begin("flows-suggested", look, language) else {
        return;
    };
    let server = Server::new();
    let late = own_name("overdue");
    server.call(
        "todos.item.create",
        json!({ "title": late, "due": "2026-01-05" }),
    );
    // What a person has to do is learned a moment after it is written.
    let is_suggested = |answer: &serde_json::Value| {
        let templates = answer["templates"].as_array().into_iter().flatten();
        templates
            .into_iter()
            .any(|one| one["id"] == "business-review")
    };
    server.until("automation.template.list", &json!({}), is_suggested);
    go(&mut tour, ["flows", "mine"]);
    tour.wait("search-flows");
    go(&mut tour, ["flows"]);
    tour.wait("use-featured");
    tour.shot("for-you");
    tour.click("next");
    tour.shot("next");
    tour.click("previous");
    tour.click("use-featured");
    tour.wait("step review");
    let name = own_name("review");
    fill(&mut tour, "flow-name", &name);
    tour.keys("enter");
    saved(&mut tour);
    tour.shot("made");
    let (id, revision, definition) = server.definition(&name);
    assert_eq!(definition["schedule"]["cron"], "0 9 * * 1");
    assert_eq!(
        definition["do"][0]["review"]["call"],
        "knowledge.graph.context:1@default"
    );
    let checked = server.call(
        "automation.flow.verify",
        json!({ "id": id, "revision": revision }),
    );
    assert_eq!(checked["findings"], json!([]), "{checked}");
    server.remove(&id);
    server.forget_tasks(&late);

    go(&mut tour, ["flows"]);
    still(&mut tour, "topic approvals");
    tour.click("topic approvals");
    tour.wait("clear-filters");
    tour.pass(Duration::from_millis(300));
    tour.scroll("topic approvals", 700.);
    tour.wait("approval simple-leave");
    tour.shot("approvals");
    tour.opened();
    tour.click("approval simple-leave");
    // Without the app of the approvals beside it, the browser opens the place.
    let address = tour.opened().pop().expect("the approval center opens");
    assert!(
        address.ends_with("#/approvals/templates?starter=simple-leave"),
        "{address}"
    );
    go(&mut tour, ["flows"]);
    tour.wait("use-featured");
    fill(
        &mut tour,
        "search-templates",
        &language.text("flows.templates.approvals"),
    );
    tour.scroll("search-templates", 450.);
    tour.wait("approval simple-memo");
    tour.shot("approvals-found");
    tour.click("clear-filters");
    tour.wait_gone("clear-filters");
    tour.wait("topic mail");
}

walks!(templates, import, suggested);
