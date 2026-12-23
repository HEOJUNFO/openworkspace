//! Every way a flow is timed, read back as the server keeps it, and what an agent watches before it starts one.

use crate::{Server, begin, choose, edit, fill, saved, take};
use ows_ui::{Language, tour::Tour};
use serde_json::{Value, json};
use std::time::Duration;

fn begin_with(tour: &mut Tour, kind: &str, language: Language) {
    choose(tour, "starter-kind", &language.text(kind));
}

fn timing(look: &str, language: Language) {
    let Some(mut tour) = begin("flows-timing", look, language) else {
        return;
    };
    let server = Server::new();
    let name = edit::make(&mut tour, "timing");
    edit::add(&mut tour, "/do#0", "", "todos.item.create");
    fill(&mut tour, "/do/0/itemCreate/with/title", "Look at the week");
    tour.click("step starter");
    begin_with(&mut tour, "flows.starter.schedule", language);
    let repeat = |tour: &mut Tour, how: &str| {
        let label = language.text(&format!("flows.schedule.mode.{how}"));
        choose(tour, "repeat", &label);
    };
    let kept = |tour: &mut Tour, shot: &str, schedule: Value| {
        saved(tour);
        tour.shot(shot);
        assert_eq!(server.definition(&name).2["schedule"], schedule);
    };
    repeat(&mut tour, "daily");
    // The times of the day stand in a menu, which the arrows go through: half past two is the thirtieth.
    tour.click("time");
    tour.pass(Duration::from_millis(300));
    tour.keys(&["down"; 30].join(" "));
    tour.shot("times");
    tour.keys("enter");
    kept(&mut tour, "daily", json!({ "cron": "30 14 * * *" }));
    repeat(&mut tour, "weekdays");
    kept(&mut tour, "weekdays", json!({ "cron": "30 14 * * 1-5" }));
    repeat(&mut tour, "weekly");
    choose(&mut tour, "weekday", &language.text("flows.schedule.day.4"));
    kept(&mut tour, "weekly", json!({ "cron": "30 14 * * 4" }));
    repeat(&mut tour, "monthly");
    tour.click("month-day");
    tour.wait("search");
    tour.pass(Duration::from_millis(400));
    tour.write("15");
    take(&mut tour, "15");
    kept(&mut tour, "monthly", json!({ "cron": "30 14 15 * *" }));
    repeat(&mut tour, "every");
    fill(&mut tour, "/schedule/every", "90");
    choose(
        &mut tour,
        "unit /schedule/every",
        &language.text("flows.panel.unit.minutes"),
    );
    kept(&mut tour, "every", json!({ "every": "PT90M" }));
    repeat(&mut tour, "after");
    fill(&mut tour, "/schedule/after", "2");
    choose(
        &mut tour,
        "unit /schedule/after",
        &language.text("flows.panel.unit.days"),
    );
    kept(&mut tour, "after", json!({ "after": "P2D" }));

    // On 28 March 2027 the clocks of Berlin go forward at two, so that there is no half past two.
    repeat(&mut tour, "custom");
    fill(&mut tour, "cron", "30 2 28 3 *");
    tour.click("time-zone");
    tour.wait("search");
    tour.pass(Duration::from_millis(400));
    tour.write("Berlin");
    take(&mut tour, "Europe/Berlin");
    for (field, choice) in [
        ("skipped", "flows.schedule.dstSkipped.shiftForward"),
        ("repeated", "flows.schedule.dstRepeated.later"),
        ("expired", "flows.schedule.expired.keep"),
    ] {
        choose(&mut tour, field, &language.text(choice));
    }
    tour.scroll("panel", 600.);
    kept(&mut tour, "custom", json!({ "cron": "30 2 28 3 *" }));
    let (id, revision, definition) = server.definition(&name);
    assert_eq!(
        definition["document"]["metadata"]["schedule"],
        json!({ "timeZone": "Europe/Berlin", "dst": { "skipped": "shiftForward", "repeated": "later" }, "expired": "keep" })
    );
    let checked = server.call(
        "automation.flow.verify",
        json!({ "id": id, "revision": revision }),
    );
    assert_eq!(checked["findings"], json!([]), "{checked}");
    // Turned on, it says when it runs next.
    tour.click("turn");
    tour.pass(Duration::from_millis(1500));
    tour.scroll("panel", 600.);
    tour.shot("on");
    let flow = server.call("automation.flow.get", json!({ "id": id }));
    assert!(flow["schedule"]["next"]["occurrence"].is_string(), "{flow}");
    server.remove(&id);
}

fn watching(look: &str, language: Language) {
    let Some(mut tour) = begin("flows-watching", look, language) else {
        return;
    };
    let server = Server::new();
    let name = edit::make(&mut tour, "watching");
    // A flow a person starts may be offered to other agents.
    tour.wait("offer");
    tour.click("offer");
    let offered = "Collects the numbers of the week";
    fill(&mut tour, "offer-description", offered);
    saved(&mut tour);
    tour.shot("offered");
    let metadata = || server.definition(&name).2["document"]["metadata"].clone();
    assert_eq!(
        metadata()["agent"],
        json!({ "offered": true, "description": offered })
    );
    tour.click("offer");
    saved(&mut tour);

    begin_with(&mut tour, "flows.starter.agent", language);
    let condition = "When the customer has signed";
    fill(&mut tour, "condition", condition);
    for (at, event) in [(0, "files.file.created"), (1, "todos.item.completed")] {
        tour.click("add-watch");
        let watch = format!("watch {at}");
        tour.wait(&watch);
        tour.click(&watch);
        tour.wait("search-steps");
        tour.write(event);
        let entry = format!("entry {event}");
        tour.wait(&entry);
        tour.click(&entry);
        tour.wait_gone(&entry);
    }
    fill(&mut tour, "subject 0", "contract-7");
    fill(&mut tour, "within", "4");
    saved(&mut tour);
    tour.shot("watches");
    let watched = || server.definition(&name).2["schedule"]["on"]["any"].clone();
    let first = json!({ "with": { "type": "files.file.created", "subject": "contract-7" } });
    let second = json!({ "with": { "type": "todos.item.completed" } });
    assert_eq!(watched(), json!([first, second]));
    assert_eq!(
        metadata()["agentStarter"],
        json!({ "condition": condition, "window": { "hours": 4 } })
    );
    tour.click("unwatch 1");
    saved(&mut tour);
    tour.shot("one-left");
    assert_eq!(watched(), json!([first]));
    server.remove(&server.definition(&name).0);
}

walks!(timing, watching);
