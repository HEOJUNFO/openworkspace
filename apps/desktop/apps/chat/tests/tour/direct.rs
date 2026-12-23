//! Writing to one person. A direct conversation stays for good, so this is walked through only where
//! `OWS_TOUR_FREE` says that the workspace is there for nothing else.

use crate::{Sample, ask, open, tours};
use ows_ui::Language;
use serde_json::json;
use std::time::Duration;

tours!(direct);

fn direct(look: &str, language: Language, mark: &str) {
    if std::env::var("OWS_TOUR_FREE").is_err() {
        return;
    }
    let Some(sample) = Sample::new(mark) else {
        return;
    };
    let mut tour = open("chat-direct", look, language).unwrap();

    // Someone is found, and written to.
    tour.wait("new-chat");
    tour.click("new-chat");
    tour.wait("find someone");
    tour.click("find someone");
    tour.wait("find-chat");
    tour.pass(Duration::from_millis(400));
    tour.write("Grace");
    tour.wait("found Grace Hopper");
    tour.shot("new");
    tour.click("found Grace Hopper");
    tour.wait("field");
    let list = ask(&sample.me, "chat.conversation.list", json!({}));
    let list = list.as_array().cloned().unwrap_or_default();
    let ours = |room: &serde_json::Value| {
        let people = room["people"].as_array().cloned().unwrap_or_default();
        room["kind"] == "direct" && people.iter().any(|person| person["id"] == sample.grace)
    };
    let room = list.into_iter().find(ours).expect("a direct conversation");
    let room = room["id"].as_str().unwrap().to_owned();
    let words = format!("Lunch at one? {mark}");
    // Whoever was found can be written to at once.
    tour.pass(Duration::from_millis(400));
    tour.write(&words);
    tour.keys("enter");
    tour.wait(&format!("message {words}"));
    tour.wait("not-read");

    // It is told once it was read.
    let last = || {
        let input = json!({ "conversation": room });
        let list = ask(&sample.me, "chat.message.list", input);
        let messages = list["messages"].as_array().cloned().unwrap_or_default();
        messages.last().cloned().unwrap_or_default()
    };
    let sent = tour.until("the message on the server", |_| {
        Some(last()).filter(|last| last["text"] == words.as_str())
    });
    let input = json!({ "conversation": room, "message": sent["id"] });
    ask(&sample.other, "chat.read.mark", input);
    tour.wait("read");
    tour.shot("read");

    // Taken back, it can be written anew.
    let wrong = format!("Bring the kyes {mark}");
    tour.click("field");
    tour.write(&wrong);
    tour.keys("enter");
    let wrong = format!("message {wrong}");
    tour.wait(&wrong);
    tour.pass(Duration::from_millis(600));
    tour.right_click(&wrong);
    tour.wait("act remove");
    tour.click("act remove");
    tour.wait("write-again");
    tour.shot("recalled");
    tour.click("write-again");
    tour.pass(Duration::from_millis(300));
    tour.write(" (keys)");
    tour.keys("enter");
    tour.wait(&format!("{wrong} (keys)"));

    // Blocked, nobody writes; and allowed again.
    tour.click("room-title");
    tour.wait("block");
    tour.shot("menu");
    tour.click("block");
    tour.wait("confirm");
    tour.pass(Duration::from_millis(400));
    tour.shot("block");
    tour.click("confirm");
    tour.wait("unblock-here");
    tour.shot("blocked");
    tour.click("unblock-here");
    tour.wait("field");

    // And a note to oneself.
    tour.click("new-chat");
    tour.wait("find someone");
    tour.click("find someone");
    tour.wait("find-chat");
    tour.pass(Duration::from_millis(400));
    tour.write("Ada");
    tour.wait("found Ada Lovelace");
    tour.click("found Ada Lovelace");
    tour.wait("field");
    tour.wait_gone("call");
    let note = format!("Buy tea {mark}");
    tour.pass(Duration::from_millis(400));
    tour.write(&note);
    tour.keys("enter");
    tour.wait(&format!("message {note}"));
    tour.pass(Duration::from_millis(400));
    tour.shot("self");
}
