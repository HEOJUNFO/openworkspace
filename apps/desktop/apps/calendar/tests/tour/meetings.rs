//! Meetings of two: invited, answered, moved, and the kinds of events that keep others away.

use crate::{DARK, LIGHT, ask, at, drop_event, found, hours, own, within};
use ows_api::calendar::{
    EventCreate, EventCreateInput, EventDelete, EventDeleteInput, EventGet, EventGetInput,
    EventRespond, EventRespondInput,
};
use ows_client::{Address, Api, Client};
use ows_ui::{Language, Workspace, tour::Tour};

/// The other person of the workspace, whose cookie lies beside the one of the tour.
fn grace(tour: &mut Tour) -> Api {
    let mine = std::env::var("OWS_TOUR_COOKIE").expect("a tour has a cookie");
    let cookie = std::path::Path::new(&mine).with_file_name("grace.cookie");
    let cookie = std::fs::read_to_string(cookie).expect("the other person's cookie");
    let address: Address = tour.update(|_, cx| Workspace::of(cx).api.address().clone());
    Api::with_cookie(&Client::default(), address, cookie.trim(), "en-US")
}

/// The person invites someone, looks when both are free, and hears their answer.
fn meeting(how: (&str, Language), hour: f32) {
    let Some(mut tour) = crate::open("calendar-meeting", how) else {
        return;
    };
    let title = own("meeting");
    let spot = at(&mut tour, 2, hour);
    tour.click_at(spot);
    tour.wait("event-title");
    tour.write(&title);
    tour.click("more-options");
    tour.wait("tab-find");
    tour.click("guests");
    tour.write("Grace");
    tour.wait("found Grace Hopper");
    tour.shot("guest");
    tour.click("found Grace Hopper");
    tour.wait("chosen Grace Hopper");
    tour.click("tab-find");
    tour.shot("find");
    tour.click("tab-details");
    tour.click("tab-suggest");
    tour.shot("suggest");
    tour.click("tab-guests");
    tour.click("event-color");
    tour.shot("colors");
    tour.keys("escape");
    tour.click("save");
    tour.wait_gone("form");
    tour.shot("saved");
    let made = found(&mut tour, &title);
    let event = made[0].event.clone();
    let other = grace(&mut tour);
    let answer = EventRespondInput {
        event: Some(event.clone()),
        response: Some("accepted".into()),
        ..Default::default()
    };
    other
        .call::<EventRespond>(&answer)
        .expect("Grace is invited");
    tour.click(&format!("event {title}"));
    tour.wait("guest Grace Hopper");
    tour.shot("answered");
    tour.keys("escape");
    drop_event(&mut tour, &event);
}

#[test]
#[ignore = "needs a workspace that runs"]
fn meeting_light_in_chinese() {
    meeting(LIGHT, 5.);
}
#[test]
#[ignore = "needs a workspace that runs"]
fn meeting_dark_in_english() {
    meeting(DARK, 9.);
}

/// Someone else invites the person, who answers.
fn invited(how: (&str, Language), hour: i8) {
    let Some(mut tour) = crate::open("calendar-invited", how) else {
        return;
    };
    let title = own("invitation");
    let other = grace(&mut tour);
    let me = tour.update(|_, cx| Workspace::of(cx).me.user.id.clone());
    let day = within(&mut tour, 1);
    let input = EventCreateInput {
        title: Some(title.clone()),
        attendees: Some(vec![me.clone()]),
        time: hours(&mut tour, day, hour, hour + 1),
        ..Default::default()
    };
    let event = other.call::<EventCreate>(&input).expect("Grace invites").id;
    let name = format!("event {title}");
    tour.wait(&name);
    tour.shot("invited");
    tour.click(&name);
    tour.wait("answer accepted");
    tour.shot("question");
    tour.click("answer accepted");
    tour.shot("accepted");
    let get = EventGetInput {
        event: event.clone(),
    };
    let said = |other: &Api| {
        let event = other.call::<EventGet>(&get).expect("Grace's event");
        let mut all = event.responses.into_iter().flatten();
        all.find(|one| one.person == me).map(|one| one.response)
    };
    assert_eq!(said(&other).as_deref(), Some("accepted"));
    tour.click("answer declined");
    tour.shot("declined");
    assert_eq!(said(&other).as_deref(), Some("declined"));
    let input = EventDeleteInput {
        event,
        ..Default::default()
    };
    other
        .call::<EventDelete>(&input)
        .expect("Grace's event ends");
    tour.keys("escape");
    tour.wait_gone(&name);
}

#[test]
#[ignore = "needs a workspace that runs"]
fn invited_light_in_chinese() {
    invited(LIGHT, 11);
}
#[test]
#[ignore = "needs a workspace that runs"]
fn invited_dark_in_english() {
    invited(DARK, 12);
}

/// Time out of the office, time to think, and a to-do, out of the menu.
fn kinds(how: (&str, Language)) {
    let Some(mut tour) = crate::open("calendar-kinds", how) else {
        return;
    };
    for (item, kind) in [("create-out", "outOfOffice"), ("create-focus", "focusTime")] {
        let title = own("kind");
        tour.click("create");
        tour.click(item);
        tour.wait("event-title");
        tour.click("event-title");
        tour.keys("secondary-a");
        tour.write(&title);
        tour.shot(kind);
        tour.click("save");
        tour.wait_gone("form");
        let made = found(&mut tour, &title);
        let input = EventGetInput {
            event: made[0].event.clone(),
        };
        let event = ask::<EventGet>(&mut tour, &input);
        assert_eq!(event.event_kind.as_deref(), Some(kind));
        tour.shot(&format!("{kind}-made"));
        drop_event(&mut tour, &event.id);
    }
    tour.click("create");
    tour.click("create-task");
    tour.wait("event-title");
    tour.shot("task");
    tour.keys("escape");
    tour.wait_gone("form");
    tour.click("settings");
    tour.shot("settings");
    tour.keys("escape");
}

#[test]
#[ignore = "needs a workspace that runs"]
fn kinds_light_in_chinese() {
    kinds(LIGHT);
}
#[test]
#[ignore = "needs a workspace that runs"]
fn kinds_dark_in_english() {
    kinds(DARK);
}
