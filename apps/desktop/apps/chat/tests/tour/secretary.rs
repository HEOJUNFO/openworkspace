//! One's own secretary, asked in a conversation: what it prepares is seen by nobody else until it is sent.
//!
//! It needs a workspace with the assistant, where a model answers `When do we sail` and `Thank them`.

use crate::{Sample, ask, open, tours};
use ows_ui::{Language, tour::Tour};
use serde_json::json;
use std::time::Duration;

tours!(secretary);

fn secretary(look: &str, language: Language, mark: &str) {
    let Some(sample) = Sample::new(mark) else {
        return;
    };
    let own = sample.me.call_value("copilot.agent.get", &json!({}));
    let own = own.unwrap_or_default();
    let (Some(name), Some(own_id)) = (own["name"].as_str(), own["id"].as_str()) else {
        return;
    };
    let allow = json!({ "conversation": sample.room, "settings": { "personalSecretaries": true } });
    ask(&sample.me, "chat.conversation.update", allow);
    let mut tour = open("chat-secretary", look, language).unwrap();
    let room = format!("room {}", sample.name);
    tour.wait(&room);
    tour.click(&room);
    let says = |tour: &mut Tour, words: &str| {
        tour.click("field");
        tour.write(&format!("@{}", &name[..3]));
        tour.wait(&format!("offer {name}"));
        tour.keys("enter");
        tour.write(words);
        tour.keys("enter");
        tour.wait("draft-review");
        tour.pass(Duration::from_millis(500));
    };

    // Only the person who asked sees what was prepared.
    says(&mut tour, "When do we sail");
    tour.wait("secretary-received");
    tour.shot("draft");
    let list = json!({ "conversation": sample.room });
    let seen = ask(&sample.other, "chat.message.list", list);
    assert!(!seen.to_string().contains("Thursday"), "{seen}");
    tour.click("draft-send");
    tour.wait("message We sail on Thursday at 14:00.");
    tour.wait_gone("draft-review");
    // It goes out in the name of the secretary, who says whose it is.
    assert_eq!(sample.last()["sender"]["id"], own_id);
    tour.shot("sent");

    // A poll that was prepared waits, wherever one goes meanwhile.
    says(
        &mut tour,
        "Create a poll: \"Which day?\" options: Tuesday, Thursday",
    );
    tour.shot("poll-draft");
    for number in 1..=14 {
        sample.say(&sample.other, &format!("Another thing, number {number}"));
    }
    tour.wait("message Another thing, number 14");
    tour.wait("draft-waits");
    tour.shot("waits");
    tour.click("go home");
    tour.wait(&format!("draft-in {}", sample.name));
    tour.shot("marked");
    tour.click(&format!("draft-in {}", sample.name));
    tour.wait("draft-review");
    tour.pass(Duration::from_millis(500));
    tour.click("draft-send");
    tour.wait("poll Which day?");
    tour.pass(Duration::from_millis(500));
    tour.shot("poll");

    // What one does not like is discarded, and nobody hears of it.
    says(&mut tour, "Thank them");
    tour.click("draft-discard");
    tour.wait_gone("draft-review");
    assert_ne!(sample.last()["text"], "Thank you all for coming.");
}
