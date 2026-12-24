//! What an event holds: its meeting, its notes and files, who sees it, its own time zone and reminder; a copy of it;
//! a series that changes from one day on; and what the days leave out.

use super::*;
use ows_api::calendar::{EventGet, EventGetInput};

fn read(tour: &mut Tour, event: &str) -> Event {
    let input = EventGetInput {
        event: event.to_owned(),
    };
    ask::<EventGet>(tour, &input)
}

/// The notes were made with the event and carry its title. The other files are the person's, and stay.
fn remove_notes(tour: &mut Tour, event: &Event, title: &str) {
    let api = tour.update(|_, cx| Workspace::of(cx).api.clone());
    let named = serde_json::json!({ "query": title });
    let named = api.call_value("drive.file.lookup", &named).expect("files");
    let named = named["files"].as_array().expect("a list of files");
    for file in named {
        let is_attached = event
            .attachments
            .iter()
            .any(|one| file["id"] == one.id.as_str());
        let is_its = file["name"]
            .as_str()
            .is_some_and(|name| name.ends_with(title));
        if is_attached && is_its {
            let input = serde_json::json!({ "id": file["id"] });
            api.call_value("drive.file.trash", &input)
                .expect("the notes to go");
        }
    }
}

fn facts(how: (&str, Language), hour: i8) {
    let Some(mut tour) = open("calendar-facts", how) else {
        return;
    };
    let tour = &mut tour;
    let (title, day) = (own("facts"), within(tour, 1));
    let input = EventCreateInput {
        title: Some(title.clone()),
        time: hours(tour, day, hour, hour + 1),
        location: Some("Room 4".into()),
        description: Some("Bring the numbers. https://example.com/plan".into()),
        ..Default::default()
    };
    let event = make(tour, input).id;
    let name = format!("event {title}");
    tour.wait(&name);
    tour.click(&name);
    tour.wait("details-place");
    tour.shot("before");

    // A meeting and notes for it, a file, and who sees what.
    tour.click("edit");
    tour.wait("tab-find");
    tour.click("add-meet");
    tour.wait("no-meet");
    tour.click("make-notes");
    tour.wait("detach 0");
    tour.click("attach");
    tour.wait("confirm");
    tour.click("find-file");
    tour.write("Globex");
    tour.pass(Duration::from_millis(900));
    let file = tour
        .names()
        .into_iter()
        .find(|name| name.starts_with("file "));
    tour.click(&file.expect("a file of Globex"));
    tour.shot("files");
    tour.click("confirm");
    tour.wait("detach 1");
    // The dialog fades away over what is clicked next.
    tour.pass(Duration::from_millis(500));
    tour.click("show-as");
    tour.keys("down");
    tour.keys("down");
    tour.shot("show-as");
    tour.keys("enter");
    tour.click("visibility");
    tour.keys("down");
    tour.keys("down");
    tour.keys("down");
    tour.keys("enter");
    tour.click("reminder");
    tour.shot("reminders");
    tour.keys("escape");
    tour.shot("form");
    tour.click("save");
    tour.wait_gone("form");
    let saved = read(tour, &event);
    assert!(!saved.busy, "it leaves the time free");
    assert_eq!(saved.visibility, "private");
    assert_eq!(saved.attachments.len(), 3);
    tour.wait(&name);
    tour.click(&name);
    tour.wait("join");
    tour.wait("open-file 0");
    tour.shot("after");
    tour.click("copy-meeting");
    tour.shot("copied");
    tour.click("join");
    tour.pass(Duration::from_millis(600));
    let opened = tour.opened();
    assert!(opened.iter().any(|one| one.contains("meet")), "{opened:?}");

    // Another of the same, on the same day.
    tour.wait("duplicate");
    tour.click("duplicate");
    tour.wait("event-title");
    tour.shot("copy");
    tour.click("save");
    tour.wait_gone("form");
    let both = found(tour, &title);
    assert_eq!(both.len(), 2);
    for one in both {
        let own = read(tour, &one.event);
        assert_eq!(own.visibility, "private", "a copy is as private");
        drop_event(tour, &one.event);
        if one.event == event {
            remove_notes(tour, &own, &title);
        }
    }
}

