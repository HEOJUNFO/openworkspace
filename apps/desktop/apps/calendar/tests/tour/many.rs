//! Hundreds of events in one week, on a calendar of their own that goes with them.

use super::*;
use ows_api::calendar::{
    CalendarCreate, CalendarCreateInput, CalendarDelete, CalendarDeleteInput, EventImport,
    EventImportInput,
};
use std::{fmt::Write, time::Instant};

const MANY: i32 = 420;

/// Events of half an hour to two hours, spread over the days of the week so that several always lie side by side.
fn week_of(title: &str, first: jiff::civil::Date) -> String {
    let mut ics = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Tour//EN\r\n".to_owned();
    for at in 0..MANY {
        let day = first.saturating_add(jiff::Span::new().days(at % 7));
        let (hour, minute) = (at / 7 % 15 + 7, at % 4 * 15);
        let start = day.at(hour as i8, minute as i8, 0, 0);
        let end = start.saturating_add(jiff::Span::new().minutes(30 * (at % 4 + 1)));
        let write = |time: jiff::civil::DateTime| time.strftime("%Y%m%dT%H%M%S").to_string();
        let _ = write!(
            ics,
            "BEGIN:VEVENT\r\nUID:{at}.{title}@tour.test\r\nDTSTAMP:20261224T000000Z\r\nDTSTART:{}\r\nDTEND:{}\r\n\
             SUMMARY:{title} {at}\r\nEND:VEVENT\r\n",
            write(start),
            write(end),
        );
    }
    ics + "END:VCALENDAR\r\n"
}

/// How long one drawing of the whole window takes, in the middle of a few.
fn drawing(tour: &mut Tour) -> Duration {
    let mut took: Vec<_> = (0..15)
        .map(|_| {
            tour.update(|window, cx| {
                let begun = Instant::now();
                window.refresh();
                window.draw(cx).clear(cx);
                begun.elapsed()
            })
        })
        .collect();
    took.sort_unstable();
    took[took.len() / 2]
}

fn many(how: (&str, Language), weeks: i32) {
    let Some(mut tour) = open("calendar-many", how) else {
        return;
    };
    let tour = &mut tour;
    let name = own("many");
    let input = CalendarCreateInput {
        name: name.clone(),
        ..Default::default()
    };
    let calendar = ask::<CalendarCreate>(tour, &input).id;
    let today = tour.update(|_, cx| ows_ui::When::clock(cx).now().date());
    let first = today.first_of_month();
    let first = first.saturating_add(jiff::Span::new().months(4).weeks(weeks));
    let few = drawing(tour);
    let input = EventImportInput {
        calendar: Some(calendar.clone()),
        ics: week_of(&name, first),
    };
    let made = ask::<EventImport>(tour, &input).created.len();
    go(tour, &format!("#/calendar/month/{first}"));
    tour.wait(&format!("calendar {name}"));
    tour.pass(Duration::from_millis(1500));
    tour.shot("month");
    let month = drawing(tour);
    go(tour, &format!("#/calendar/fourDays/{first}"));
    tour.pass(Duration::from_millis(700));
    let days = drawing(tour);
    go(tour, &format!("#/calendar/week/{first}"));
    tour.pass(Duration::from_millis(700));
    tour.shot("week");
    let week = drawing(tour);
    println!("{made} events; empty {few:?}, month {month:?}, four days {days:?}, week {week:?}");
    ask::<CalendarDelete>(tour, &CalendarDeleteInput { calendar });
    assert_eq!(made as i32, MANY);
    // Without optimization. What people get takes a fraction of it.
    assert!(week < Duration::from_millis(250), "{week:?}");
}
#[test]
#[ignore = "needs a workspace that runs"]
fn many_light_in_chinese() {
    many(LIGHT, 0);
}
#[test]
#[ignore = "needs a workspace that runs"]
fn many_dark_in_english() {
    many(DARK, 2);
}
