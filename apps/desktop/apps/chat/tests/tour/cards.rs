//! What a message can carry: polls, surveys, tasks, and a message that goes on to someone else.

use crate::{Sample, ask, open, tours};
use ows_ui::Language;
use serde_json::json;

tours!(cards);

fn cards(look: &str, language: Language, mark: &str) {
    let Some(sample) = Sample::new(mark) else {
        return;
    };
    sample.say(&sample.other, "What do we eat?");
    let mut tour = open("chat-cards", look, language).unwrap();
    let name = format!("room {}", sample.name);
    tour.wait(&name);
    tour.click(&name);
    tour.wait("message What do we eat?");

    // A poll: asked, answered, closed.
    tour.click("add");
    tour.wait("add-poll");
    tour.click("add-poll");
    tour.wait("question");
    tour.write("Lunch");
    tour.click("option-1");
    tour.write("Soup");
    tour.click("option-2");
    tour.write("Noodles");
    tour.wait("option-3");
    tour.shot("new-poll");
    tour.click("confirm");
    tour.wait("poll Lunch");
    tour.click("vote Soup");
    let poll = tour.until("the vote on the server", |_| {
        let poll = sample.last()["poll"].clone();
        (poll["totalVoters"] == 1).then_some(poll)
    });
    assert_eq!(poll["myVotes"], json!([0]), "{poll}");
    let input = json!({ "conversation": sample.room, "poll": poll["id"], "options": [1] });
    ask(&sample.other, "chat.poll.vote", input);
    tour.pass(std::time::Duration::from_millis(1200));
    tour.shot("poll");
    tour.click("remind-poll");
    tour.click("close-poll");
    tour.until("the end of the poll", |_| {
        let input = json!({ "conversation": sample.room, "poll": poll["id"] });
        (ask(&sample.me, "chat.poll.get", input)["poll"]["state"] == "closed").then_some(())
    });

    // A survey, answered in private.
    tour.click("add");
    tour.wait("add-survey");
    tour.click("add-survey");
    tour.wait("survey-title");
    tour.write("After the trip");
    tour.click("prompt 1");
    tour.write("How was it?");
    tour.click("answer 1 1");
    tour.write("Good");
    tour.click("answer 1 2");
    tour.write("Fair");
    tour.scroll("prompt 2", 300.);
    tour.click("prompt 2");
    tour.write("What was missing?");
    tour.shot("new-survey");
    tour.click("confirm");
    tour.wait("survey After the trip");
    tour.click("answer-survey");
    tour.wait("say Good");
    tour.click("say Good");
    tour.click("write What was missing?");
    tour.write("An umbrella");
    tour.shot("answer-survey");
    tour.click("confirm");
    tour.wait_gone("say Good");
    tour.wait("close-survey");
    tour.pass(std::time::Duration::from_millis(600));
    tour.click("close-survey");
    tour.wait_gone("close-survey");
    tour.pass(std::time::Duration::from_millis(600));
    tour.shot("survey");

    // Someone read what was written: the count at the message says so, and the list names them.
    let mine = sample.say(&sample.me, "I vote for soup");
    tour.wait("message I vote for soup");
    let input = json!({ "conversation": sample.room, "message": mine["id"] });
    ask(&sample.other, "chat.read.mark", input);
    tour.wait("readers 1");
    tour.click("readers 1");
    tour.wait("readers-list");
    tour.shot("readers");
    tour.keys("escape");

    // It goes on to oneself, once it was seen what will arrive.
    let said = "message I vote for soup";
    tour.right_click(said);
    tour.wait("act forward");
    tour.click("act forward");
    tour.wait("found Ada Lovelace");
    tour.click("found Ada Lovelace");
    tour.wait("to Ada Lovelace");
    tour.shot("forward");
    tour.click("forward-next");
    tour.wait("destination Ada Lovelace");
    tour.shot("forward-preview");
    tour.click("forward-edit");
    tour.wait("forward-note");
    tour.click("forward-close");
    tour.wait_gone("forward-close");
}
