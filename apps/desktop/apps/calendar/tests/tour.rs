//! The calendar, walked through as a person: `OWS_TOUR=… OWS_TOUR_COOKIE=… cargo test -p ows-calendar --test tour --
//! --ignored`.

use gpui::{Pixels, Point, point, px};
use jiff::Timestamp;
use ows_api::calendar::{EventList, EventListInput, event_list::Occurrence};
use ows_shell::testing::tour;
use ows_ui::{Language, Route, Workspace, tour::Tour};
use std::sync::atomic::{AtomicI64, Ordering};

#[path = "tour/bookings.rs"]
mod bookings;
#[path = "tour/calendars.rs"]
mod calendars;
#[path = "tour/events.rs"]
mod events;
#[path = "tour/links.rs"]
mod links;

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
    // What is beside the days no longer moves.
    let me = tour.update(|_, cx| Workspace::of(cx).me.user.name.clone());
    tour.wait(&format!("calendar {me}"));
    Some(tour)
}

/// A name nobody else gives to anything.
fn own(what: &str) -> String {
    // Two walks at once begin in the same moment.
    static MADE: AtomicI64 = AtomicI64::new(0);
    let one = MADE.fetch_add(1, Ordering::Relaxed);
    format!(
        "Calendar {what} {}",
        Timestamp::now().as_millisecond() + one
    )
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

/// Follows a link, as a message or another app holds it.
fn go(tour: &mut Tour, link: &str) {
    let route = Route::parse(link, "").expect("a place of the workspace");
    tour.update(|window, cx| ows_ui::open(route, window, cx));
}
