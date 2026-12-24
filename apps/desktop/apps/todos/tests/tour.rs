//! The to-dos, walked through as a person: `OWS_TOUR=… OWS_TOUR_COOKIE=… cargo test -p ows-todos --test tour -- --ignored`.
//! The walk through the rules changes what holds for the person and for the organization, so it wants a workspace of its
//! own, with an administrator and a model: `OWS_TOUR_MODEL`, the address of `tests/support/model-stub.mjs`, says that
//! this is one. `OWS_TOUR_MEETING` is the title of a to-do that waits there from the minutes of a meeting the person
//! organized.

use jiff::ZonedDateTime;
use ows_shell::testing::tour;
use ows_ui::{Language, Route, When, Workspace, open, tour::Tour};
use serde_json::{Value, json};

fn walk(look: &str, language: Language, mark: &str) {
    let entries = vec![ows_todos::entry()];
    let Some(mut tour) = tour("todos", look, language, (1280., 800.), entries) else {
        return;
    };
    tour.wait("card tasks");
    tour.click("card tasks");
    tour.wait("view all");
    // A list of its own, so that the tour finds what it made.
    let now = std::time::SystemTime::UNIX_EPOCH.elapsed().unwrap();
    let list = format!("Tour {mark} {}", now.as_secs());
    tour.click("new-list");
    tour.wait("confirm");
    tour.write(&list);
    tour.shot("new-list");
    tour.keys("enter");
    tour.wait(&format!("list {list}"));
    tour.click(&format!("list {list}"));
    tour.wait("empty");
    tour.shot("empty");
    for title in ["Book the venue", "Send the invitations"] {
        tour.click("add");
        tour.write(title);
        tour.keys("enter");
        tour.wait(&format!("item {title}"));
    }
    tour.click("star Book the venue");
    tour.wait("starred Book the venue");
    tour.click("item Book the venue");
    tour.wait("detail");
    tour.click("add-step");
    tour.write("Ask for prices");
    tour.keys("enter");
    tour.wait("step-tick Ask for prices");
    tour.click("notes");
    tour.write("Forty people, near the station");
    tour.click("title");
    tour.click("due");
    tour.pass(std::time::Duration::from_millis(300));
    tour.shot("due");
    tour.keys("escape");
    tour.click("people");
    tour.write("el");
    tour.wait("found Elena Vance \u{b7} Demo");
    tour.shot("people");
    tour.click("found Elena Vance \u{b7} Demo");
    tour.wait("chosen Elena Vance \u{b7} Demo");
    tour.shot("detail");
    // Finishing asks about the open step.
    tour.click("finish");
    tour.wait("only-this");
    tour.shot("steps");
    tour.click("confirm");
    tour.wait("done");
    tour.click("done");
    tour.wait("tick Book the venue");
    tour.shot("completed");
    tour.click("tick Book the venue");
    tour.wait_gone("done");
    tour.click("close-detail");
    for view in ["today", "starred", "all"] {
        tour.click(&format!("view {view}"));
        tour.shot(view);
    }
    tour.click(&format!("list {list}"));
    tour.click("list-menu");
    tour.wait("delete-list");
    tour.shot("list-menu");
    tour.click("delete-list");
    tour.wait("confirm");
    tour.shot("delete-list");
    tour.click("confirm");
    tour.wait_gone(&format!("list {list}"));
}

fn call(tour: &mut Tour, id: &str, input: Value) -> Value {
    let api = tour.update(|_, cx| Workspace::of(cx).api.clone());
    api.call_value(id, &input)
        .unwrap_or_else(|error| panic!("{id}: {error:?}"))
}
fn go(tour: &mut Tour, link: &str) {
    let route = Route::of([link]);
    tour.update(|window, cx| open(route, window, cx));
}

/// A to-do that a meeting the person organized gave them: confirmed by the rule, and put back.
fn meeting(tour: &mut Tour, title: &str) {
    tour.click("view pending");
    tour.wait(&format!("item {title}"));
    tour.click(&format!("item {title}"));
    tour.wait("suggest");
    tour.click("suggest");
    tour.wait("offer");
    tour.shot("meeting");
    tour.click("accept-offer");
    tour.wait("by organizedMeeting");
    tour.shot("confirmed");
    tour.click("undo organizedMeeting");
    tour.wait_gone("by organizedMeeting");
    tour.wait(&format!("item {title}"));
}

