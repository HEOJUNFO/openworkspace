//! Steps that work on files of Drive: a file that is chosen, and the columns of a table read from the file itself.

use crate::{Server, begin, choose, edit, fill, named, saved, take};
use ows_ui::Language;
use serde_json::json;
use std::time::Duration;

fn files(look: &str, language: Language) {
    let Some(mut tour) = begin("flows-files", look, language) else {
        return;
    };
    let server = Server::new();
    let name = edit::make(&mut tour, "files");
    let book = server.call(
        "office.document.create",
        json!({ "kind": "sheet", "name": format!("{name} book"), "rows": [["Name", "Sum", "Paid"], ["Ada", 12, true]] }),
    );
    let book = book["id"].as_str().expect("an id").to_owned();
    let range = server.call(
        "office.range.name",
        json!({ "id": book, "range": "A1:C2", "name": "Payments" }),
    );
    let sheet = range["sheet"]["name"].as_str().expect("a sheet").to_owned();
    edit::add(&mut tour, "/do#0", "", "office.range.append");
    tour.pass(Duration::from_millis(900));
    let from = "choose /do/0/rangeAppend/with/id";
    tour.wait(from);
    tour.click(from);
    tour.wait("search");
    tour.write(&name);
    tour.pass(Duration::from_millis(400));
    tour.shot("choose");
    take(&mut tour, &book);
    choose(&mut tour, "/do/0/rangeAppend/with/sheet", &sheet);
    tour.click("/do/0/rangeAppend/with/table");
    tour.pass(Duration::from_millis(400));
    tour.shot("tables");
    let payments = named(&tour, "choose Payments");
    tour.click(&payments);
    tour.wait_gone(&payments);
    // The record names its fields by the headers of the table.
    tour.click("add /do/0/rangeAppend/with/record");
    tour.pass(Duration::from_millis(400));
    let field = named(&tour, "name /do/0/rangeAppend/with/record/");
    fill(&mut tour, &field, "Name");
    tour.keys("enter");
    fill(&mut tour, "/do/0/rangeAppend/with/record/Name", "Grace");
    saved(&mut tour);
    tour.shot("filled");
    let (id, revision, definition) = server.definition(&name);
    assert_eq!(
        definition["do"][0]["rangeAppend"]["with"]["record"]["Name"],
        "Grace"
    );
    let checked = server.call(
        "automation.flow.verify",
        json!({ "id": id, "revision": revision }),
    );
    assert_eq!(checked["findings"], json!([]), "{checked}");
    server.remove(&id);
    server.call("drive.file.trash", json!({ "id": book }));
}

walks!(files);
