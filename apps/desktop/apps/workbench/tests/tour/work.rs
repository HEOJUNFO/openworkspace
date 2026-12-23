//! What waits and what comes: to-dos, the week ahead, new files, messages.

use super::*;
use ows_api::{
    calendar::{EventCreate, EventCreateInput, EventDelete, EventDeleteInput, event_create::Time},
    todos::{
        ItemComplete, ItemCompleteInput, ItemDelete, ItemDeleteInput, ItemList, ItemListInput,
    },
};
use ows_ui::When;
use std::fs;

#[test]
#[ignore = "needs a workspace to walk through"]
fn tasks_light_in_chinese() {
    tasks(LIGHT);
}
#[test]
#[ignore = "needs a workspace to walk through"]
fn tasks_dark_in_english() {
    tasks(DARK);
}
fn tasks(look: (&str, Language)) {
    let Some(mut tour) = open("workbench-tasks", look) else {
        return;
    };
    let tour = &mut tour;
    let title = own("task");
    tour.click("new-task");
    tour.wait("task-title");
    tour.write("x");
    tour.shot("new");
    tour.keys("escape");
    tour.wait_gone("task-title");
    tour.click("new-task");
    tour.wait("task-title");
    tour.write(&title);
    tour.click("task-due");
    tour.pass(Duration::from_millis(400));
    tour.shot("due");
    // The calendar begins at today.
    tour.keys("escape");
    tour.click("task-title");
    tour.keys("enter");
    tour.wait_gone("task-title");
    let input = ItemListInput {
        view: Some("all".into()),
        ..Default::default()
    };
    let made = ask::<ItemList>(tour, &input).items;
    let made = made.into_iter().find(|item| item.title == title);
    let made = made.expect("the to-do was made");
    let name = format!("pending {title}");
    tour.wait(&name);
    tour.shot("made");

    // Another client gives it a day and finishes it: the numbers follow by themselves.
    let today = tour.update(|_, cx| cx.clock().now().date());
    let due = ows_api::todos::ItemUpdateInput {
        item: made.id.clone(),
        due: Some(Some(today.to_string())),
        ..Default::default()
    };
    ask::<ows_api::todos::ItemUpdate>(tour, &due);
    tour.click("state pending");
    tour.wait(&name);
    tour.shot("due-today");
    let done = ItemCompleteInput {
        item: made.id.clone(),
        ..Default::default()
    };
    ask::<ItemComplete>(tour, &done);
    tour.wait_gone(&name);
    tour.click("state done");
    tour.wait(&name);
    tour.shot("done");
    tour.click("back-pending");
    tour.click("metric tasks");
    tour.wait(&format!("record {title}"));
    tour.shot("finished");
    tour.click(&format!("record {title}"));
    assert!(led(tour).contains(&format!("#/tasks/item/{}", made.id)));
    ask::<ItemDelete>(tour, &ItemDeleteInput { item: made.id });
}

