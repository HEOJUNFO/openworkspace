//! The parts beside the conversations: what the agent does on its own, what waits for the person, what is planned, and
//! the search.

use crate::support::{answers, call, finds, script, stamp, start, tool, until};
use ows_ui::Language;
use serde_json::{Value, json};
use std::time::Duration;

fn agent() -> Value {
    call("copilot.agent.status", json!({}))
}

fn works(look: &str, language: Language) {
    let Some(mut tour) = start("copilot-parts", look, language) else {
        return;
    };
    let mark = stamp();
    if agent()["state"] == "stopped" {
        call("copilot.agent.resume", json!({}));
    }
    // The agent at work, seen above the conversations and on its own page, where it is stopped and let go on.
    let slow = json!({ "text": "Slowly, part by part.", "delayMs": 1500 });
    answers(&mark, [finds("brief"), slow]);
    let brief = format!("Prepare the Acme brief {mark}.");
    call("copilot.agent.wake", json!({ "task": brief }));
    tour.wait("work-summary");
    tour.shot("summary");
    tour.click("work-summary");
    tour.wait("stop-work");
    tour.shot("working");
    tour.click("stop-work");
    tour.wait("standing stopped");
    assert_eq!(agent()["state"], "stopped");
    tour.shot("stopped");
    // A notice may lie over the button for a moment.
    while tour.sees("resume-work") {
        tour.click("resume-work");
        tour.pass(Duration::from_millis(900));
    }
    assert_ne!(agent()["state"], "stopped");
    // What it wants to do waits: nothing happens before the person says so.
    let meeting = format!("Acme sync {mark}");
    let time = json!({ "kind": "zoned", "start": "2027-06-01T15:00", "end": "2027-06-01T15:30", "timeZone": "UTC" });
    let folder = format!("Acme notes {mark}");
    let steps = [
        finds("create a folder and a calendar event"),
        tool("drive_folder_create", json!({ "name": folder })),
        tool(
            "calendar_event_create",
            json!({ "title": meeting, "time": time }),
        ),
        json!({ "text": "I made a folder and proposed the sync." }),
    ];
    answers(&mark, steps);
    let task = format!("Get the Acme work started {mark}.");
    call("copilot.agent.wake", json!({ "task": task }));
    until("the agent asks", || agent()["waiting"].as_i64() > Some(0));
    tour.click("part approvals");
    let proposal = format!("proposal {meeting}");
    tour.wait(&proposal);
    tour.click("why");
    tour.shot("approvals");
    let requests = || {
        call(
            "workspace.request.list",
            json!({ "role": "decider", "states": ["waiting"] }),
        )
    };
    let asked = || requests().to_string().contains(&meeting);
    assert!(asked(), "the meeting waits");
    let waiting = requests();
    let mut waiting = waiting.as_array().unwrap().iter();
    let ours = waiting.find(|one| one.to_string().contains(&meeting));
    let approve = format!("approve {}", ours.unwrap()["id"].as_str().unwrap());
    tour.bring(&approve);
    tour.click(&approve);
    until("the request is decided", || !asked());
    tour.wait_gone(&proposal);
    tour.pass(Duration::from_millis(500));
    tour.shot("approved");
    tour.click("part tasks");
    tour.wait("open 0");
    tour.shot("outputs");
}

