//! A longer conversation: what an answer shows, a question changed and asked again, an answer with its sources and the
//! person's word on it, a file the assistant made, and the conversation taken away.

use crate::support::{answers, call, finds, go, stamp, start, tool, until};
use ows_ui::{Language, tour::Tour};
use serde_json::{Value, json};
use std::time::Duration;

const SOON: Duration = Duration::from_millis(500);

fn view(shown: Value) -> String {
    format!("```workspace-view\n{shown}\n```\n\n")
}

/// Everything an answer can show, in two answers.
fn charts() -> String {
    let north = json!([{ "name": "Orders", "values": [12, 7, 9] }]);
    let shares = json!([{ "name": "Share", "values": [50, 30, 20] }]);
    let lines = json!(["Line 4", "Line 5", "Line 6"]);
    let steps = json!([
        { "label": "Review", "text": "8 of 10 are checked", "progress": 80 },
        { "label": "Tooling", "text": "Two moulds are missing", "progress": 40 },
    ]);
    [
        json!({ "kind": "bar", "title": "Orders by line", "labels": lines, "series": north }),
        json!({ "kind": "pie", "title": "Share of the scrap", "labels": lines, "series": shares, "unit": "%" }),
        json!({ "kind": "metrics", "title": "Where we stand", "items": steps }),
    ]
    .map(view)
    .concat()
}
fn choices() -> String {
    let options = json!([
        { "label": "Repair", "text": "Two days, on our own" },
        { "label": "Replace", "text": "A week, by the supplier" },
    ]);
    let plan = json!([
        { "label": "Order the mould", "text": "By Monday" },
        { "label": "Fit it", "text": "On Thursday" },
    ]);
    let asked = json!([
        { "label": "Day", "type": "date" },
        { "label": "Reason", "type": "text" },
    ]);
    [
        json!({ "kind": "columns", "title": "Two ways", "items": options }),
        json!({ "kind": "timeline", "title": "The plan", "items": plan }),
        json!({ "kind": "tabs", "title": "For whom", "items": options }),
        json!({ "kind": "details", "title": "More", "items": plan }),
        json!({ "kind": "form", "title": "The visit", "fields": asked }),
    ]
    .map(view)
    .concat()
}

fn talks(look: &str, language: Language) {
    let Some(mut tour) = start("copilot-talks", look, language) else {
        return;
    };
    let mark = stamp();
    let ask = |tour: &mut Tour, words: &str| {
        tour.click("field");
        tour.write(&format!("{words} {mark}"));
        tour.keys("enter");
        tour.pass(SOON);
    };
    // Another app leads here with the file it shows.
    let notes = format!("Shift notes {mark}");
    let file = json!({ "kind": "doc", "name": notes, "text": "Line 4 leads." });
    let file = call("office.document.create", file)["id"].clone();
    let address = format!("copilot?new=1&file={}", file.as_str().unwrap());
    go(&mut tour, &address);
    tour.wait(&format!("attached {notes}"));
    tour.pass(SOON);
    tour.shot("about-a-file");
    answers(&mark, [finds("orders"), json!({ "text": charts() })]);
    ask(&mut tour, "Show me the lines");
    tour.wait("copy-answer");
    tour.pass(SOON);
    tour.shot("charts");
    answers(&mark, [finds("moulds"), json!({ "text": choices() })]);
    ask(&mut tour, "Which ways are there?");
    tour.bring("insert");
    tour.pass(SOON);
    tour.click("detail Fit it");
    tour.bring("form Day");
    tour.click("form Day");
    tour.write("2027-01-14");
    tour.bring("form Reason");
    tour.click("form Reason");
    tour.write("Look at the mould");
    tour.shot("choices");
    tour.bring("insert");
    tour.click("insert");
    tour.pass(SOON);
    tour.shot("filled");

    // The same question, said otherwise.
    tour.click("field");
    tour.keys("cmd-a");
    tour.keys("backspace");
    answers(&mark, [json!({ "text": "Line 4 leads with 12 orders." })]);
    tour.bring("edit-question");
    tour.click("edit-question");
    tour.keys("end");
    tour.write(" In one sentence, please.");
    tour.shot("edit");
    tour.keys("enter");
    tour.pass(Duration::from_secs(2));
    tour.shot("edited");

    // An answer from the workspace names where it is from, and takes the person's word on it.
    let search = tool("knowledge_search", json!({ "query": "roadmap" }));
    let told = json!({ "text": "The roadmap names the next step [1]." });
    answers(&mark, [finds("search the workspace"), search, told]);
    ask(&mut tour, "What does the roadmap say?");
    tour.pass(Duration::from_secs(2));
    tour.shot("cited");
    if tour.sees("good") {
        tour.click("good");
        tour.pass(SOON);
        tour.shot("good");
    }

    // A file it made stands under the answer.
    let name = format!("Shift report {mark}");
    let make = json!({ "kind": "doc", "name": name, "text": "Line 4 stopped twice." });
    let made = json!({ "text": "Your report is ready." });
    answers(
        &mark,
        [
            finds("create a document"),
            tool("office_document_create", make),
            made,
        ],
    );
    ask(&mut tour, "Write the shift report");
    if tour.sees("allow") {
        tour.click("allow");
    }
    let output = format!("output {name}");
    tour.bring(&output);
    tour.pass(Duration::from_secs(2));
    tour.shot("output");
    let found = call("drive.file.search", json!({ "query": name }));
    for file in found["files"].as_array().unwrap() {
        call("drive.file.trash", json!({ "id": file["id"] }));
    }

    call("drive.file.trash", json!({ "id": file }));

    // And the whole conversation goes.
    let title = format!("Show me the lines {mark}");
    let list = || call("copilot.session.list", json!({})).to_string();
    assert!(list().contains(&title));
    tour.hover(&format!("session {title}"));
    tour.click(&format!("remove {title}"));
    tour.wait("confirm");
    tour.shot("remove");
    tour.click("confirm");
    until("the conversation is gone", || !list().contains(&title));
    tour.wait_gone(&format!("session {title}"));
}

#[test]
#[ignore = "needs a workspace, a model stand-in and a screen"]
fn talks_light_in_chinese() {
    talks("slack:light", Language::Chinese);
}
#[test]
#[ignore = "needs a workspace, a model stand-in and a screen"]
fn talks_dark_in_english() {
    talks("slack.emerald:dark", Language::English);
}