#[test]
#[ignore = "needs a workspace to walk through"]
fn week_light_in_chinese() {
    week(LIGHT);
}
#[test]
#[ignore = "needs a workspace to walk through"]
fn week_dark_in_english() {
    week(DARK);
}
/// Events that go when the walk ends, also where it fails: they would stand in the way of the next one.
struct Made(Api, Vec<String>);
impl Drop for Made {
    fn drop(&mut self) {
        for event in self.1.drain(..) {
            let input = EventDeleteInput {
                event,
                ..Default::default()
            };
            let _ = self.0.call::<EventDelete>(&input);
        }
    }
}
fn week(look: (&str, Language)) {
    let Some(mut tour) = open("workbench-week", look) else {
        return;
    };
    let tour = &mut tour;
    let (title, late) = (own("meeting"), own("day"));
    let clock = tour.update(|_, cx| cx.clock().clone());
    let now = clock.now();
    let start = now.saturating_add(jiff::Span::new().minutes(2));
    let zone = clock.zone.iana_name().map(str::to_owned);
    let write = |time: &jiff::ZonedDateTime| time.strftime("%Y-%m-%dT%H:%M:%S").to_string();
    let meeting = EventCreateInput {
        title: Some(title.clone()),
        time: Time {
            kind: "zoned".into(),
            start: write(&start),
            end: write(&start.saturating_add(jiff::Span::new().minutes(45))),
            time_zone: zone,
            ..Default::default()
        },
        attendees: Some(vec!["162f3b60-3c71-49e6-8362-da9d2d30fb7c".into()]),
        location: Some("https://example.com/room".into()),
        ..Default::default()
    };
    let meeting = ask::<EventCreate>(tour, &meeting);
    let mut made = Made(api(tour), vec![meeting.id.clone()]);
    let day = now.date().saturating_add(jiff::Span::new().days(3));
    let all_day = EventCreateInput {
        title: Some(late.clone()),
        time: Time {
            kind: "allDay".into(),
            start: day.to_string(),
            end: day.saturating_add(jiff::Span::new().days(1)).to_string(),
            ..Default::default()
        },
        ..Default::default()
    };
    made.1.push(ask::<EventCreate>(tour, &all_day).id);
    reach(tour, &format!("next {title}"));
    tour.shot("ahead");
    // A full week shows the rest of it when asked.
    let rows = |tour: &Tour| {
        let names = tour.names().into_iter();
        names.filter(|name| name.starts_with("next ")).count()
    };
    tour.scroll("overview", 400.);
    tour.pass(Duration::from_millis(300));
    if tour.sees("agenda-more") {
        let before = rows(tour);
        tour.click("agenda-more");
        tour.pass(Duration::from_millis(300));
        assert!(rows(tour) >= before);
        tour.shot("more");
    }
    tour.scroll("overview", -3000.);
    tour.click(&format!("ahead {day}"));
    reach(tour, &format!("next {late}"));
    tour.scroll("overview", -3000.);
    tour.wait_gone(&format!("next {title}"));
    tour.shot("day");
    reach(tour, "show-week");
    tour.click("show-week");
    tour.scroll("overview", -3000.);
    reach(tour, &format!("next {title}"));
    tour.click(&format!("next {title}"));
    assert!(led(tour).contains(&meeting.id));
    tour.scroll("overview", -3000.);
    tour.click("new-event");
    tour.wait("schedule-meeting");
    tour.shot("new");
    tour.click("schedule-meeting");
    assert!(led(tour).contains("#/calendar?create=meeting"));
    drop(made);
    tour.scroll("overview", -3000.);
    tour.wait_gone(&format!("next {title}"));
}

#[test]
#[ignore = "needs a workspace to walk through"]
fn files_light_in_chinese() {
    files(LIGHT);
}
#[test]
#[ignore = "needs a workspace to walk through"]
fn files_dark_in_english() {
    files(DARK);
}
fn files(look: (&str, Language)) {
    let Some(mut tour) = open("workbench-files", look) else {
        return;
    };
    let tour = &mut tour;
    let name = format!("{}.txt", own("file"));
    let path = std::env::temp_dir().join(&name);
    fs::write(&path, "From the walk through the workbench.\n").expect("a file to carry");
    tour.click("new-file");
    tour.wait("upload");
    tour.shot("new");
    tour.answer([path.clone()]);
    tour.click("upload");
    let sent = led(tour);
    let _ = fs::remove_file(path);
    tour.click("new-file");
    tour.click("new-doc");
    let written = led(tour);
    let ids: Vec<_> = [&sent, &written]
        .iter()
        .map(|link| link.rsplit("/file/").next().unwrap_or_default().to_owned())
        .collect();
    assert!(ids.iter().all(|id| id.len() == 36), "{ids:?}");
    tour.pass(Duration::from_millis(2600));
    tour.click("created");
    tour.wait(&format!("created {name}"));
    tour.shot("created");
    tour.keys("escape");
    let api = api(tour);
    for id in ids {
        api.call_value("drive.file.trash", &serde_json::json!({ "id": id }))
            .expect("the file to go");
    }
}