fn planned(look: &str, language: Language) {
    let Some(mut tour) = start("copilot-planned", look, language) else {
        return;
    };
    let mark = stamp();
    let name = format!("Morning look {mark}");
    let actions = || call("copilot.schedule.list", json!({}))["actions"].clone();
    let mine = || {
        let actions = actions();
        let mut actions = actions.as_array().into_iter().flatten();
        actions.find(|action| action["name"] == name).cloned()
    };
    tour.click("part scheduled");
    tour.wait("new-schedule");
    tour.shot("empty");
    tour.click("new-schedule");
    tour.wait("name");
    tour.click("name");
    tour.write(&name);
    tour.click("prompt");
    tour.write("Tell me what is due today.");
    tour.click("preview");
    tour.pass(Duration::from_millis(700));
    tour.shot("form");
    tour.click("confirm");
    tour.wait(&format!("schedule {name}"));
    tour.wait_gone("confirm");
    tour.shot("one");
    let made = mine().expect("the action is there");
    assert_eq!(made["enabled"], true);
    assert_eq!(made["cron"], "0 9 * * 1-5");
    tour.click(&format!("toggle {name}"));
    until("it is paused", || mine().unwrap()["enabled"] == false);
    tour.pass(Duration::from_millis(400));
    tour.shot("paused");
    tour.click(&format!("toggle {name}"));
    until("it goes on", || mine().unwrap()["enabled"] == true);
    tour.pass(Duration::from_millis(400));
    tour.click(&format!("delete {name}"));
    tour.wait("confirm");
    tour.shot("delete");
    tour.click("confirm");
    until("it is gone", || mine().is_none());
    // The brief before a meeting.
    let prepares = || call("copilot.meetingprep.settings", json!({}))["enabled"] == true;
    let before = prepares();
    tour.wait_gone("confirm");
    tour.click("prepare");
    until("the setting is kept", || prepares() != before);
    tour.pass(Duration::from_millis(400));
    tour.shot("meetings");
    tour.click("prepare");
    until("the setting is back", || prepares() == before);
    tour.pass(Duration::from_millis(400));
    // The daily report: filled in, said whole, and sent only then.
    let rule = || call("copilot.dailyreport.get", json!({}))["rule"].clone();
    if !rule().is_null() {
        tour.click("stop-report");
        until("no report is set", || rule().is_null());
        tour.pass(Duration::from_millis(400));
    }
    tour.click("set-report");
    tour.wait("to");
    tour.click("to");
    tour.write("Grace");
    tour.pass(Duration::from_millis(900));
    tour.shot("report-who");
    tour.keys("enter");
    tour.pass(Duration::from_millis(200));
    tour.click("through");
    tour.pass(Duration::from_millis(300));
    tour.shot("report");
}

fn finds_things(look: &str, language: Language) {
    let Some(mut tour) = start("copilot-search", look, language) else {
        return;
    };
    tour.click("part search");
    tour.wait("search-words");
    tour.shot("empty");
    tour.click("search-words");
    tour.write("line");
    tour.wait("ask-found");
    tour.shot("found");
    let said = json!({ "found": true, "answer": "Line B waits for an inspection.", "used": [1] });
    script(json!([{ "text": said.to_string() }]));
    tour.click("ask-found");
    tour.wait("found-answer");
    tour.shot("answer");
    tour.click("date");
    tour.pass(Duration::from_millis(300));
    tour.shot("dates");
    tour.keys("escape");
    tour.click("search-words");
    tour.write("zzqqxx");
    tour.pass(Duration::from_millis(1200));
    tour.shot("nothing");
}

#[test]
#[ignore = "needs a workspace that runs"]
fn parts_light_in_chinese() {
    works("slack:light", Language::Chinese);
}
#[test]
#[ignore = "needs a workspace that runs"]
fn parts_dark_in_english() {
    works("slack.emerald:dark", Language::English);
}
#[test]
#[ignore = "needs a workspace that runs"]
fn planned_light_in_chinese() {
    planned("slack:light", Language::Chinese);
}
#[test]
#[ignore = "needs a workspace that runs"]
fn planned_dark_in_english() {
    planned("slack.emerald:dark", Language::English);
}
#[test]
#[ignore = "needs a workspace that runs"]
fn search_light_in_chinese() {
    finds_things("slack:light", Language::Chinese);
}
#[test]
#[ignore = "needs a workspace that runs"]
fn search_dark_in_english() {
    finds_things("slack.emerald:dark", Language::English);
}
