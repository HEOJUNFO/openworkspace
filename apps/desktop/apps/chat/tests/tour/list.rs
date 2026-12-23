//! The list of conversations: beginning them, finding them, and keeping them in order.

use crate::{Sample, ask, open, tours};
use ows_ui::{Language, tour::Tour};
use serde_json::{Value, json};

tours!(list);

/// Finds a conversation of Ada's by its name.
fn named(sample: &Sample, name: &str) -> Option<Value> {
    let rooms = ask(&sample.me, "chat.conversation.list", json!({}));
    let mut rooms = rooms.as_array()?.iter();
    rooms.find(|room| room["name"] == name).cloned()
}
/// Takes an entry of the menu of a conversation.
fn choose(tour: &mut Tour, room: &str, entry: &str) {
    tour.right_click(room);
    tour.wait(entry);
    tour.click(entry);
    tour.wait_gone(entry);
}

/// Draws a section smaller until one of its two conversations is folded away, and shows it again.
fn height(tour: &mut Tour, section: &str, name: &str) {
    let edge = format!("height {section}");
    tour.take_up(&edge);
    tour.carry_by(0., -32.);
    tour.let_go();
    let more = format!("more-rows {section}");
    tour.wait(&more);
    tour.shot("fewer");
    tour.click(&more);
    tour.wait_gone(&edge);
    tour.click(&more);
    tour.wait(&edge);
    tour.hover(&format!("section {name}"));
    tour.click(&format!("section-menu {name}"));
    tour.wait("usual rows");
    tour.click("usual rows");
    tour.wait_gone(&more);
}

fn list(look: &str, language: Language, mark: &str) {
    let Some(sample) = Sample::new(mark) else {
        return;
    };
    let now = |field: &str| named(&sample, &sample.name).unwrap()[field].clone();
    sample.say(&sample.other, "Shall we meet at noon?");
    let mut tour = open("chat-list", look, language).unwrap();
    let room = format!("room {}", sample.name);
    tour.wait(&room);

    // A space of one's own, from the menu that begins something.
    tour.click("new-chat");
    tour.wait("new space");
    tour.shot("begin");
    tour.click("new space");
    tour.wait("space-name");
    let made = format!("{} two", sample.name);
    tour.click("space-name");
    tour.write(&made);
    tour.click("people");
    tour.write("Grace");
    tour.wait("found Grace Hopper");
    tour.click("found Grace Hopper");
    tour.shot("new-space");
    tour.click("confirm");
    tour.wait_gone("space-name");
    let second = format!("room {made}");
    tour.wait(&second);
    let room_two = tour.until("the space on the server", |_| named(&sample, &made));
    assert_eq!(
        room_two["people"].as_array().map(Vec::len),
        Some(2),
        "{room_two}"
    );

    // Pinned, muted, given another level, and unread again.
    choose(&mut tour, &room, "pin");
    tour.until("the pin on the server", |_| {
        (!now("pinnedAt").is_null()).then_some(())
    });
    choose(&mut tour, &room, "ignore");
    tour.until("the mute on the server", |_| {
        (now("muted") == true).then_some(())
    });
    choose(&mut tour, &room, "heed");
    tour.until("the end of the mute", |_| {
        (now("muted") != true).then_some(())
    });
    choose(&mut tour, &room, "notify");
    tour.wait("notify none");
    tour.shot("notify");
    tour.click("notify none");
    tour.until("the level on the server", |_| {
        (now("notify") == "none").then_some(())
    });
    choose(&mut tour, &room, "pause");
    tour.wait("pause 60");
    tour.shot("pause");
    tour.click("pause 60");
    tour.until("the pause on the server", |_| {
        (!now("conversationPausedUntil").is_null()).then_some(())
    });
    choose(&mut tour, &room, "read");
    tour.until("nothing to be unread", |_| {
        (now("unread") == 0).then_some(())
    });
    choose(&mut tour, &room, "unread");
    tour.until("it to be unread", |_| (now("unread") != 0).then_some(()));

    // A section of its own, with the conversation in it.
    tour.click("new-chat");
    tour.wait("new section");
    tour.click("new section");
    tour.wait("section-name");
    let section = format!("Section {}", sample.name);
    tour.write(&section);
    tour.keys("enter");
    tour.wait_gone("section-name");
    let head = format!("section {section}");
    tour.wait(&head);
    choose(&mut tour, &room, "move");
    let into = format!("into {section}");
    tour.wait(&into);
    tour.click(&into);
    let kept = tour.until("the section on the server", |_| {
        let sections = ask(&sample.me, "chat.section.list", json!({}));
        let kept = sections
            .as_array()?
            .iter()
            .find(|kept| kept["name"] == section.as_str());
        let kept = kept?.clone();
        let rooms = kept["conversations"].as_array()?;
        rooms.contains(&json!(sample.room)).then_some(kept)
    });
    tour.shot("sections");
    tour.hover(&head);
    tour.click(&format!("section-menu {section}"));
    tour.wait("sort");
    tour.shot("section-menu");
    tour.keys("escape");
    tour.click(&head);
    tour.wait_gone(&room);
    tour.click(&head);
    tour.wait(&room);
    choose(&mut tour, &second, "move");
    tour.wait(&into);
    tour.click(&into);
    tour.pass(std::time::Duration::from_millis(800));
    // The pinned conversation always stays in sight, and so does the open one.
    tour.click("go home");
    tour.wait_gone("composer");
    height(&mut tour, kept["id"].as_str().unwrap(), &section);

    // Dragged out of the list, a conversation makes a section of its own.
    tour.take_up(&second);
    tour.carry_to("new-section");
    tour.shot("dragged");
    tour.let_go();
    tour.wait("section-name");
    tour.keys("escape");
    tour.wait_gone("section-name");
    tour.pass(std::time::Duration::from_millis(400));
    ask(
        &sample.me,
        "chat.section.delete",
        json!({ "section": kept["id"] }),
    );

    // Found by name.
    tour.click("new-chat");
    tour.wait("find someone");
    tour.click("find someone");
    tour.wait("find-chat");
    tour.write("Grace");
    tour.wait("found Grace Hopper");
    tour.shot("find");
    tour.keys("escape");
    tour.wait_gone("find-chat");

    // A space someone else opened to everybody, joined from the list of those.
    let open_one = format!("{} open", sample.name);
    let input = json!({ "kind": "space", "name": open_one, "people": [], "discoverable": true });
    let open_room = ask(&sample.other, "chat.conversation.create", input);
    tour.click("new-chat");
    tour.wait("browse");
    tour.click("browse");
    let join = format!("join {open_one}");
    tour.wait(&join);
    tour.shot("browse");
    tour.click(&join);
    tour.until("the membership on the server", |_| {
        named(&sample, &open_one)
    });
    ask(
        &sample.other,
        "chat.conversation.delete",
        json!({ "conversation": open_room["id"] }),
    );
    ask(
        &sample.me,
        "chat.conversation.delete",
        json!({ "conversation": room_two["id"] }),
    );
    tour.wait_gone(&second);
}
