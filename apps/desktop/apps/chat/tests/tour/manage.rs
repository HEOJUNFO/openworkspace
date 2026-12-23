//! A conversation as a whole: its people, its settings, and what stands beside it.

use crate::{Sample, ask, files, open, tours};
use ows_ui::Language;
use serde_json::json;

tours!(manage);

fn manage(look: &str, language: Language, mark: &str) {
    let Some(sample) = Sample::new(mark) else {
        return;
    };
    let room = || {
        ask(
            &sample.me,
            "chat.conversation.get",
            json!({ "conversation": sample.room }),
        )
    };
    let pinned = sample.say(&sample.other, "The *address* is Pier 4");
    let input = json!({ "conversation": sample.room, "message": pinned["id"] });
    ask(&sample.me, "chat.message.pin", input);
    let input =
        json!({ "conversation": sample.room, "thread": pinned["id"], "text": "Second door" });
    ask(&sample.other, "chat.message.send", input);
    let mut tour = open("chat-manage", look, language).unwrap();
    let name = format!("room {}", sample.name);
    tour.wait(&name);
    tour.click(&name);
    tour.wait("message The address is Pier 4");

    // Everything that opens beside the conversation.
    tour.click("tool-board");
    tour.wait("pin The address is Pier 4");
    tour.shot("board");
    tour.click("tool-threads");
    tour.wait("found The address is Pier 4");
    tour.shot("threads");
    tour.click("tool-files");
    tour.wait("panel");
    tour.click("tool-members");
    tour.wait("member-menu Grace Hopper");
    tour.shot("members");

    let long = format!("{} for everyone who loads the van on Sunday", sample.name);
    let input = json!({ "conversation": sample.room, "name": long });
    ask(&sample.me, "chat.conversation.update", input);
    tour.wait(&format!("room {long}"));
    tour.shot("long");

    // In a smaller window the name gives way to the buttons, and in the smallest one the pane takes the whole place.
    tour.resize(1040., 700.);
    tour.wait("room-tools");
    tour.shot("smaller");
    tour.resize(860., 560.);
    tour.wait("panel");
    tour.wait_gone("room-title");
    tour.shot("smallest");
    tour.click("close-panel");
    tour.wait("room-title");
    tour.shot("smallest-room");
    tour.click("tool-members");
    tour.wait("panel");
    tour.resize(1040., 700.);
    tour.wait("room-tools");
    tour.click("room-tools");
    tour.wait("tool-board");
    tour.shot("room-tools");
    tour.click("tool-board");
    tour.wait("pin The address is Pier 4");
    tour.resize(1280., 800.);
    tour.wait("room-title");
    tour.click("tool-members");
    tour.wait("member-menu Grace Hopper");
    tour.wait("room-title");

    // Someone manages the space, and someone else comes in.
    tour.click("member-menu Grace Hopper");
    tour.wait("member manager");
    tour.shot("member-menu");
    tour.click("member manager");
    let role = |id: &str| {
        let members = ask(
            &sample.me,
            "chat.member.list",
            json!({ "conversation": sample.room }),
        );
        let members = members.as_array().cloned().unwrap_or_default();
        let member = members.into_iter().find(|member| member["id"] == id);
        member.map(|member| member["role"].clone())
    };
    tour.until("the role on the server", |_| {
        (role(&sample.grace)? == "manager").then_some(())
    });
    tour.click("panel-add-people");
    tour.wait("people");
    // A dialog slides into its place.
    tour.pass(std::time::Duration::from_millis(400));
    tour.click("people");
    tour.write("Priya");
    tour.wait("found Priya Nair \u{b7} Demo");
    tour.click("found Priya Nair \u{b7} Demo");
    tour.shot("add-people");
    tour.click("confirm");
    tour.wait("member-menu Priya Nair \u{b7} Demo");
    tour.click("member-menu Priya Nair \u{b7} Demo");
    tour.wait("member remove");
    tour.click("member remove");
    tour.wait_gone("member-menu Priya Nair \u{b7} Demo");
    tour.click("close-panel");
    tour.wait_gone("panel");

    // Its name and its rules.
    tour.click("room-title");
    tour.wait("room-settings");
    tour.shot("head-menu");
    tour.click("room-settings");
    tour.wait("space-name");
    tour.pass(std::time::Duration::from_millis(400));
    tour.click("space-about");
    tour.write("Where we load the van");
    tour.click("keep-history");
    tour.shot("room-settings");
    tour.click("confirm");
    tour.wait_gone("space-name");
    tour.until("the description on the server", |_| {
        let room = room();
        let told = room["description"] == "Where we load the van";
        (told && room["historyEnabled"] == false).then_some(())
    });

    // A picture for it.
    tour.answer([files(mark)[2].clone()]);
    tour.click("room-title");
    tour.wait("cover");
    tour.click("cover");
    tour.until("the picture on the server", |_| {
        (!room()["avatarUrl"].is_null()).then_some(())
    });
    tour.pass(std::time::Duration::from_millis(500));
    tour.shot("changed");

    // A task on the board of the space.
    tour.click("tool-tasks");
    tour.wait("add-task");
    tour.click("add-task");
    tour.wait("task-title");
    tour.click("task-title");
    tour.write("Rent the van");
    tour.shot("new-task");
    tour.click("confirm");
    tour.wait("task Rent the van");
    tour.click("check Rent the van");
    tour.wait("show-done");
    tour.shot("tasks");
    tour.click("show-done");
    tour.wait("task Rent the van");

    // And the way out: only the one who is left can close the door.
    tour.click("room-title");
    tour.wait("leave");
    tour.click("leave");
    tour.wait("confirm");
    tour.shot("leave");
    tour.keys("escape");
    tour.wait_gone("confirm");
}
