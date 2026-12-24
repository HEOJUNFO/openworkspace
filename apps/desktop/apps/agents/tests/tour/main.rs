//! The pages about who acts for the person, used as a person does, against a workspace that runs. Without one in the
//! environment every tour is passed over. `Tour` in `ows-ui` says how to run them and where the pictures go.

mod support;

use ows_ui::Language;
use serde_json::json;
use std::time::Duration;
use support::{App, call, go, stamp, start};

/// Both looks and both languages, once each.
macro_rules! both {
    ($name:ident) => {
        mod $name {
            use super::*;
            #[test]
            #[ignore = "needs a workspace that runs"]
            fn light_in_chinese() {
                super::$name("slack:light", Language::Chinese);
            }
            #[test]
            #[ignore = "needs a workspace that runs"]
            fn dark_in_english() {
                super::$name("slack.emerald:dark", Language::English);
            }
        }
    };
}
both!(permissions);
both!(looks_after);
both!(connects);
both!(learns);

const SOON: Duration = Duration::from_millis(500);

fn until(what: &str, done: impl Fn() -> bool) {
    for _ in 0..60 {
        if done() {
            return;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    panic!("{what}");
}

/// An app one connected: what it may do and what it did, undone, narrowed, taken back and disconnected.
fn permissions(look: &str, language: Language) {
    let Some(mut tour) = start("agents", look, language) else {
        return;
    };
    let mark = stamp();
    let (name, folder) = (format!("Helper {mark}"), format!("Quotes {mark}"));
    let app = App::connected(&name);
    assert!(app.makes(&folder), "the app makes a folder");
    let agents = || call("identity.agent.list", json!({}))["agents"].clone();
    let items = || {
        let agents = agents();
        let one = agents.as_array().unwrap().iter();
        let one = one.clone().find(|agent| agent["name"] == name.as_str());
        one.map_or(json!([]), |agent| agent["items"].clone())
    };
    let given = |act: &str| {
        let items = items();
        let mut all = items.as_array().unwrap().iter();
        let one = all.find(|item| item["acts"][0] == act);
        one.expect("a permission")["id"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    let (making, looking) = (given("create"), given("reach"));

    go(&mut tour, "agents");
    let agent = format!("agent {name}");
    tour.wait(&agent);
    tour.shot("access");
    tour.bring(&agent);
    tour.shot("app");

    // Narrowed: it asks before each use from now on.
    let narrow = format!("narrow {looking}");
    tour.bring(&narrow);
    tour.click(&narrow);
    tour.wait("confirm");
    tour.click("ask");
    tour.shot("narrow");
    tour.click("confirm");
    tour.wait_gone("confirm");
    until("the permission is narrower", || {
        let items = items();
        let mut all = items.as_array().unwrap().iter();
        all.any(|item| item["confirm"] == true)
    });
    tour.pass(SOON);

    // What it did, with its steps, and undone.
    let activity = format!("activity {name}");
    tour.bring(&activity);
    tour.click(&activity);
    let ours = |name: &String| name.starts_with("task ") && name.contains(&folder);
    let task = (0..30).find_map(|_| {
        tour.pass(SOON);
        tour.names().into_iter().find(ours)
    });
    let task = task.expect("what the app did");
    tour.shot("activity");
    tour.click(&task);
    tour.wait("undo");
    tour.shot("task");
    tour.click("undo");
    tour.wait_gone("undo");
    tour.pass(SOON);
    tour.shot("undone");
    until("the folder is in the trash", || {
        let files = call("drive.file.search", json!({ "query": folder }));
        files["files"].as_array().is_none_or(Vec::is_empty)
    });

    // Taken back, after which the app may not, and then disconnected.
    go(&mut tour, "agents");
    let take = format!("take back {making}");
    tour.bring(&take);
    tour.click(&take);
    tour.wait_gone(&take);
    assert!(!app.makes(&folder), "the permission was taken back");
    let disconnect = format!("disconnect {name}");
    tour.bring(&disconnect);
    tour.click(&disconnect);
    tour.wait("confirm");
    tour.shot("disconnect");
    tour.click("confirm");
    tour.wait_gone(&agent);
    tour.pass(SOON);

    // One's own agent pauses and goes on.
    let own = |state: &str| {
        let agents = agents();
        let mut all = agents.as_array().unwrap().iter();
        all.any(|agent| agent["kind"] == "inside" && agent["state"] == state)
    };
    tour.bring("pause");
    tour.click("pause");
    tour.wait("confirm");
    tour.shot("pause");
    tour.click("confirm");
    until("the agent is paused", || own("paused"));
    tour.wait_gone("confirm");
    tour.pass(SOON);
    tour.shot("paused");
    tour.click("pause");
    until("the agent goes on", || own("active"));
}

/// An agent of the organization one looks after.
fn looks_after(look: &str, language: Language) {
    let Some(mut tour) = start("agents-shared", look, language) else {
        return;
    };
    let name = format!("Front desk {}", stamp());
    let one = || {
        let all = call("identity.sharedagent.list", json!({}));
        let all = all["accounts"].as_array().unwrap().clone();
        let one = all.into_iter().find(|one| one["name"] == name.as_str());
        one.unwrap_or_default()
    };
    go(&mut tour, "agents/shared");
    tour.click("new-shared");
    tour.wait("confirm");
    tour.click("responsible");
    tour.write("Ada");
    tour.click("found Ada Lovelace");
    tour.click("name");
    tour.write(&name);
    tour.click("purpose");
    tour.write("Answers what visitors ask at the front desk");
    tour.shot("new");
    tour.click("confirm");
    tour.wait("turn-shared");
    tour.pass(SOON);
    tour.shot("one");

    let face = one()["agentProfile"]["face"].clone();
    tour.click("edit-shared");
    tour.wait("confirm");
    tour.shot("edit");
    tour.click("face");
    tour.shot("another-face");
    tour.click("confirm");
    tour.wait_gone("confirm");
    until("another face", || one()["agentProfile"]["face"] != face);
    tour.pass(SOON);

    tour.click("add-maintainer");
    tour.wait("confirm");
    tour.click("who");
    tour.write("Grace");
    tour.click("found Grace Hopper");
    tour.click("confirm");
    tour.wait("remove Grace Hopper");
    tour.pass(SOON);
    tour.shot("people");
    tour.click("remove Grace Hopper");
    tour.wait("confirm");
    tour.shot("remove");
    tour.click("confirm");
    tour.wait_gone("remove Grace Hopper");
    tour.pass(SOON);

    tour.click("shared-activity");
    tour.pass(SOON);
    tour.shot("activity");
    go(&mut tour, "agents/shared");
    let row = format!("shared {name}");
    tour.bring(&row);
    tour.click(&row);
    tour.click("turn-shared");
    tour.wait("confirm");
    tour.shot("disable");
    tour.click("confirm");
    until("it is off", || one()["state"] == "disabled");
    tour.pass(SOON);
    tour.shot("list");
}

/// The address and the lines an assistant or a terminal needs.
fn connects(look: &str, language: Language) {
    let Some(mut tour) = start("connect", look, language) else {
        return;
    };
    go(&mut tour, "connect");
    tour.wait("mcp");
    tour.shot("core");
    tour.click("tools");
    tour.pass(SOON);
    tour.shot("choose");
    tour.keys("down");
    tour.keys("down");
    tour.keys("enter");
    tour.pass(SOON);
    tour.shot("all");
    tour.bring("program");
    tour.shot("program");
    tour.click("access");
    tour.wait("part access");
}

/// What of one's work was used for learning. The organization learns while the tour runs.
fn learns(look: &str, language: Language) {
    let Some(mut tour) = start("my-learning", look, language) else {
        return;
    };
    let suite = |enabled: bool| {
        let input = json!({ "suiteId": "ai.operations", "enabled": enabled });
        call("admin.featureSuites.set", input);
    };
    suite(false);
    go(&mut tour, "my-learning");
    tour.bring("hide-badges");
    tour.shot("off");
    tour.click("hide-badges");
    tour.pass(SOON);
    tour.click("hide-badges");
    tour.pass(SOON);
    suite(true);
    // It is read again when the person turns a choice, and now has what the organization learns.
    tour.click("hide-badges");
    tour.wait("leave-structure");
    tour.bring("hide-badges");
    tour.click("hide-badges");
    tour.pass(SOON);
    tour.bring("leave-structure");
    tour.shot("page");
    let out = || call("models.learning.mine", json!({}))["optOut"]["structureOptOut"] == true;
    let before = out();
    tour.click("leave-structure");
    until("the choice", || out() != before);
    tour.pass(SOON);
    tour.click("leave-structure");
    until("the choice back", || out() == before);
    tour.pass(SOON);
    tour.bring("scan");
    tour.click("scan");
    tour.pass(SOON);
    tour.bring("erase");
    tour.click("erase");
    tour.wait("confirm");
    tour.shot("erase");
    tour.keys("escape");
    tour.wait_gone("confirm");
    tour.bring("ask-feedback");
    tour.pass(SOON);
    tour.shot("feedback");
    suite(false);
}
