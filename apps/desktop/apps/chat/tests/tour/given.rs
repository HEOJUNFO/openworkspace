//! Tasks between people: sent as a card, kept among one's own, and accepted by whom they are meant for.

use crate::{Sample, ask, open, tours};
use ows_ui::Language;
use serde_json::{Value, json};
use std::time::Duration;

tours!(given);

fn given(look: &str, language: Language, mark: &str) {
    let Some(sample) = Sample::new(mark) else {
        return;
    };
    let board = json!({ "conversation": sample.room });
    let list = ask(&sample.other, "chat.todos.board", board)["list"].clone();
    let make = |title: &str, proposed: bool| {
        let mut input = json!({ "title": title, "list": list });
        if proposed {
            input["proposed"] = true.into();
        }
        let made = ask(&sample.other, "todos.item.create", input);
        made["id"].as_str().unwrap().to_owned()
    };
    // Grace sends the card of a task to Ada, as the client does it.
    let session: Value = sample.me.get("/workspace-api/session").unwrap();
    let workspace = &session["principal"]["workspace"]["id"];
    let send = |item: &str| {
        let at = |kind: &str, id: &str| json!({ "workspace": workspace, "type": kind, "id": id });
        let mention = json!({
            "ref": { "kind": "person", "id": sample.ada, "resource": at("chat.conversation", &sample.room) },
            "start": 0, "length": "@Ada Lovelace".len(),
        });
        let input = json!({
            "conversation": sample.room, "text": "@Ada Lovelace", "mentions": [mention],
            "links": [{ "url": format!("#/tasks/item/{item}"), "ref": at("todos.item", item) }],
        });
        ask(&sample.other, "chat.message.send", input);
    };
    let hall = make("Book the hall", false);
    send(&hall);
    let signs = make("Print the signs", true);
    let assign = json!({ "item": signs, "to": sample.ada });
    ask(&sample.other, "todos.item.assign", assign);
    send(&signs);

    let mut tour = open("chat-given", look, language).unwrap();
    let room = format!("room {}", sample.name);
    tour.wait(&room);
    tour.click(&room);
    tour.wait("task-card Book the hall");
    tour.wait("task-card Print the signs");
    tour.pass(Duration::from_millis(400));
    tour.shot("cards");

    // One is kept among one's own and let go again; the other becomes one's own.
    tour.click("take Book the hall");
    tour.wait("leave Book the hall");
    tour.click("take Print the signs");
    tour.wait_gone("take Print the signs");
    tour.pass(Duration::from_millis(400));
    tour.shot("taken");
    tour.click("leave Book the hall");
    tour.wait("take Book the hall");
    let now = ask(&sample.me, "todos.item.get", json!({ "item": signs }));
    assert_eq!(now["state"], "open", "{now}");

    // Ada gives a task to Grace, and sends the card of another.
    tour.click("tool-tasks");
    tour.wait("discuss Book the hall");
    tour.click("add-task");
    tour.wait("task-title");
    tour.click("task-title");
    tour.write("Order the flowers");
    tour.click("task-owner");
    tour.wait("choose Grace Hopper");
    tour.click("choose Grace Hopper");
    tour.pass(Duration::from_millis(400));
    tour.shot("give");
    tour.click("confirm");
    tour.wait_gone("task-title");
    tour.pass(Duration::from_millis(500));
    tour.click("discuss Book the hall");
    tour.until("the card on the server", |_| {
        let last = sample.last();
        (last["text"] == "@Grace Hopper" && last["links"][0]["name"] == "Book the hall")
            .then_some(())
    });
    tour.pass(Duration::from_millis(600));
    tour.shot("discussed");
}
