//! Booking pages: made, seen by a guest, changed, withdrawn; and an appointment looked at and cancelled.

use crate::{DARK, LIGHT, ask, go, open, own};
use gpui::{point, px};
use ows_api::calendar::{
    AppointmentList, AppointmentListInput, CalendarCreate, CalendarCreateInput, CalendarDelete,
    CalendarDeleteInput,
};
use ows_client::Api;
use ows_ui::{Language, Workspace, tour::Tour};
use std::time::Duration;

/// A calendar that goes when the walk ends, also where it fails. A booking page cannot be deleted, so it is made on one.
struct Own {
    api: Api,
    id: String,
}
impl Own {
    fn new(name: &str, tour: &mut Tour) -> Self {
        let input = CalendarCreateInput {
            name: name.to_owned(),
            ..Default::default()
        };
        let id = ask::<CalendarCreate>(tour, &input).id;
        tour.wait(&format!("calendar {name}"));
        let api = tour.update(|_, cx| Workspace::of(cx).api.clone());
        Self { api, id }
    }
}
impl Drop for Own {
    fn drop(&mut self) {
        let calendar = std::mem::take(&mut self.id);
        let gone = self
            .api
            .call::<CalendarDelete>(&CalendarDeleteInput { calendar });
        // A second panic would hide the first.
        assert!(gone.is_ok() || std::thread::panicking(), "{gone:?}");
    }
}

fn schedules(how: (&str, Language)) {
    let Some(mut tour) = open("calendar-schedules", how) else {
        return;
    };
    let name = own("booking");
    let calendar = Own::new(&name, &mut tour);
    walk(&mut tour, &name, &calendar.id);
}
fn walk(tour: &mut Tour, name: &str, calendar: &str) {
    tour.click("schedules");
    tour.wait("new-schedule");
    tour.shot("pages");
    tour.click("schedules-of");
    tour.click(&format!("schedules-of {name}"));
    tour.shot("empty");
    tour.click("new-schedule");
    tour.wait("schedule-title");
    tour.write(name);
    tour.shot("new");
    tour.click("remove day 4 0");
    tour.click("add day 0");
    tour.click("copy-hours 0");
    tour.click("copy-to 5");
    tour.shot("copying");
    tour.click("copy-apply");
    tour.shot("hours");
    tour.scroll("schedule-body", 700.);
    tour.click("adjust-date");
    tour.shot("days");
    tour.keys("escape");
    tour.scroll("schedule-body", 1200.);
    tour.click("add-question");
    tour.wait("confirm");
    tour.shot("question");
    tour.click("confirm");
    tour.click("add-lead");
    tour.shot("guests");
    tour.click("save-schedule");
    tour.wait(&format!("schedule {name}"));
    tour.shot("draft");
    let input = AppointmentListInput {
        calendar: calendar.to_owned(),
    };
    let made = ask::<AppointmentList>(tour, &input);
    assert_eq!(made.len(), 1);
    assert_eq!(made[0].questions.as_ref().map(Vec::len), Some(1));
    assert_eq!(made[0].reminder_minutes.as_ref().map(Vec::len), Some(2));
    assert!(made[0].windows.iter().any(|one| one.weekday == 6));

    tour.click(&format!("publish {name}"));
    tour.wait(&format!("withdraw {name}"));
    tour.shot("published");
    tour.click(&format!("copy {name}"));
    tour.click(&format!("open {name}"));
    let made = ask::<AppointmentList>(tour, &input);
    let public = made[0].public_id.clone().expect("it is published");
    let opened = tour.opened();
    assert!(
        opened
            .iter()
            .any(|address| address.ends_with(&format!("#/bookings/{public}")))
    );
    tour.click(&format!("edit {name}"));
    tour.wait("schedule-title");
    tour.click("schedule-title");
    tour.write(" b");
    tour.click("schedule-close");
    tour.wait("confirm");
    tour.shot("discarding");
    tour.click("confirm");
    tour.wait(&format!("withdraw {name}"));
    tour.click(&format!("withdraw {name}"));
    tour.wait("confirm");
    tour.shot("withdrawing");
    tour.click("confirm");
    tour.wait(&format!("publish {name}"));
    tour.keys("escape");
    tour.wait("title");
    go(
        tour,
        "#/calendar/booking/0f7a4c1e-3b5d-4e7a-9a53-1b3f0f6f0f6f",
    );
    tour.wait("booking-unknown");
    tour.shot("booking-unknown");
}

