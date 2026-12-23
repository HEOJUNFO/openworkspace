//! Everything that happened, the mentions, the stars, the threads and the search.

use crate::{Sample, ask, open, tours};
use ows_ui::Language;
use serde_json::json;

tours!(lists);

fn lists(look: &str, language: Language, mark: &str) {
    let Some(sample) = Sample::new(mark) else {
        return;
    };
    let first = sample.say(&sample.other, "The *violet* folder is on your desk");
    let input = json!({
        "conversation": sample.room, "text": "@Ada Lovelace please read it",
        "mentions": [{ "ref": {
            "kind": "person", "id": sample.ada,
            "resource": { "workspace": "", "type": "chat.conversation", "id": sample.room },
        }, "start": 0, "length": 13 }],
    });
    ask(&sample.other, "chat.message.send", input);
    let input = json!({ "conversation": sample.room, "message": first["id"] });
    ask(&sample.me, "chat.message.star", input);
    let input =
        json!({ "conversation": sample.room, "thread": first["id"], "text": "Violet, not blue" });
    ask(&sample.other, "chat.message.send", input);

    let mut tour = open("chat-lists", look, language).unwrap();
    tour.wait("go home");
    tour.wait(&format!("home {}", sample.name));
    tour.shot("home");
    tour.click("only-unread");
    tour.wait(&format!("home {}", sample.name));
    tour.click("go alternate_email");
    tour.wait("found @Ada Lovelace please read it");
    tour.shot("mentions");
    tour.click("go star");
    tour.wait("found The violet folder is on your desk");
    tour.shot("starred");
    tour.click("go forum");
    tour.wait("found The violet folder is on your desk");
    tour.shot("threads");
    tour.click("go search");
    tour.wait("find-words");
    tour.write("violet");
    tour.keys("enter");
    tour.wait("found The violet folder is on your desk");
    tour.shot("search");
    tour.click("found The violet folder is on your desk");
    tour.wait("timeline");
    tour.wait("message The violet folder is on your desk");
    tour.pass(std::time::Duration::from_millis(500));
    tour.shot("jumped");

    // The settings, and conversations beside the list of Home.
    tour.click("chat-settings");
    tour.wait("setting-split");
    tour.shot("settings");
    tour.click("setting-split");
    tour.keys("escape");
    tour.wait_gone("setting-split");
    tour.click("go home");
    tour.click(&format!("home {}", sample.name));
    tour.wait("home-list");
    tour.wait("timeline");
    tour.pass(std::time::Duration::from_millis(500));
    tour.shot("split");
}
