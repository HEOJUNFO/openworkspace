//! Booking pages: made, seen by a guest, changed, withdrawn; and an appointment looked at and cancelled.

use crate::{DARK, LIGHT, ask, go, open, own};
use ows_api::calendar::{
    AppointmentList, AppointmentListInput, CalendarCreate, CalendarCreateInput, CalendarDelete,
    CalendarDeleteInput,
};
use ows_ui::{Language, tour::Tour};

/// A booking page cannot be deleted, so it is made on a calendar that is.
fn schedules(how: (&str, Language)) {
    let Some(mut tour) = open("calendar-schedules", how) else {
        return;
    };
    let name = own("booking");
    let input = CalendarCreateInput {
        name: name.clone(),
        ..Default::default()
    };
    let calendar = ask::<CalendarCreate>(&mut tour, &input).id;
    tour.wait(&format!("calendar {name}"));
    walk(&mut tour, &name, &calendar);
    ask::<CalendarDelete>(&mut tour, &CalendarDeleteInput { calendar });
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
