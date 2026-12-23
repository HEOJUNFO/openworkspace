//! Automatic forwarding from one space to another: made with a look at what arrives, paused, resumed and removed.

use crate::{Sample, ask, open, tours};
use ows_ui::Language;
use serde_json::{Value, json};
use std::time::Duration;

tours!(forwarding);

fn forwarding(look: &str, language: Language, mark: &str) {
    let Some(sample) = Sample::new(mark) else {
        return;
    };
    let hall = format!("Hall of {}", sample.name);
    let made = json!({ "kind": "space", "name": hall, "people": [] });
    let made = ask(&sample.me, "chat.conversation.create", made);
    let there = made["id"].as_str().unwrap().to_owned();
    let arrived = || -> Vec<Value> {
        let input = json!({ "conversation": there });
        let list = ask(&sample.me, "chat.message.list", input);
        list["messages"].as_array().cloned().unwrap_or_default()
    };
    sample.say(&sample.other, "The hall opens at eight");
    let mut tour = open("chat-forwarding", look, language).unwrap();
    let room = format!("room {}", sample.name);
    tour.wait(&room);
    tour.click(&room);
    tour.wait("message The hall opens at eight");
    tour.click("room-title");
    tour.wait("forwarding");
    tour.click("forwarding");
    tour.wait("find-chat");
    tour.pass(Duration::from_millis(500));
    tour.click("find-chat");
    tour.write(&hall);
    let found = format!("found {hall}");
    tour.wait(&found);
    tour.click(&found);
    tour.wait("rule-preview");
    tour.click("example The hall opens at eight");
    tour.wait("rule-preview");
    tour.pass(Duration::from_millis(500));
    tour.shot("example");
    tour.click("rule-enable");
    let rule = format!("rule {hall}");
    tour.wait(&rule);
    tour.wait("rule-pause");
    tour.shot("rule");
    tour.keys("escape");
    tour.wait_gone("rule-pause");
    tour.wait("rules-out");
    tour.shot("told");

    // What is posted now goes on by itself; while it is paused it does not.
    sample.say(&sample.other, "Bring your own cups");
    tour.until("the forwarded message", |_| {
        let all = arrived();
        all.iter()
            .any(|one| one["text"] == "Bring your own cups")
            .then_some(())
    });
    tour.click("rules-out");
    tour.wait("rule-pause");
    tour.click("rule-pause");
    tour.wait("rule-resume");
    tour.pass(Duration::from_millis(400));
    tour.shot("paused");
    tour.click("rule-resume");
    tour.wait("rule-pause");
    tour.click("rule-remove");
    tour.wait("rule-gone");
    tour.shot("remove");
    tour.click("rule-gone");
    tour.wait_gone(&rule);
    tour.keys("escape");
    tour.wait_gone("rules-out");
    let rules = json!({ "conversation": sample.room });
    let rules = ask(&sample.me, "chat.forwardrule.list", rules);
    assert_eq!(rules["rules"], json!([]));
}
