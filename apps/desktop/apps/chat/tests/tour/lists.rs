//! Everything that happened, the mentions, the stars, the threads and the search.

use crate::{Sample, ask, open, tours};
use ows_ui::Language;
use serde_json::{Value, json};

tours!(lists);

fn lists(look: &str, language: Language, mark: &str) {
    let Some(sample) = Sample::new(mark) else {
        return;
    };
    let first = sample.say(&sample.other, "The *violet* folder is on your desk");
    let session: Value = sample.me.get("/workspace-api/session").unwrap();
    let workspace = &session["principal"]["workspace"]["id"];
    let input = json!({
        "conversation": sample.room, "text": "@Ada Lovelace please read it",
        "mentions": [{ "ref": {
            "kind": "person", "id": sample.ada,
            "resource": { "workspace": workspace, "type": "chat.conversation", "id": sample.room },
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
    tour.click("only-threads");
    tour.wait(&format!("home-thread {}", sample.name));
    tour.wait_gone(&format!("home {}", sample.name));
    tour.shot("threads");
    tour.click("only-threads");
    tour.wait(&format!("home {}", sample.name));
    tour.click("only-unread");
    tour.wait(&format!("home {}", sample.name));
    tour.click("go star");
    tour.wait("found The violet folder is on your desk");
    tour.shot("starred");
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

    // A mention counts only after the time the organization gives it to be changed.
    tour.click("go alternate_email");
    tour.wait("found @Ada Lovelace please read it");
    tour.shot("mentions");
    // It was read as the conversation was open.
    tour.click("mentions-unread");
    tour.wait_gone("found @Ada Lovelace please read it");
    tour.click("mentions-all");
    tour.wait("found @Ada Lovelace please read it");

    // The threads that are open unfold below their conversation.
    let unfold = format!("unfold {}", sample.name);
    tour.click(&unfold);
    tour.wait("branch The violet folder is on your desk");
    tour.pass(std::time::Duration::from_millis(400));
    tour.shot("branches");
    tour.click("branch The violet folder is on your desk");
    tour.wait("thread");
    tour.click(&unfold);
    tour.wait_gone("branch The violet folder is on your desk");

    // The settings, and conversations beside the list of Home.
    tour.click("chat-settings");
    tour.wait("setting-split");
    tour.pass(std::time::Duration::from_millis(400));
    tour.shot("settings");
    let receipts = || ask(&sample.me, "chat.preference.update", json!({}))["readReceipts"].clone();
    let before = receipts();
    for _ in ["the other way", "and back"] {
        let was = receipts();
        tour.click("setting-receipts");
        tour.until("the choice about receipts", |_| {
            (receipts() != was).then_some(())
        });
    }
    assert_eq!(receipts(), before);
    tour.click("setting-split");
    tour.keys("escape");
    tour.wait_gone("setting-split");
    tour.click("go home");
    tour.click("only-unread");
    tour.click(&format!("home {}", sample.name));
    tour.wait("home-list");
    tour.wait("timeline");
    tour.pass(std::time::Duration::from_millis(500));
    tour.shot("split");
}
