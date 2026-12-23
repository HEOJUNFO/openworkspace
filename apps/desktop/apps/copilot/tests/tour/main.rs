//! The assistant, walked through as a person: `OWS_TOUR=… OWS_TOUR_COOKIE=… OWS_TOUR_MODEL=… cargo test -p ows-copilot
//! --test tour -- --ignored`.

mod decides;
mod own;
mod parts;
mod seen;
mod support;
mod talks;
mod tools;

use ows_ui::Language;
use ows_ui::tour::Tour;
use serde_json::json;
use support::{answers, call, finds, stamp, start, tool};

const ANSWER: &str = "## Line 4\n\nThree things stand out:\n\n1. **Scrap** went down to `2.1%`.\n2. The [roadmap](#/file/sample-roadmap) names the next step.\n3. Two orders wait.\n\n| Order | Due |\n| --- | --- |\n| 1042 | Monday |\n| 1043 | Friday |\n\n```rust\nfn main() {\n    println!(\"hello\");\n}\n```\n\nThat is all for today.";

const VIEWS: &str = "Here is what they hold.\n\n```workspace-view\n{\"kind\":\"line\",\"title\":\"Scrap by week\",\"labels\":[\"W1\",\"W2\",\"W3\",\"W4\"],\"series\":[{\"name\":\"Line 4\",\"values\":[3.1,2.8,2.4,2.1]},{\"name\":\"Line 5\",\"values\":[2.2,2.3,2.6,2.5]}],\"unit\":\"%\"}\n```\n\n```workspace-draft\nTo the shift leads\n\nLine 4 stopped twice on Monday.\n```\n\n```workspace-choices\nSend it\nMake it shorter\n```\n";

fn asks(look: &str, language: Language) {
    let Some(mut tour) = start("copilot", look, language) else {
        return;
    };
    let mark = stamp();
    tour.wait("new");
    tour.click("new");
    tour.wait("welcome");
    tour.shot("welcome");
    let question = format!("How is line 4 doing {mark}?");
    let told = json!({ "text": ANSWER, "delayMs": 90 });
    answers(&mark, [finds("orders of line 4"), told]);
    tour.click("field");
    tour.write(&question);
    tour.shot("asking");
    tour.keys("enter");
    tour.wait("stop");
    tour.pass(std::time::Duration::from_millis(900));
    tour.shot("streaming");
    tour.wait("copy-answer");
    tour.wait(&format!("session {question}"));
    tour.shot("answered");
}

#[test]
#[ignore = "needs a workspace that runs"]
fn asks_light_in_chinese() {
    asks("slack:light", Language::Chinese);
}

#[test]
#[ignore = "needs a workspace that runs"]
fn asks_dark_in_english() {
    asks("slack.emerald:dark", Language::English);
}

/// What the assistant does on the way to its answer: the calls it makes, what it asks to be allowed, and what the
/// person says meanwhile.
fn works(look: &str, language: Language) {
    let Some(mut tour) = start("copilot-works", look, language) else {
        return;
    };
    let mark = stamp();
    let list = |title: &str| {
        let made = call(
            "todos.list.create",
            json!({ "title": format!("{title} {mark}") }),
        );
        made["id"].as_str().expect("a list has an id").to_owned()
    };
    let there = |id: &str| call("todos.list.list", json!({})).to_string().contains(id);
    let (first, second) = (list("Old errands"), list("Older errands"));
    let delete = |id: &str, text: &str| {
        let done = json!({ "text": text });
        [
            finds("delete a to-do list"),
            tool("todos_list_delete", json!({ "list": id })),
            done,
        ]
    };
    let ask = |tour: &mut Tour, words: &str| {
        tour.click("field");
        tour.write(&format!("{words} {mark}"));
        tour.keys("enter");
    };
    tour.wait("new");
    tour.click("new");
    tour.wait("welcome");
    // It asks before it deletes. A no is a no.
    answers(&mark, delete(&first, "I left the list as it is."));
    ask(&mut tour, "Delete my old errands");
    tour.wait("ask");
    tour.shot("ask");
    tour.click("deny");
    tour.wait("copy-answer");
    assert!(there(&first), "a declined call does nothing");
    tour.click("step todos.list.delete");
    tour.shot("denied");
    // A yes does it.
    tour.click("new");
    tour.wait("welcome");
    answers(&mark, delete(&first, "The list is gone."));
    ask(&mut tour, "Delete them after all");
    tour.wait("allow");
    tour.click("allow");
    tour.wait("copy-answer");
    assert!(!there(&first), "an allowed call is made");
    tour.shot("allowed");
    // Something else first: what the person says goes to the run, and the call is not made.
    tour.click("new");
    tour.wait("welcome");
    answers(
        &mark,
        delete(&second, "Then I keep the list and tell you its name."),
    );
    ask(&mut tour, "Delete the older errands");
    tour.wait("change");
    tour.click("change");
    tour.write("Only tell me its name");
    tour.shot("change");
    tour.keys("enter");
    tour.wait("copy-answer");
    assert!(there(&second), "a changed call is not made");
    tour.shot("changed");
    call("todos.list.delete", json!({ "list": second }));
    // Stopping, and asking the same again.
    tour.click("new");
    tour.wait("welcome");
    let long = "A long answer that is stopped before it ends. ".repeat(20);
    // What was looked up in the workspace is told word by word.
    answers(
        &mark,
        [finds("to-dos"), json!({ "text": long, "delayMs": 150 })],
    );
    ask(&mut tour, "Tell me everything about my to-dos");
    tour.wait("stop");
    tour.pass(std::time::Duration::from_millis(900));
    tour.shot("writing");
    tour.click("stop");
    tour.wait("run-stopped");
    tour.shot("stopped");
    answers(&mark, [json!({ "text": "Shorter this time." })]);
    tour.click("ask-again");
    tour.wait("copy-answer");
    tour.shot("again");
    // A model that fails says so.
    answers(&mark, [json!({ "status": 400 })]);
    ask(&mut tour, "Fail");
    tour.wait("run-failed");
    tour.shot("failed");
}