#[test]
#[ignore = "needs a workspace that runs"]
fn facts_light_in_chinese() {
    facts(LIGHT, 9);
}
#[test]
#[ignore = "needs a workspace that runs"]
fn facts_dark_in_english() {
    facts(DARK, 10);
}

/// A series that gets another title from its second day on, and then all of it.
fn series(how: (&str, Language), hour: i8) {
    let Some(mut tour) = open("calendar-series", how) else {
        return;
    };
    let tour = &mut tour;
    let title = own("daily");
    let clock = tour.update(|_, cx| ows_ui::When::clock(cx).clone());
    // It ends on a date: the server splits no series that ends after a number of times.
    let last = clock.now().date().saturating_add(jiff::Span::new().days(4));
    let last = clock.zone.to_timestamp(last.at(23, 0, 0, 0)).unwrap();
    let last = last.strftime("%Y%m%dT%H%M%SZ");
    let input = EventCreateInput {
        title: Some(title.clone()),
        time: hours(tour, 0, hour, hour + 1),
        recurrence: Some(format!("FREQ=DAILY;UNTIL={last}")),
        ..Default::default()
    };
    let event = make(tour, input).id;
    assert_eq!(found(tour, &title).len(), 5);
    let today = tour.update(|_, cx| ows_ui::When::clock(cx).now().date());
    let date = today.saturating_add(jiff::Span::new().days(1));
    go(tour, &format!("#/calendar/day/{date}"));
    tour.wait_gone(&format!("day {today}"));
    let name = format!("event {title}");
    tour.wait(&name);
    tour.click(&name);
    tour.wait("details-repeats");
    tour.click("edit");
    tour.wait("event-title");
    let changed = own("changed");
    tour.click("event-title");
    tour.keys("secondary-a");
    tour.write(&changed);
    tour.click("save");
    tour.wait("scope");
    // The dialog slides in.
    tour.pass(Duration::from_millis(500));
    tour.shot("scope");
    tour.click("confirm");
    tour.wait_gone("form");
    let (first, rest) = (found(tour, &title), found(tour, &changed));
    assert_eq!((first.len(), rest.len()), (1, 4));
    tour.wait(&format!("event {changed}"));
    tour.shot("from-here-on");
    drop_event(tour, &event);
    let other = rest[0].event.clone();
    if other != event {
        drop_event(tour, &other);
    }
}
#[test]
#[ignore = "needs a workspace that runs"]
fn series_light_in_chinese() {
    series(LIGHT, 9);
}
#[test]
#[ignore = "needs a workspace that runs"]
fn series_dark_in_english() {
    series(DARK, 10);
}

/// The time zone of an event, the whole day, and what the views leave out.
fn views(how: (&str, Language)) {
    let Some(mut tour) = open("calendar-options", how) else {
        return;
    };
    let tour = &mut tour;
    let title = own("zone");
    go(tour, "#/calendar?create=event");
    tour.wait("event-title");
    if tour.sees("more-options") {
        tour.click("more-options");
    }
    tour.wait("tab-find");
    tour.click("event-title");
    tour.write(&title);
    tour.click("time-zone");
    tour.pass(Duration::from_millis(400));
    tour.write("Berlin");
    tour.pass(Duration::from_millis(400));
    tour.shot("zones");
    tour.keys("enter");
    tour.pass(Duration::from_millis(300));
    tour.shot("zone");
    tour.click("save");
    tour.wait_gone("form");
    let made = found(tour, &title);
    let event = read(tour, &made[0].event);
    assert_eq!(event.time.time_zone.as_deref(), Some("Europe/Berlin"));
    drop_event(tour, &event.id);

    tour.keys("w");
    let days = |tour: &Tour| {
        let names = tour.names();
        names
            .iter()
            .filter(|name| name.starts_with("day 2"))
            .count()
    };
    tour.pass(Duration::from_millis(300));
    assert_eq!(days(tour), 7);
    tour.click("views");
    tour.wait("weekends");
    tour.shot("switches");
    tour.click("weekends");
    tour.pass(Duration::from_millis(400));
    assert_eq!(days(tour), 5);
    tour.shot("no-weekends");
    tour.keys("m");
    tour.pass(Duration::from_millis(400));
    tour.shot("month-no-weekends");
    tour.click("views");
    tour.click("weekends");
    tour.keys("w");
    tour.pass(Duration::from_millis(400));
    assert_eq!(days(tour), 7);
}
#[test]
#[ignore = "needs a workspace that runs"]
fn options_light_in_chinese() {
    views(LIGHT);
}
#[test]
#[ignore = "needs a workspace that runs"]
fn options_dark_in_english() {
    views(DARK);
}

