//! The views, and events from their making to their end.

use crate::{DARK, LIGHT, ask, at, found, open, own};
use ows_api::calendar::{EventGet, EventGetInput};
use ows_ui::{Language, tour::Tour};

/// Every view, and the way from one to the next.
fn views(how: (&str, Language)) {
    let Some(mut tour) = open("calendar-views", how) else {
        return;
    };
    tour.shot("week");
    let starting = |tour: &Tour, begin: &str| {
        let names = tour.names();
        names.iter().filter(|name| name.starts_with(begin)).count()
    };
    assert_eq!(starting(&tour, "head "), 7);
    for (view, key, begin, count) in [
        ("day", "d", "head ", 1),
        ("fourDays", "x", "head ", 4),
        ("month", "m", "cell ", 35),
        ("year", "y", "head ", 0),
        ("schedule", "a", "cell ", 0),
    ] {
        tour.keys(key);
        tour.shot(view);
        assert_eq!(starting(&tour, begin), count, "{view}");
    }
}

#[test]
#[ignore = "needs a workspace that runs"]
fn views_light_in_chinese() {
    views(LIGHT);
}
#[test]
#[ignore = "needs a workspace that runs"]
fn views_dark_in_english() {
    views(DARK);
}

/// An event from an empty place of the week to its end: made with the small form, moved, changed in full, deleted.
fn event(how: (&str, Language), hour: f32) {
    let Some(mut tour) = open("calendar-event", how) else {
        return;
    };
    let title = own("review");
    let (from, to) = (at(&mut tour, 1, hour), at(&mut tour, 1, hour + 1.5));
    tour.drag_between(from, to, |tour| tour.shot("drawing"));
    tour.wait("event-title");
    tour.write(&title);
    tour.shot("small");
    tour.click("times");
    tour.click("options");
    tour.shot("small-open");
    tour.click("save");
    tour.wait_gone("form");
    tour.wait(&format!("event {title}"));
    tour.shot("made");
    let made = found(&mut tour, &title);
    assert_eq!(made.len(), 1);

    tour.click(&format!("event {title}"));
    tour.wait("details-title");
    tour.wait("edit");
    tour.shot("details");
    tour.click("edit");
    tour.wait("tab-find");
    tour.shot("full");
    tour.click("location");
    tour.write("Room 4");
    tour.click("description");
    tour.write("Bring the plan");
    tour.click("save");
    tour.wait_gone("form");
    let input = EventGetInput {
        event: made[0].event.clone(),
    };
    let event = ask::<EventGet>(&mut tour, &input);
    assert_eq!(event.location.as_deref(), Some("Room 4"));
    assert_eq!(event.description.as_deref(), Some("Bring the plan"));

    tour.click(&format!("event {title}"));
    tour.wait("details-place");
    tour.shot("details-more");
    tour.click("delete");
    tour.wait("confirm");
    tour.shot("deleting");
    tour.click("confirm");
    tour.shot("deleted");
    tour.wait_gone(&format!("event {title}"));
    assert!(found(&mut tour, &title).is_empty());
}

#[test]
#[ignore = "needs a workspace that runs"]
fn event_light_in_chinese() {
    event(LIGHT, 2.);
}
#[test]
#[ignore = "needs a workspace that runs"]
fn event_dark_in_english() {
    event(DARK, 6.);
}
