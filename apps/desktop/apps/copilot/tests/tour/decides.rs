//! What waits for the person's word: changes the agent prepared, looked at, put off, turned down, sent back, confirmed
//! and taken back again. Each is checked on the server.

use crate::support::{answers, call, finds, go, stamp, start, tool, until};
use ows_ui::Language;
use serde_json::{Value, json};
use std::time::Duration;

const SOON: Duration = Duration::from_millis(500);

/// The changes on something, as the workspace holds them.
fn change(target: &str) -> Option<Value> {
    let input = json!({ "targetId": target, "statuses": ["pending", "changes_requested", "confirmed", "discarded"] });
    let list = call("copilot.pendingchange.list", input);
    list["items"]
        .as_array()
        .and_then(|items| items.first().cloned())
}
fn status(target: &str) -> String {
    let change = change(target).unwrap_or_default();
    change["status"].as_str().unwrap_or_default().to_owned()
}
fn id(target: &str) -> String {
    until("the change waits", || change(target).is_some());
    change(target).unwrap()["id"].as_str().unwrap().to_owned()
}

fn decides(look: &str, language: Language) {
    let Some(mut tour) = start("copilot-decides", look, language) else {
        return;
    };
    let mark = stamp();
    let list = |name: &str| {
        let made = call(
            "todos.list.create",
            json!({ "title": format!("{name} {mark}") }),
        );
        made["id"].as_str().unwrap().to_owned()
    };
    let there = |id: &str| call("todos.list.list", json!({})).to_string().contains(id);
    let (old, older) = (list("Old errands"), list("Older errands"));
    let delete = |id: &str| tool("todos_list_delete", json!({ "list": id }));
    let done = json!({ "text": "Both lists wait for your word." });
    answers(
        &mark,
        [
            finds("delete a to-do list"),
            delete(&old),
            delete(&older),
            done,
        ],
    );
    let task = format!("Clear away the old errands {mark}.");
    call("copilot.agent.wake", json!({ "task": task }));
    let (first, second) = (id(&old), id(&older));

    go(&mut tour, "copilot/approvals");
    let look = format!("look {first}");
    tour.bring(&look);
    tour.pass(SOON);
    tour.shot("changes");
    tour.click(&look);
    tour.wait("discard-looked");
    tour.pass(SOON);
    tour.shot("details");
    tour.keys("escape");
    tour.wait_gone("discard-looked");
    let away = format!("discard {first}");
    tour.bring(&away);
    tour.click(&away);
    until("the change is turned down", || status(&old) != "pending");
    assert!(there(&old), "what is turned down does nothing");
    tour.wait_gone(&away);
    tour.pass(SOON);

    // Put off, shown again, looked at and confirmed.
    let later = format!("later {second}");
    tour.bring(&later);
    tour.click(&later);
    tour.wait_gone(&later);
    tour.pass(SOON);
    tour.shot("put-off");
    tour.bring("put-off");
    tour.click("put-off");
    let look = format!("look {second}");
    tour.bring(&look);
    tour.click(&look);
    tour.wait("confirm-looked");
    tour.pass(SOON);
    tour.click("confirm-looked");
    until("what is confirmed is done", || !there(&older));
    tour.pass(SOON);
    tour.shot("confirmed");
    call("todos.list.delete", json!({ "list": old }));
}