/// The rules by which the person's agent plans: chosen, asked for one to-do, taken and taken back.
fn rules(look: &str, language: Language) {
    if std::env::var("OWS_TOUR_MODEL").is_err() {
        return;
    }
    let entries = vec![ows_todos::entry()];
    let Some(mut tour) = tour("todos-rules", look, language, (1280., 800.), entries) else {
        return;
    };
    tour.wait("bell");
    // Every hour of every day, so that there is an opening whenever the walk is taken.
    let mine = tour.update(|_, cx| {
        let here = Workspace::of(cx);
        let mine = json!({"id": format!("person:{}", here.me.user.id)});
        let kept = here.api.call_value("calendar.businesscalendar.get", &mine);
        kept.map_or(json!(0), |kept| kept["version"].clone())
    });
    let now: ZonedDateTime = tour.update(|_, cx| cx.clock().now());
    let zone = now.time_zone().iana_name().unwrap_or("UTC").to_owned();
    let hours = json!({
        "expectedVersion": mine,
        "rules": {
            "timeZone": zone, "workingDays": [1, 2, 3, 4, 5, 6, 7],
            "hours": [{"start": "00:00", "end": "23:59"}], "holidays": [], "exceptions": [],
        },
    });
    call(&mut tour, "calendar.workinghours.save", hours);
    let kept = call(&mut tour, "todos.rules.settings", json!({}));
    let none = json!({"enabled": [], "expectedVersion": kept["version"]});
    call(&mut tour, "todos.rules.configure", none);
    let stamp = now.timestamp().as_second();
    let (soon, later) = (
        format!("Prepare the launch notes {stamp}"),
        format!("Water the plants {stamp}"),
    );
    let month = jiff::Span::new().days(30);
    let far = now.date().saturating_add(month).to_string();
    let today = now.date().to_string();
    let mut make = |title: &str, due: &str| {
        let made = json!({"title": title, "due": due});
        call(&mut tour, "todos.item.create", made)["id"].clone()
    };
    let (item, other) = (make(&soon, &today), make(&later, &far));

    go(&mut tour, "tasks");
    tour.wait("rules");
    tour.click("rules");
    tour.wait("rule weeklyPlan off");
    tour.click("rule organizedMeeting off");
    tour.wait("rule organizedMeeting on");
    let kept = call(&mut tour, "todos.rules.settings", json!({}));
    assert_eq!(kept["enabled"], json!(["organizedMeeting"]));
    tour.shot("chosen");

    tour.click(&format!("item {soon}"));
    tour.wait("suggest");
    tour.shot("assistant");
    tour.click("suggest");
    tour.wait("offer");
    tour.shot("offer");
    let read = |tour: &mut Tour| call(tour, "todos.item.get", json!({"item": item}));
    assert!(read(&mut tour)["planned"].is_null(), "only offered");
    tour.click("accept-offer");
    tour.wait("by weeklyPlan");
    let planned = read(&mut tour);
    assert!(planned["planned"]["start"].is_string(), "{planned}");
    assert_eq!(planned["ruleChanges"][0]["rule"], "weeklyPlan");
    tour.wait(&format!("plan {soon}"));
    tour.shot("planned");
    tour.click("undo weeklyPlan");
    tour.wait_gone("by weeklyPlan");
    assert!(read(&mut tour)["planned"].is_null(), "taken back");
    tour.shot("undone");

    // What is due in a month is not planned this week.
    tour.click(&format!("item {later}"));
    tour.wait("suggest");
    tour.click("suggest");
    tour.wait("no-offer");
    tour.shot("no-offer");

    if let Ok(title) = std::env::var("OWS_TOUR_MEETING") {
        meeting(&mut tour, &title);
    }

    // An administrator rules one out: it can be given up, and not be chosen again.
    let limit = "todos.allowPersonalTaskRules";
    let allow = |tour: &mut Tour, rules: Value| {
        let past = call(tour, "admin.setting.history", json!({"key": limit}));
        let past = past.as_array().into_iter().flatten();
        let version = past.filter_map(|one| one["version"].as_i64()).max();
        let version = version.unwrap_or(0);
        let change = json!({"key": limit, "expectedVersion": version, "value": rules});
        call(tour, "admin.setting.change", change);
    };
    allow(&mut tour, json!(["weeklyPlan"]));
    tour.click("rule organizedMeeting on");
    tour.wait("rule organizedMeeting off");
    let kept = call(&mut tour, "todos.rules.settings", json!({}));
    assert_eq!(kept["allowed"], json!(["weeklyPlan"]));
    assert_eq!(kept["enabled"], json!([]));
    tour.shot("limited");
    allow(&mut tour, json!(["weeklyPlan", "organizedMeeting"]));
    for item in [item.clone(), other] {
        call(&mut tour, "todos.item.delete", json!({"item": item}));
    }
}

#[test]
#[ignore = "needs a workspace that runs"]
fn rules_light_in_chinese() {
    rules("slack:light", Language::Chinese);
}

#[test]
#[ignore = "needs a workspace that runs"]
fn rules_dark_in_english() {
    rules("slack.emerald:dark", Language::English);
}

#[test]
#[ignore = "needs a workspace that runs"]
fn light_in_chinese() {
    walk("slack:light", Language::Chinese, "one");
}

#[test]
#[ignore = "needs a workspace that runs"]
fn dark_in_english() {
    walk("slack.emerald:dark", Language::English, "two");
}
