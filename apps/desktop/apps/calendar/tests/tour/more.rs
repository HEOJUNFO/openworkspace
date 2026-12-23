//! What others offer to follow, where the person works every week, what comes out of the mail, and a briefing.

use super::*;
use ows_api::calendar::{
    CalendarDelete, CalendarDeleteInput, WorklocationList, WorklocationListInput,
};
use ows_client::{Address, Api, Client};
use serde_json::{Value, json};

/// The other person of the workspace, whose cookie lies beside the one of the tour.
fn grace(tour: &mut Tour) -> Api {
    let mine = std::env::var("OWS_TOUR_COOKIE").expect("a tour has a cookie");
    let cookie = std::path::Path::new(&mine).with_file_name("grace.cookie");
    let cookie = std::fs::read_to_string(cookie).expect("the other person's cookie");
    let address: Address = tour.update(|_, cx| Workspace::of(cx).api.address().clone());
    Api::with_cookie(&Client::default(), address, cookie.trim(), "en-US")
}

fn offers(how: (&str, Language), hour: i8) {
    let Some(mut tour) = open("calendar-offers", how) else {
        return;
    };
    let tour = &mut tour;
    let other = grace(tour);
    let (name, title) = (own("team"), own("planning"));
    let team = json!({ "name": name, "kind": "team", "organization": "read", "color": "#0b8043" });
    let team = other.call_value("calendar.calendar.create", &team);
    let team = team.expect("Grace makes a calendar")["id"]
        .as_str()
        .expect("an id")
        .to_owned();
    let event = EventCreateInput {
        calendar: Some(team.clone()),
        title: Some(title.clone()),
        time: hours(tour, 0, hour, hour + 1),
        ..Default::default()
    };
    other
        .call::<EventCreate>(&event)
        .expect("Grace plans something");

    tour.click("discover");
    tour.wait("discover-search");
    tour.click("discover-search");
    tour.write(&name);
    tour.wait(&format!("subscribe {name}"));
    tour.shot("offered");
    tour.click(&format!("subscribe {name}"));
    tour.wait(&format!("calendar {name}"));
    tour.shot("followed");
    tour.click("done");
    tour.wait_gone("discover-search");
    let shown = format!("event {title}");
    tour.wait(&shown);
    tour.shot("on-the-days");
    // Hidden and shown again.
    tour.click(&format!("calendar {name}"));
    tour.wait_gone(&shown);
    tour.click(&format!("calendar {name}"));
    tour.wait(&shown);
    tour.click(&shown);
    tour.wait("details");
    assert!(
        !tour.sees("edit") && !tour.sees("delete"),
        "it is only read"
    );
    tour.shot("read-only");
    tour.keys("escape");
    // Followed no longer, it goes from the days.
    tour.click("discover");
    tour.wait("discover-search");
    tour.pass(Duration::from_millis(500));
    tour.click("discover-search");
    tour.write(&name);
    tour.pass(Duration::from_millis(600));
    tour.click(&format!("subscribe {name}"));
    tour.wait_gone(&format!("calendar {name}"));
    tour.click("done");
    tour.wait_gone("discover-search");
    tour.wait_gone(&shown);
    other
        .call::<CalendarDelete>(&CalendarDeleteInput { calendar: team })
        .expect("Grace's calendar goes");

    tour.click("settings");
    tour.wait("settings-mail");
    tour.shot("settings-menu");
    tour.click("settings-mail");
    tour.pass(Duration::from_millis(700));
    tour.shot("from-mail");
    tour.keys("escape");
}
#[test]
#[ignore = "needs a workspace that runs"]
fn offers_light_in_chinese() {
    offers(LIGHT, 11);
}
#[test]
#[ignore = "needs a workspace that runs"]
fn offers_dark_in_english() {
    offers(DARK, 12);
}

