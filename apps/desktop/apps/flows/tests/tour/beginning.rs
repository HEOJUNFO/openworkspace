//! Beginning a flow: the templates, a document that is imported, and what others shared.

use crate::{Server, begin, fill, go, own_name, saved};
use ows_ui::Language;
use serde_json::json;
use std::time::Duration;

fn templates(look: &str, language: Language) {
    let Some(mut tour) = begin("flows-templates", look, language) else {
        return;
    };
    let server = Server::new();
    tour.wait("search-templates");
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
    let _ = server;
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

walks!(templates, import);
