//! Messages that do not stay: written, read, gone. Walked through where the organization allows them and nothing else
//! uses the workspace, since an ephemeral conversation leaves a trace in both lists.

use crate::{Sample, ask, open, tours};
use ows_ui::Language;
use serde_json::{Value, json};
use std::time::Duration;

tours!(vanish);

fn vanish(look: &str, language: Language, mark: &str) {
    if std::env::var("OWS_TOUR_FREE").is_err() {
        return;
    }
    let Some(sample) = Sample::new(mark) else {
        return;
    };
    let status = ask(&sample.me, "chat.status.get", json!({}));
    if status["ephemeral"]["enabled"] != true {
        eprintln!("this organization has no ephemeral chats");
        return;
    }
    let mut tour = open("chat-vanish", look, language).unwrap();
    tour.wait("new-chat");
    tour.pass(Duration::from_secs(1));
    tour.click("new-chat");
    tour.wait("new ephemeral");
    tour.click("new ephemeral");
    tour.wait("people");
    tour.pass(Duration::from_millis(400));
    tour.click("people");
    tour.write("Grace");
    tour.wait("found Grace Hopper");
    tour.click("found Grace Hopper");
    tour.click("read-seconds");
    tour.keys("secondary-a");
    tour.write("8");
    tour.shot("new");
    tour.click("confirm");
    tour.wait("banner-timers");
    tour.wait("field");

    let rooms = ask(
        &sample.me,
        "chat.conversation.list",
        json!({ "kind": "ephemeral" }),
    );
    let rooms = rooms.as_array().cloned().unwrap_or_default();
    let open_now = |room: &Value| room["ephemeral"]["endedAt"].is_null();
    let room = rooms
        .into_iter()
        .find(open_now)
        .expect("the new conversation");
    let room = room["id"].as_str().unwrap().to_owned();
    let input = || json!({ "conversation": room });
    let state = || ask(&sample.me, "chat.conversation.get", input())["ephemeral"].clone();
    assert_eq!(state()["readSeconds"], 8);

    // Read by the other, it goes on both sides.
    tour.pass(Duration::from_millis(400));
    tour.write("The code is on the fridge");
    tour.keys("enter");
    let mine = "message The code is on the fridge";
    tour.wait(mine);
    let list = ask(&sample.other, "chat.message.list", input());
    let texts = list["messages"].as_array().cloned().unwrap_or_default();
    let sent = texts.last().cloned().unwrap_or_default();
    let seen = json!({ "conversation": room, "messages": [sent["id"]] });
    ask(&sample.other, "chat.ephemeral.display", seen);
    tour.pass(Duration::from_secs(2));
    tour.shot("read");
    tour.wait_gone(mine);

    // What the other writes ends once it was in sight here.
    let answer = json!({ "conversation": room, "text": "Found it" });
    ask(&sample.other, "chat.message.send", answer);
    tour.wait("message Found it");
    tour.pass(Duration::from_secs(1));
    tour.shot("answer");
    tour.wait_gone("message Found it");

    // Whoever began it sets the times, and either one ends it.
    tour.click("timers");
    tour.wait("read-seconds");
    tour.pass(Duration::from_millis(400));
    tour.click("read-seconds");
    tour.keys("secondary-a");
    tour.write("60");
    tour.shot("timers");
    tour.click("confirm");
    tour.until("the new time", |_| {
        (state()["readSeconds"] == 60).then_some(())
    });
    tour.wait_gone("read-seconds");
    tour.click("end-chat");
    tour.wait("confirm");
    tour.pass(Duration::from_millis(400));
    tour.shot("end");
    tour.click("confirm");
    tour.until("the end", |_| (!state()["endedAt"].is_null()).then_some(()));
    tour.wait("no-field");
    tour.shot("ended");
}
