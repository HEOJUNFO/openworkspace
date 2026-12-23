//! What is kept of a conversation: its board, what one starred, what is to be done, and where a message came from.

use crate::{Sample, ask, open, tours};
use ows_ui::Language;
use serde_json::json;
use std::time::Duration;

tours!(kept);

fn kept(look: &str, language: Language, mark: &str) {
    let Some(sample) = Sample::new(mark) else {
        return;
    };
    let map = sample.say(&sample.other, "The map of the campus");
    let input = json!({ "conversation": sample.room, "message": map["id"] });
    ask(&sample.other, "chat.message.pin", input);
    let mut tour = open("chat-kept", look, language).unwrap();
    let room = format!("room {}", sample.name);
    tour.wait(&room);
    tour.click(&room);
    tour.wait("message The map of the campus");

    // It is forwarded with a word, here into the same conversation.
    tour.right_click("message The map of the campus");
    tour.wait("act forward");
    tour.click("act forward");
    let found = format!("found {}", sample.name);
    tour.pass(Duration::from_millis(500));
    tour.write(&sample.name);
    tour.wait(&found);
    tour.click(&found);
    tour.wait(&format!("to {}", sample.name));
    tour.click("forward-note");
    tour.write("For Sunday");
    tour.click("forward-next");
    tour.wait(&format!("destination {}", sample.name));
    tour.click("forward-next");
    tour.wait("forward sent");
    tour.shot("forwarded");
    tour.click("forward-close");
    tour.wait_gone("forward-close");
    tour.pass(Duration::from_millis(400));
    tour.wait("forwarded");

    // The board takes a link, which is posted and pinned, and lets go of what was pinned.
    tour.click("tool-board");
    tour.wait("pin The map of the campus");
    tour.click("board-link");
    tour.write("https://example.invalid/packing-list");
    tour.click("board-post");
    let link = "pin https://example.invalid/packing-list";
    tour.wait(link);
    tour.shot("board");
    tour.click("unpin The map of the campus");
    tour.wait_gone("pin The map of the campus");
    tour.click("close-panel");
    tour.wait_gone("panel");

    // From where a message was forwarded, one goes back to the original.
    tour.click("open-original");
    tour.pass(Duration::from_millis(600));
    tour.shot("original");

    // A star, and taking it off among the starred ones.
    tour.right_click("message https://example.invalid/packing-list");
    tour.wait("act star");
    tour.click("act star");
    tour.click("go star");
    let starred = "unstar https://example.invalid/packing-list";
    tour.wait(starred);
    tour.shot("starred");
    tour.click(starred);
    tour.wait_gone(starred);

    // Something to do, from the field.
    tour.click(&room);
    tour.wait("composer");
    tour.click("add");
    tour.wait("add-task");
    tour.click("add-task");
    tour.wait("task-title");
    tour.pass(Duration::from_millis(400));
    tour.click("task-title");
    tour.write("Print the packing list");
    tour.shot("new-task");
    tour.click("confirm");
    tour.wait_gone("task-title");
    tour.pass(Duration::from_millis(400));
    tour.click("tool-tasks");
    tour.wait("task Print the packing list");
    tour.shot("tasks");
}
