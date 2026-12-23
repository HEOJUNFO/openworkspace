//! What is dragged: hours and days of events, planned to-dos, and what repeats.

use crate::{DARK, LIGHT, ask, at, drop_event, found, hours, make, open, own, within};
use gpui::{point, px};
use ows_api::{
    calendar::{EventCreateInput, EventGet, EventGetInput},
    todos::{ItemCreate, ItemCreateInput, ItemDelete, ItemDeleteInput, item_create::Planned},
};
use ows_ui::{Language, When, tour::Tour};

fn moves(how: (&str, Language), hour: i8) {
    let Some(mut tour) = open("calendar-moves", how) else {
        return;
    };
    let title = own("move");
    let day = within(&mut tour, 1);
    let input = EventCreateInput {
        title: Some(title.clone()),
        time: hours(&mut tour, day, hour, hour + 1),
        ..Default::default()
    };
    let event = make(&mut tour, input).id;
    let name = format!("event {title}");
    let place = tour.wait(&name);
    // Two days back or on, and an hour later.
    let across = tour.wait("long").size.width / 7.;
    let by = if day > 0 { -across } else { across };
    let from = point(place.left() + px(12.), place.top() + px(16.));
    let to = point(from.x + by, from.y + px(48.));
    tour.drag_between(from, to, |tour| tour.shot("moving"));
    let get = EventGetInput {
        event: event.clone(),
    };
    let start = |tour: &mut Tour| ask::<EventGet>(tour, &get).time.start;
    let moved = format!("T{:02}:00", hour + 1);
    tour.shot("moved");
    let now = start(&mut tour);
    assert!(now.contains(&moved), "{now} is not at {moved}");
    // Its lower edge makes it longer.
    let place = tour.wait(&name);
    let from = point(place.center().x, place.bottom() - px(3.));
    let to = point(from.x, from.y + px(72.));
    tour.drag_between(from, to, |tour| tour.shot("longer"));
    tour.shot("long");
    let end = ask::<EventGet>(&mut tour, &get).time.end;
    assert!(end.contains(&format!("T{:02}:30", hour + 3)), "{end}");
    // The keys do it too.
    tour.click(&name);
    tour.wait("details-title");
    tour.keys("escape");
    tour.wait_gone("details-title");
    drop_event(&mut tour, &event);
    tour.wait_gone(&name);

    // Several days, drawn in the row above the hours and in the month.
    let place = tour.wait("long");
    let from = point(
        place.left() + place.size.width * 0.07,
        place.bottom() - px(4.),
    );
    let to = point(place.left() + place.size.width * 0.35, from.y);
    tour.drag_between(from, to, |tour| tour.shot("days"));
    let days = own("days");
    tour.wait("event-title");
    tour.write(&days);
    tour.click("save");
    tour.wait_gone("form");
    tour.shot("days-made");
    let made = found(&mut tour, &days);
    assert_eq!(made[0].time.kind, "allDay");
    tour.keys("m");
    tour.shot("month");
    tour.click(&format!("event {days}"));
    tour.wait("delete");
    tour.shot("month-details");
    tour.keys("escape");
    drop_event(&mut tour, &made[0].event);
}

#[test]
#[ignore = "needs a workspace that runs"]
fn moves_light_in_chinese() {
    moves(LIGHT, 8);
}
#[test]
#[ignore = "needs a workspace that runs"]
fn moves_dark_in_english() {
    moves(DARK, 13);
}

/// A row of radios, by its place.
fn choose_scope(tour: &mut Tour, at: f32, of: f32) {
    let place = tour.wait("scope");
    tour.shot("scope");
    let place = tour.wait("scope").union(&place);
    let y = place.top() + place.size.height * ((at + 0.5) / of);
    tour.click_at(point(place.left() + px(30.), y));
}

