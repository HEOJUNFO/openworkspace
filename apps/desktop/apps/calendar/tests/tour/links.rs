//! What a link leads to, and what is found by looking for it.

use crate::{DARK, LIGHT, ask, go, open, own};
use ows_api::calendar::{
    EventCreate, EventCreateInput, EventDelete, EventDeleteInput, event_create::Time,
};
use ows_ui::{Language, When};

fn links(how: (&str, Language), days: i32) {
    let Some(mut tour) = open("calendar-links", how) else {
        return;
    };
    let title = own("link");
    let date = tour.update(|_, cx| cx.clock().now().date());
    let date = date.saturating_add(jiff::Span::new().days(days));
    let input = EventCreateInput {
        calendar: Some("primary:local-user".into()),
        title: Some(title.clone()),
        location: Some("Harbour".into()),
        time: Time {
            kind: "allDay".into(),
            start: date.to_string(),
            end: date.tomorrow().unwrap().to_string(),
            ..Default::default()
        },
        ..Default::default()
    };
    let event = ask::<EventCreate>(&mut tour, &input).id;
    go(&mut tour, &format!("#/calendar?event={event}"));
    tour.wait("details-title");
    tour.shot("event");
    tour.keys("escape");
    tour.wait_gone("details-title");
    go(&mut tour, "#/calendar?event=nothing-like-this");
    tour.wait("trouble");
    tour.shot("trouble");

    tour.keys("/");
    tour.wait("find-words");
    tour.shot("search");
    tour.click("find-more");
    tour.click("find-where");
    tour.write("harbour");
    tour.shot("search-options");
    tour.click("find-now");
    let row = format!("found-event {title}");
    tour.wait(&row);
    tour.shot("found");
    tour.click(&row);
    tour.wait("details-title");
    tour.shot("found-open");
    tour.keys("escape");
    tour.wait_gone("details-title");
    tour.wait(&row);
    tour.keys("escape");
    tour.wait_gone("find-page");
    go(&mut tour, "#/calendar?search=zzz-nothing&from=2026-01-01");
    tour.wait("find-words");
    tour.shot("found-nothing");
    go(
        &mut tour,
        "#/calendar?search=a&from=2026-05-01&to=2026-04-01",
    );
    tour.wait("problem");
    tour.shot("search-range");

    go(&mut tour, "#/calendar/week?create=meeting");
    tour.wait("tab-find");
    tour.shot("create-meeting");
    tour.keys("escape");
    go(&mut tour, "#/calendar/week?invite=grace@example.com");
    tour.wait("chosen Grace Hopper");
    tour.shot("invite");
    go(&mut tour, "#/calendar/month?manage=primary:local-user");
    tour.wait("sharing");
    tour.shot("manage");
    tour.click("done");
    tour.wait_gone("sharing");
    go(&mut tour, "#/calendar/week?reconnect=1");
    tour.wait("outside");
    tour.shot("outside");
    tour.click("done");
    ask::<EventDelete>(
        &mut tour,
        &EventDeleteInput {
            event,
            ..Default::default()
        },
    );
}

#[test]
#[ignore = "needs a workspace that runs"]
fn links_light_in_chinese() {
    links(LIGHT, 9);
}
#[test]
#[ignore = "needs a workspace that runs"]
fn links_dark_in_english() {
    links(DARK, 10);
}
