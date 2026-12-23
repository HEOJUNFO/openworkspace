//! What another app tells a person, as a stream beside the conversations. The walk reads what it finds there, so it is
//! only made where nobody else needs it unread.

use crate::{Sample, ask, open, tours};
use ows_ui::{Language, tour::Tour};
use serde_json::json;
use std::time::Duration;

tours!(feeds);

/// What is told about a task, by its name on the screen: the workspace writes the sentence in the person's language.
fn notice(tour: &Tour, title: &str) -> Option<String> {
    let mut names = tour.names().into_iter();
    names.find(|name| name.starts_with("notice ") && name.contains(title))
}
fn told(tour: &mut Tour, title: &str) -> String {
    for _ in 0..100 {
        if let Some(notice) = notice(tour, title) {
            return notice;
        }
        tour.pass(Duration::from_millis(100));
    }
    panic!("{title} is not told; there are {:?}", tour.names());
}

fn feeds(look: &str, language: Language, mark: &str) {
    if std::env::var("OWS_TOUR_FREE").is_err() {
        return;
    }
    let Some(sample) = Sample::new(mark) else {
        return;
    };
    let board = json!({ "conversation": sample.room });
    let list = ask(&sample.other, "chat.todos.board", board)["list"].clone();
    let give = |title: &str| {
        let title = format!("{title} {}", sample.name);
        let input = json!({ "title": title, "list": list });
        let made = ask(&sample.other, "todos.item.create", input);
        let assign = json!({ "item": made["id"], "to": sample.ada });
        ask(&sample.other, "todos.item.assign", assign);
        title
    };
    let unread = || {
        let input = json!({ "sources": [{ "app": "todos" }], "unread": true });
        let told = ask(&sample.me, "notifications.notification.list", input);
        told["notifications"].as_array().unwrap().len()
    };
    let chairs = give("Count the chairs");

    let mut tour = open("chat-feeds", look, language).unwrap();
    tour.wait("feed tasks");
    tour.shot("list");
    tour.click("feed tasks");
    told(&mut tour, &chairs);
    // What is in sight for a moment is read.
    tour.until("everything to be read", |_| (unread() == 0).then_some(()));
    tour.shot("stream");

    // More arrives while one looks on, and is marked unread again.
    let tables = give("Carry the tables");
    let line = told(&mut tour, &tables);
    tour.until("the new one to be read", |_| (unread() == 0).then_some(()));
    let title = line.trim_start_matches("notice ").to_owned();
    tour.click(&format!("mark {title}"));
    tour.until("one to be unread again", |_| (unread() == 1).then_some(()));
    tour.click("feed-unread");
    tour.wait(&line);
    assert_eq!(notice(&tour, &chairs), None, "what is read is left out");
    tour.pass(Duration::from_millis(900));
    tour.shot("unread");
    assert_eq!(unread(), 1, "only what is opened is read here");

    // It leads to what it is about, and is read then.
    tour.click(&line);
    tour.until("it to be read", |_| (unread() == 0).then_some(()));
    tour.shot("caught-up");
}