/// Edits of a file: one made at once and taken back, one that waits in a draft and is sent back.
fn edits(look: &str, language: Language) {
    let Some(mut tour) = start("copilot-edits", look, language) else {
        return;
    };
    let mark = stamp();
    let sheet = json!({ "kind": "sheet", "name": format!("Quote {mark}"), "rows": [["Item", "Price"], ["Desk", 100]] });
    let sheet = call("office.document.create", sheet)["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let values = || call("office.sheet.read", json!({ "id": sheet }))["values"].to_string();
    let run = |prompt: &str, steps: Vec<Value>| {
        answers(&mark, steps);
        let now = jiff::Timestamp::now().as_millisecond();
        let context = json!({
            "schemaVersion": 1, "contextId": format!("quote-{now}"), "workspaceId": "default",
            "moduleId": "office", "surfaceId": format!("sheet:{sheet}"), "capturedAt": now,
            "providerId": "office.sheet",
            "resources": [{ "workspace": "default", "type": "drive.file", "id": sheet }],
        });
        let input = json!({ "prompt": format!("{prompt} {mark}"), "context": context });
        let id = call("copilot.run.start", input)["id"].clone();
        let state = || call("copilot.run.read", json!({ "id": id }))["run"]["state"].clone();
        until("the run ends", || {
            state() != "running" && state() != "queued"
        });
    };
    let write = |cell: &str, rows: Value| {
        tool(
            "office_sheet_write",
            json!({ "id": sheet, "cell": cell, "rows": rows }),
        )
    };
    let said = |text: &str| json!({ "text": text });
    run(
        "Make the desk 125",
        vec![write("B2", json!([[125]])), said("Updated.")],
    );
    assert!(
        values().contains("125"),
        "an edit one asks for is made at once"
    );
    go(&mut tour, "copilot/approvals");
    let edit = || {
        let input = json!({ "includeDirectEdits": true });
        let list = call("copilot.pendingchange.list", input);
        let edits = list["directEdits"].as_array().cloned().unwrap_or_default();
        let mine = edits
            .into_iter()
            .find(|edit| edit["fileId"] == sheet.as_str());
        mine.map(|edit| edit["id"].as_str().unwrap().to_owned())
    };
    until("the edit can be taken back", || edit().is_some());
    let undo = format!("undo {}", edit().unwrap());
    tour.bring(&undo);
    tour.pass(SOON);
    tour.shot("edit");
    tour.click(&undo);
    until("the edit is taken back", || values().contains("100"));
    tour.pass(SOON);

    // The file takes nothing without a review now: the change stands in a draft.
    offer_drafts();
    let review = json!({ "id": sheet, "expectedVersion": 0, "enabled": true });
    call("office.review.update", review);
    run(
        "Add a lamp",
        vec![
            write("A3", json!([["Lamp", 40]])),
            said("Added, for you to look at."),
        ],
    );
    let trees = call("office.worktree.list", json!({ "id": sheet }));
    let tree = json!({ "id": sheet, "worktree": trees[0]["id"] });
    run(
        "Submit it",
        vec![tool("office_worktree_submit", tree), said("Submitted.")],
    );
    let of = id(&sheet);
    let look = format!("look {of}");
    tour.bring(&look);
    tour.click(&look);
    tour.wait("ask-changes");
    tour.pass(SOON);
    tour.shot("draft");
    tour.click("ask-changes");
    tour.wait("note");
    tour.click("note");
    tour.write("Put the lamp above the desk, please.");
    tour.shot("send-back");
    tour.click("confirm");
    until("the draft is sent back", || {
        status(&sheet) == "changes_requested"
    });
    tour.wait_gone("confirm");
    tour.pass(SOON);
    tour.shot("sent-back");
    tour.click("confirm-looked");
    until("the draft is taken in", || values().contains("Lamp"));
    tour.pass(SOON);
    tour.shot("merged");
    call("drive.file.trash", json!({ "id": sheet }));
}

/// The organization lets a file ask for a review of what an agent changes.
fn offer_drafts() {
    let key = "features.worktree.enabled";
    let settings = call("admin.setting.list", json!({ "scope": "organization" }));
    let mut settings = settings.as_array().unwrap().iter();
    let own = settings.find(|one| one["key"] == key).unwrap()["own"].clone();
    if own["value"] != true {
        let version = own["version"].as_i64().unwrap_or(0);
        let change = json!({ "key": key, "value": true, "expectedVersion": version });
        call("admin.setting.change", change);
    }
}

macro_rules! looks {
    ($($name:ident: $tour:ident;)*) => {$(
        mod $name {
            use super::*;
            #[test]
            #[ignore = "needs a workspace, a model stand-in and a screen"]
            fn light_in_chinese() {
                $tour("slack:light", Language::Chinese);
            }
            #[test]
            #[ignore = "needs a workspace, a model stand-in and a screen"]
            fn dark_in_english() {
                $tour("slack.emerald:dark", Language::English);
            }
        }
    )*};
}
looks! {
    decides_changes: decides;
    decides_edits: edits;
}