/// The place of every Saturday and Sunday, which nobody else in the workspace has set.
fn weekly(how: (&str, Language)) {
    let Some(mut tour) = open("calendar-weekly", how) else {
        return;
    };
    let tour = &mut tour;
    let date = tour.update(|_, cx| ows_ui::When::clock(cx).now().date());
    let list = |tour: &mut Tour| {
        let input = WorklocationListInput {
            from: date.to_string(),
            to: date.to_string(),
            people: None,
        };
        ask::<WorklocationList>(tour, &input).weekly
    };
    assert!(list(tour).is_empty(), "the person has places of their own");
    tour.click("create");
    tour.click("create-place");
    tour.wait("weekly");
    // The dialog slides in.
    tour.pass(Duration::from_millis(500));
    tour.click("weekly");
    tour.pass(Duration::from_millis(200));
    tour.shot("weekdays");
    for day in 1..=5 {
        tour.click(&format!("day-chip weekday {day}"));
    }
    tour.click("day-chip weekday 6");
    tour.shot("saturday");
    tour.click("confirm");
    tour.wait_gone("place-kind");
    let days: Vec<_> = list(tour).iter().map(|one| one.weekday).collect();
    assert_eq!(days, [6]);
    tour.shot("saved");
    let input = json!({ "weekdays": [6] });
    let api = tour.update(|_, cx| Workspace::of(cx).api.clone());
    api.call_value("calendar.worklocation.clear", &input)
        .expect("the place goes");
}
#[test]
#[ignore = "needs a workspace that runs"]
fn weekly_light_in_chinese() {
    weekly(LIGHT);
}
#[test]
#[ignore = "needs a workspace that runs"]
fn weekly_dark_in_english() {
    weekly(DARK);
}

/// A briefing before a meeting to come, once the person wants them.
fn briefing(how: (&str, Language), hour: i8) {
    let Some(mut tour) = open("calendar-briefing", how) else {
        return;
    };
    let tour = &mut tour;
    let api = tour.update(|_, cx| Workspace::of(cx).api.clone());
    let settings = |api: &Api| -> Value {
        let settings = api.call_value("copilot.meetingprep.settings", &json!({}));
        settings.expect("the settings of briefings")
    };
    let before = settings(&api);
    if before["allowed"] != true || before["enabled"] == true {
        return;
    }
    let title = own("briefing");
    let date = tour.update(|_, cx| ows_ui::When::clock(cx).now().date());
    let date = date.saturating_add(jiff::Span::new().days(9));
    let input = json!({
        "title": title,
        "time": {
            "kind": "zoned", "timeZone": "Asia/Tokyo",
            "start": date.at(hour, 0, 0, 0).to_string(), "end": date.at(hour, 30, 0, 0).to_string(),
        },
    });
    let made = api
        .call_value("calendar.event.create", &input)
        .expect("an event");
    let event = made["id"].as_str().expect("an id").to_owned();
    go(tour, &format!("#/calendar/event/{event}"));
    tour.wait("details");
    // A briefing is for a meeting, so it gets one first.
    tour.wait("add-meeting");
    tour.click("add-meeting");
    tour.wait("no-meet");
    tour.click("save");
    tour.wait_gone("form");
    go(tour, &format!("#/calendar/event/{event}"));
    tour.wait("prepare");
    tour.shot("offered");
    tour.click("prepare");
    tour.wait_gone("prepare");
    tour.shot("wanted");
    let now = settings(&api);
    assert_eq!(now["enabled"], true);
    let back = json!({ "enabled": false, "expectedVersion": now["version"] });
    api.call_value("copilot.meetingprep.configure", &back)
        .expect("as it was");
    drop_event(tour, &event);
}
#[test]
#[ignore = "needs a workspace that runs"]
fn briefing_light_in_chinese() {
    briefing(LIGHT, 10);
}
#[test]
#[ignore = "needs a workspace that runs"]
fn briefing_dark_in_english() {
    briefing(DARK, 12);
}
