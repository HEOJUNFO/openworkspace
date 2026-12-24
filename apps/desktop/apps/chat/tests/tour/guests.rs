//! Guests of the organization: they are labeled, a space has to allow them, and what they may read of what was said
//! before is a rule of its own. A direct conversation stays for good, so this is walked through only where
//! `OWS_TOUR_FREE` says that the workspace is there for nothing else, with a guest named Gus in it.

use crate::{Sample, ask, open, tours};
use ows_ui::Language;
use serde_json::json;
use std::time::Duration;

tours!(guests);

fn guests(look: &str, language: Language, mark: &str) {
    if std::env::var("OWS_TOUR_FREE").is_err() {
        return;
    }
    let Some(sample) = Sample::new(mark) else {
        return;
    };
    let mut tour = open("chat-guests", look, language).unwrap();

    // Writing to one: the dialog says that they are from outside.
    tour.wait("new-chat");
    tour.click("new-chat");
    tour.wait("new conversation");
    tour.click("new conversation");
    tour.wait("people");
    tour.pass(Duration::from_millis(400));
    tour.click("people");
    tour.write("Gus");
    tour.wait("found Gus Guest");
    tour.click("found Gus Guest");
    tour.wait("note");
    tour.pass(Duration::from_millis(400));
    tour.shot("new");
    tour.click("confirm");
    tour.wait_gone("confirm");
    tour.wait("field");
    tour.pass(Duration::from_millis(400));
    tour.shot("direct");

    // A space takes them once it is made for them.
    tour.click("new-chat");
    tour.wait("new space");
    tour.click("new space");
    tour.wait("space-name");
    let made = format!("{} out", sample.name);
    tour.click("space-name");
    tour.write(&made);
    tour.click("people");
    tour.write("Gus");
    tour.wait("found Gus Guest");
    tour.click("found Gus Guest");
    tour.wait("note");
    tour.pass(Duration::from_millis(400));
    tour.shot("closed-space");
    tour.click("space-guests");
    tour.wait_gone("space-open");
    tour.shot("open-space");
    tour.click("confirm");
    tour.wait(&format!("room {made}"));
    tour.wait("field");
    let room = tour.until("the space on the server", |_| {
        let list = ask(&sample.me, "chat.conversation.list", json!({}));
        let list = list.as_array().cloned().unwrap_or_default();
        list.into_iter().find(|room| room["name"] == made.as_str())
    });
    assert_eq!(room["allowsGuests"], true, "{room}");
    assert_eq!(room["people"].as_array().map(Vec::len), Some(2), "{room}");

    // Where something was said, members and guests are asked about by their own rules.
    let about = |more: serde_json::Value| {
        let mut input = json!({ "conversation": room["id"] });
        let given = more.as_object().unwrap().clone();
        input.as_object_mut().unwrap().extend(given);
        input
    };
    let said = about(json!({ "text": "Before anyone else came" }));
    ask(&sample.me, "chat.message.send", said);
    ask(
        &sample.me,
        "chat.member.remove",
        about(json!({ "user": "gus" })),
    );
    tour.wait("told removed");
    tour.click("tool-members");
    tour.wait("panel-add-people");
    tour.click("panel-add-people");
    tour.wait("people");
    tour.click("people");
    tour.write("Bob");
    tour.wait("found Bob Kahn");
    tour.click("found Bob Kahn");
    tour.wait("history");
    tour.click("people");
    tour.write("Gus");
    tour.wait("found Gus Guest");
    tour.click("found Gus Guest");
    tour.wait("guest-history");
    tour.wait_gone("history");
    tour.pass(Duration::from_millis(400));
    tour.shot("history");
    tour.click("confirm");
    tour.until("both in the space", |_| {
        let input = about(json!({}));
        let room = ask(&sample.me, "chat.conversation.get", input);
        (room["people"].as_array().map(Vec::len) == Some(3)).then_some(())
    });
    tour.wait("told added");
    tour.pass(Duration::from_millis(400));
    tour.shot("added");
}