#[test]
#[ignore = "needs a workspace that runs"]
fn works_light_in_chinese() {
    works("slack:light", Language::Chinese);
}

#[test]
#[ignore = "needs a workspace that runs"]
fn works_dark_in_english() {
    works("slack.emerald:dark", Language::English);
}

/// What a question goes with: files, skills and sources; and what an answer holds beside words.
fn shows(look: &str, language: Language) {
    let Some(mut tour) = start("copilot-shows", look, language) else {
        return;
    };
    let mark = stamp();
    let ask = |tour: &mut Tour, words: &str| {
        tour.write(&format!("{words} {mark}"));
        tour.keys("enter");
    };
    tour.wait("new");
    tour.click("new");
    tour.wait("welcome");
    let folder = std::env::temp_dir().join("ows-copilot-tour");
    std::fs::create_dir_all(&folder).unwrap();
    let notes = folder.join("Shift notes.txt");
    std::fs::write(&notes, "Line 4 stopped twice on Monday.").unwrap();
    // A file of this computer, dropped onto the field, and one of Drive.
    tour.drop_files(vec![notes], "composer", |_| {});
    tour.wait("attached Shift notes.txt");
    tour.click("add");
    tour.wait("add-drive");
    tour.shot("add");
    tour.click("add-drive");
    tour.click("find-file");
    tour.write("Lot 412 containment · Decision");
    tour.wait_gone("file Shift notes.txt");
    tour.click("file Lot 412 containment · Decision");
    tour.shot("drive");
    tour.click("confirm");
    tour.wait("attached Lot 412 containment · Decision");
    tour.wait_gone("confirm");
    // A skill, by its name.
    tour.write("@8D");
    tour.wait("offer 8D Quality Incident Report");
    tour.shot("mention");
    tour.keys("enter");
    answers(&mark, [finds("read a file"), json!({ "text": VIEWS })]);
    ask(&mut tour, "What do they say?");
    tour.wait("copy-answer");
    tour.shot("views");
    tour.click("reply Send it");
    tour.shot("reply");
    // An answer from one source alone.
    tour.click("new");
    tour.wait("welcome");
    let (typed, name) = match language {
        Language::English => ("@Dri", "Drive files"),
        Language::Chinese => (
            "@\u{4e91}",
            "\u{4e91}\u{7aef}\u{786c}\u{76d8}\u{6587}\u{4ef6}",
        ),
    };
    tour.write(typed);
    tour.click(&format!("offer {name}"));
    tour.wait(&format!("source {name}"));
    let search = tool("knowledge_search", json!({ "query": "roadmap" }));
    answers(
        &mark,
        [search, json!({ "text": "The roadmap says so [1]." })],
    );
    ask(&mut tour, "Which file is about the roadmap?");
    tour.wait("ask-again");
    tour.shot("source");
    // The next question is limited to nothing again.
    assert!(!tour.sees(&format!("source {name}")));
    tour.click("bad");
    tour.wait("reason inaccurate");
    tour.click("reason inaccurate");
    tour.shot("rating");
    tour.click("rate");
    tour.wait_gone("rate");
}

#[test]
#[ignore = "needs a workspace that runs"]
fn shows_light_in_chinese() {
    shows("slack:light", Language::Chinese);
}

#[test]
#[ignore = "needs a workspace that runs"]
fn shows_dark_in_english() {
    shows("slack.emerald:dark", Language::English);
}