/// One date with hours of its own, a question in one's own words, and a reminder at a time of one's own.
fn special(how: (&str, Language)) {
    let Some(mut tour) = open("calendar-special", how) else {
        return;
    };
    let tour = &mut tour;
    let name = own("special");
    let calendar = Own::new(&name, tour);
    tour.click("schedules");
    tour.wait("new-schedule");
    tour.click("schedules-of");
    tour.click(&format!("schedules-of {name}"));
    tour.click("new-schedule");
    tour.wait("schedule-title");
    tour.write(&name);

    tour.scroll("schedule-body", 450.);
    tour.click("adjust-date");
    tour.pass(Duration::from_millis(300));
    // Next month, and the Wednesday in its third row.
    let field = tour.wait("adjust-date");
    let below = |x: f32, y: f32| field.bottom_left() + point(px(x), px(y));
    tour.click_at(below(193., 29.));
    tour.pass(Duration::from_millis(300));
    tour.shot("next-month");
    tour.click_at(below(107., 129.));
    tour.pass(Duration::from_millis(300));
    let named = |tour: &Tour, prefix: &str| {
        let names = tour.names().into_iter();
        let mut left = names.filter_map(|name| name.strip_prefix(prefix).map(str::to_owned));
        left.next()
    };
    let day = named(tour, "own-day ").expect("a date with hours of its own");
    tour.click(&format!("add {day}"));
    tour.pass(Duration::from_millis(300));
    tour.shot("own-day");

    tour.scroll("schedule-body", 1200.);
    tour.click("add-question");
    tour.wait("confirm");
    tour.pass(Duration::from_millis(400));
    tour.click("question-kind");
    tour.keys("up");
    tour.keys("enter");
    tour.click("question-label");
    tour.write("Which team are you in?");
    tour.click("question-required");
    tour.shot("own-question");
    tour.click("confirm");
    tour.wait("question Which team are you in?");
    tour.pass(Duration::from_millis(900));
    tour.click("lead 0");
    tour.pass(Duration::from_millis(300));
    tour.shot("own-leads");
    // The menu may open under the pointer, which chooses one already.
    tour.keys("down");
    tour.keys("up");
    tour.keys("enter");
    tour.wait("lead-amount");
    tour.pass(Duration::from_millis(400));
    tour.click("lead-amount");
    tour.keys("secondary-a");
    tour.write("2");
    tour.shot("own-reminder");
    tour.click("confirm");
    tour.wait_gone("lead-amount");
    tour.pass(Duration::from_millis(400));
    tour.shot("own-form");
    tour.click("save-schedule");
    tour.wait(&format!("schedule {name}"));
    let input = AppointmentListInput {
        calendar: calendar.id.clone(),
    };
    let made = ask::<AppointmentList>(tour, &input);
    let adjusted = made[0].adjustments.as_ref().expect("dates of their own");
    assert_eq!(
        (adjusted.len(), adjusted[0].date.as_str()),
        (1, day.as_str())
    );
    assert_eq!(adjusted[0].periods.len(), 2);
    assert_eq!(made[0].reminder_minutes.as_deref(), Some(&[2 * 1440][..]));
    let questions = serde_json::to_value(&made[0].questions).unwrap();
    assert_eq!(questions[0]["label"], "Which team are you in?");
    assert_eq!(questions[0]["required"], true);
}
#[test]
#[ignore = "needs a workspace that runs"]
fn special_light_in_chinese() {
    special(LIGHT);
}
#[test]
#[ignore = "needs a workspace that runs"]
fn special_dark_in_english() {
    special(DARK);
}

#[test]
#[ignore = "needs a workspace that runs"]
fn schedules_light_in_chinese() {
    schedules(LIGHT);
}
#[test]
#[ignore = "needs a workspace that runs"]
fn schedules_dark_in_english() {
    schedules(DARK);
}
