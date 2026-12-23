//! The calendar, walked through as a person: `OWS_TOUR=… OWS_TOUR_COOKIE=… cargo test -p ows-calendar --test tour --
//! --ignored`.
//!
//! The walks keep to the morning: what the app says stands over the afternoon, and would take the clicks.

use gpui::{Pixels, Point, point, px};
use jiff::Timestamp;
use ows_api::calendar::{
    EventCreate, EventCreateInput, EventDelete, EventDeleteInput, EventList, EventListInput,
    event_create::Time, event_get::Event, event_list::Occurrence,
};
use ows_shell::testing::tour;
use ows_ui::{Language, Route, Workspace, tour::Tour};
use std::{
    cell::RefCell,
    sync::{
        Mutex, MutexGuard, PoisonError,
        atomic::{AtomicI64, Ordering},
    },
    time::Duration,
};

#[path = "tour/bookings.rs"]
mod bookings;
#[path = "tour/calendars.rs"]
mod calendars;
#[path = "tour/events.rs"]
mod events;
#[path = "tour/facts.rs"]
mod facts;
#[path = "tour/links.rs"]
mod links;
#[path = "tour/many.rs"]
mod many;
#[path = "tour/meetings.rs"]
mod meetings;
#[path = "tour/more.rs"]
mod more;
#[path = "tour/moves.rs"]
mod moves;

const LIGHT: (&str, Language) = ("slack:light", Language::Chinese);
const DARK: (&str, Language) = ("slack.emerald:dark", Language::English);

/// One walk at a time: they share the calendar of one person, and what one makes would move what another looks for.
static ONE: Mutex<()> = Mutex::new(());
thread_local! {
    static HELD: RefCell<Option<MutexGuard<'static, ()>>> = const { RefCell::new(None) };
}

fn open(name: &str, (look, language): (&str, Language)) -> Option<Tour> {
    let mine = ONE.lock().unwrap_or_else(PoisonError::into_inner);
    HELD.with_borrow_mut(|held| *held = Some(mine));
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

/// Makes an event through the workspace itself, on the person's own calendar.
fn make(tour: &mut Tour, input: EventCreateInput) -> Event {
    ask::<EventCreate>(tour, &input)
}
/// The hours of a day from today, in the person's time.
fn hours(tour: &mut Tour, days: i32, from: i8, to: i8) -> Time {
    let clock = tour.update(|_, cx| ows_ui::When::clock(cx).clone());
    let day = clock
        .now()
        .date()
        .saturating_add(jiff::Span::new().days(days));
    let at = |hour: i8| {
        day.at(hour, 0, 0, 0)
            .strftime("%Y-%m-%dT%H:%M:%S")
            .to_string()
    };
    Time {
        kind: "zoned".into(),
        start: at(from),
        end: at(to),
        time_zone: clock.zone.iana_name().map(str::to_owned),
        ..Default::default()
    }
}
/// Deletes all of an event.
fn drop_event(tour: &mut Tour, event: &str) {
    let input = EventDeleteInput {
        event: event.to_owned(),
        ..Default::default()
    };
    ask::<EventDelete>(tour, &input);
}
/// The day within this week that lies `days` from today, or as far before it where the week ends.
fn within(tour: &mut Tour, days: i32) -> i32 {
    let today = tour.update(|_, cx| ows_ui::When::clock(cx).now().date());
    let column = i32::from(today.weekday().to_sunday_zero_offset());
    if column + days > 6 { -days } else { days }
}