/// Something that repeats: a rule of one's own, one of it changed, and one of it deleted.
fn repeats(how: (&str, Language), hour: f32) {
    let Some(mut tour) = open("calendar-repeats", how) else {
        return;
    };
    let title = own("series");
    let spot = at(&mut tour, 0, hour);
    tour.click_at(spot);
    tour.wait("event-title");
    tour.write(&title);
    tour.click("more-options");
    tour.wait("tab-find");
    tour.click("repeat");
    tour.shot("repeat");
    // Every week on the day it is on.
    let names = tour.names();
    let mut weekly = names.iter().filter(|name| {
        name.starts_with("repeat Weekly") || name.starts_with("repeat \u{6bcf}\u{5468}\u{7684}")
    });
    let weekly = weekly.next().expect("it may repeat every week").clone();
    tour.click(&weekly);
    tour.wait("interval");
    tour.shot("rule");
    let today = tour.update(|_, cx| cx.clock().now().date());
    let other = (today.weekday().to_monday_zero_offset() + 1) % 7;
    let names = tour.names();
    let chips: Vec<_> = names
        .iter()
        .filter(|name| name.starts_with("day-chip "))
        .collect();
    assert_eq!(chips.len(), 7, "{other}");
    let next = ["MO", "TU", "WE", "TH", "FR", "SA", "SU"][other as usize];
    tour.click(&format!("day-chip {next}"));
    tour.shot("rule-days");
    tour.click("save");
    tour.wait_gone("form");
    let all = found(&mut tour, &title);
    assert!(all.len() >= 8, "{}", all.len());
    tour.keys("m");
    tour.shot("series");
    let names = tour.names();
    let shown = names
        .iter()
        .filter(|name| **name == format!("event {title}"));
    assert!(shown.count() >= 1);

    tour.click(&format!("event {title}"));
    tour.wait("details-repeats");
    tour.shot("series-details");
    tour.click("delete");
    choose_scope(&mut tour, 0., 3.);
    tour.click("confirm");
    tour.wait_gone("details-title");
    let left = found(&mut tour, &title).len();
    assert_eq!(left, all.len() - 1);
    drop_event(&mut tour, &all[0].event);
}

#[test]
#[ignore = "needs a workspace that runs"]
fn repeats_light_in_chinese() {
    repeats(LIGHT, 3.);
}
#[test]
#[ignore = "needs a workspace that runs"]
fn repeats_dark_in_english() {
    repeats(DARK, 8.);
}

/// To-dos on the calendar: planned hours that are dragged, a due date, and being done.
fn todos(how: (&str, Language), hour: i8) {
    let Some(mut tour) = open("calendar-todos", how) else {
        return;
    };
    let (title, day) = (own("todo"), within(&mut tour, 2));
    let time = hours(&mut tour, day, hour, hour + 1);
    let input = ItemCreateInput {
        title: title.clone(),
        due: Some(Some(time.start[..10].to_owned())),
        planned: Some(Some(Planned {
            start: time.start[..16].to_owned(),
            end: time.end[..16].to_owned(),
            time_zone: time.time_zone.clone(),
        })),
        ..Default::default()
    };
    let item = ask::<ItemCreate>(&mut tour, &input);
    let name = format!("plan {title}");
    let place = tour.wait(&name);
    tour.shot("todo");
    let from = point(place.center().x, place.center().y);
    let to = point(from.x, from.y + px(48.));
    tour.drag_between(from, to, |_| {});
    tour.shot("todo-moved");
    assert!(tour.wait(&name).top() > place.top() + px(40.));
    tour.click(&format!("ring {title}"));
    tour.shot("todo-done");
    ask::<ItemDelete>(
        &mut tour,
        &ItemDeleteInput {
            item: item.id,
            ..Default::default()
        },
    );
    tour.wait_gone(&name);
}

#[test]
#[ignore = "needs a workspace that runs"]
fn todos_light_in_chinese() {
    todos(LIGHT, 9);
}
#[test]
#[ignore = "needs a workspace that runs"]
fn todos_dark_in_english() {
    todos(DARK, 14);
}
