//! The calendar, walked through as a person: `OWS_TOUR=… OWS_TOUR_COOKIE=… cargo test -p ows-calendar --test tour --
//! --ignored`.

use gpui::{Pixels, Point, point, px};
use jiff::Timestamp;
use ows_api::calendar::{
    EventGet, EventGetInput, EventList, EventListInput, event_list::Occurrence,
};
use ows_shell::testing::tour;
use ows_ui::{Language, Workspace, tour::Tour};

const LIGHT: (&str, Language) = ("slack:light", Language::Chinese);
const DARK: (&str, Language) = ("slack.emerald:dark", Language::English);

fn open(name: &str, (look, language): (&str, Language)) -> Option<Tour> {
    let mut tour = tour(
        name,
        look,
        language,
        (1280., 820.),
        vec![ows_calendar::entry()],
    )?;
    tour.wait("title");
    Some(tour)
}

/// A name nobody else gives to anything.
fn own(what: &str) -> String {
    format!("Calendar {what} {}", Timestamp::now().as_millisecond())
}
/// Asks the workspace itself, as the person whose client it is.
fn ask<C: ows_api::Capability>(tour: &mut Tour, input: &C::Input) -> C::Output {
    let api = tour.update(|_, cx| Workspace::of(cx).api.clone());
    api.call::<C>(input).expect(C::ID)
}
/// The occurrences of what is named so, within the weeks around today.
fn found(tour: &mut Tour, title: &str) -> Vec<Occurrence> {
    let day = |days: i64| {
        let at = Timestamp::now() + jiff::Span::new().hours(days * 24);
        Some(at.to_string())
    };
    let input = EventListInput {
        from: day(-20),
        to: day(40),
        time_zone: Some("UTC".into()),
        ..Default::default()
    };
    let answer = ask::<EventList>(tour, &input);
    let all = answer.occurrences.unwrap_or_default().into_iter();
    all.filter(|one| one.title == title).collect()
}

/// A place in the week: a day by its distance from today, within the week, and hours below the first one shown.
fn at(tour: &mut Tour, day: i32, hour: f32) -> Point<Pixels> {
    let today = tour.update(|_, cx| ows_ui::When::clock(cx).now().date());
    // The week has room on one side of today at least.
    let day = if today.weekday().to_sunday_zero_offset() == 6 {
        -day
    } else {
        day
    };
    let date = today.saturating_add(jiff::Span::new().days(day));
    let column = tour.wait(&format!("day {date}"));
    point(column.center().x, column.top() + px(48. * hour))
}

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
    tour.drag(from, to, |tour| tour.shot("drawing"));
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