/// A whole day with a reminder at a time of one's own, and an answer for whoever invites someone who is away.
fn whole(how: (&str, Language)) {
    let Some(mut tour) = open("calendar-whole", how) else {
        return;
    };
    let tour = &mut tour;
    let title = own("whole");
    go(tour, "#/calendar?create=event");
    tour.wait("event-title");
    if tour.sees("more-options") {
        tour.click("more-options");
    }
    tour.wait("tab-find");
    tour.click("event-title");
    tour.write(&title);
    tour.click("all-day");
    tour.wait_gone("time-zone");
    tour.click("reminder");
    tour.keys("up");
    tour.keys("enter");
    tour.wait("reminder-minutes");
    tour.click("reminder-minutes");
    tour.keys("secondary-a");
    tour.write("45");
    tour.shot("form");
    tour.click("save");
    tour.wait_gone("form");
    let made = found(tour, &title);
    let event = read(tour, &made[0].event);
    assert_eq!(event.time.kind, "allDay");
    assert_eq!(event.reminder_minutes, Some(45));
    tour.wait(&format!("event {title}"));
    tour.click(&format!("event {title}"));
    tour.wait("details");
    tour.shot("details");
    tour.click("edit");
    tour.wait("reminder-minutes");
    tour.shot("again");
    tour.click("close-form");
    tour.wait_gone("form");
    drop_event(tour, &event.id);

    let away = own("away");
    tour.click("create");
    tour.click("create-out");
    tour.wait("decline-note");
    tour.click("event-title");
    tour.keys("secondary-a");
    tour.write(&away);
    tour.click("decline-note");
    tour.write("Back on Monday.");
    tour.shot("away");
    tour.click("save");
    tour.wait_gone("form");
    let made = found(tour, &away);
    let event = read(tour, &made[0].event);
    assert_eq!(event.auto_decline, Some(true));
    assert_eq!(event.decline_message.as_deref(), Some("Back on Monday."));
    drop_event(tour, &event.id);
}
#[test]
#[ignore = "needs a workspace that runs"]
fn whole_light_in_chinese() {
    whole(LIGHT);
}
#[test]
#[ignore = "needs a workspace that runs"]
fn whole_dark_in_english() {
    whole(DARK);
}

/// Long texts stay inside the card of the event: the server takes them, and people write them.
fn long(how: (&str, Language), hour: i8) {
    let Some(mut tour) = open("calendar-long", how) else {
        return;
    };
    let tour = &mut tour;
    let title = format!("{} and everything that is still open about it", own("long"));
    let place =
        "The large meeting room beside the reception on the second floor of the north building";
    // One word that is wider than the card.
    let words = format!(
        "https://example.com/{}",
        "a-plan-without-a-space-".repeat(6)
    );
    let day = within(tour, 1);
    let time = hours(tour, day, hour, hour + 1);
    let input = EventCreateInput {
        title: Some(title.clone()),
        time,
        location: Some(place.into()),
        description: Some(words),
        recurrence: Some("FREQ=WEEKLY;INTERVAL=2;BYDAY=MO,TU,WE,TH,FR;COUNT=2".into()),
        ..Default::default()
    };
    let event = make(tour, input).id;
    go(tour, &format!("#/calendar/event/{event}"));
    tour.wait("details-place");
    tour.wait("details-words");
    tour.shot("card");
    drop_event(tour, &event);
}

#[test]
#[ignore = "needs a workspace that runs"]
fn long_light_in_chinese() {
    long(LIGHT, 7);
}
#[test]
#[ignore = "needs a workspace that runs"]
fn long_dark_in_english() {
    long(DARK, 8);
}
