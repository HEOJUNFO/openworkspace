//! Asking one of the organization's agents about what is shared in a space. It needs a workspace where an agent called
//! Atlas has its home in the space "Product briefing", with a file and a message shared there.

use crate::{Sample, ask, open, tours};
use ows_ui::{Language, tour::Tour};
use serde_json::json;
use std::time::Duration;

tours!(asked);

/// What an answer rests on, once it was found.
fn first_source(tour: &mut Tour) -> String {
    for _ in 0..200 {
        let found = tour.names();
        let found = found.into_iter().find(|name| name.starts_with("source "));
        if let Some(found) = found {
            return found;
        }
        tour.pass(Duration::from_millis(50));
    }
    panic!("no source came");
}

fn asked(look: &str, language: Language, mark: &str) {
    let Some(sample) = Sample::new(mark) else {
        return;
    };
    let homes = ask(&sample.me, "chat.agent.home", json!({}));
    let Some(home) = homes["spaces"].as_array().and_then(|spaces| spaces.first()) else {
        eprintln!("no agent of the organization has its home in a space here");
        return;
    };
    let mut tour = open("chat-asked", look, language).unwrap();
    let agent = format!("agent {}", home["name"].as_str().unwrap());
    tour.wait(&agent);
    tour.click(&agent);
    tour.wait("agent-question");
    tour.pass(Duration::from_millis(400));
    tour.write("When are Sundial reports due?");
    tour.click("find-sources");
    first_source(&mut tour);
    tour.shot("sources");
    tour.keys("enter");
    tour.wait("agent-answer");
    tour.shot("answer");
    let file = first_source(&mut tour);
    tour.click(&file);
    tour.wait_gone("agent-question");
    tour.pass(Duration::from_millis(400));

    // The menu of the space offers the same, and lists the apps that can be spoken to.
    tour.click(&agent);
    tour.wait("room-title");
    tour.keys("escape");
    tour.wait_gone("agent-question");
    tour.pass(Duration::from_millis(400));
    tour.click("room-title");
    tour.wait("ask Atlas");
    tour.shot("menu");
    tour.keys("escape");

    // Written to in a message, it is offered like a person.
    tour.click("field");
    tour.write("@Atl");
    tour.wait("offer Atlas");
    tour.shot("offered");
    tour.keys("escape");
    tour.keys("cmd-a backspace");

    // Who manages a conversation sees the apps that can be spoken to there, and writes to one.
    tour.click(&format!("room {}", sample.name));
    tour.wait("room-title");
    tour.pass(Duration::from_millis(300));
    tour.click("room-title");
    tour.wait("apps");
    tour.click("apps");
    tour.wait("connector Poll");
    tour.pass(Duration::from_millis(400));
    tour.shot("apps");
    tour.click("mention-app");
    tour.wait("offer Poll");
    tour.pass(Duration::from_millis(400));
    tour.click("offer Poll");
    tour.write("question about lunch");
    tour.shot("app-mentioned");
    tour.keys("enter");
    tour.wait("message @Poll question about lunch");

    // The app wants to know more, which only the one who asked can tell it.
    tour.wait("open-task");
    tour.click("open-task");
    tour.wait("task-reply");
    tour.pass(Duration::from_millis(400));
    tour.click("task-reply");
    tour.write("Tuesday");
    tour.shot("task");
    tour.click("answer-task");
    tour.wait("task-answer");
    tour.shot("task-done");
    tour.keys("escape");
    tour.wait_gone("task-details");
    tour.pass(Duration::from_millis(400));

    // What takes too long is stopped.
    tour.click("field");
    tour.write("@Pol");
    tour.wait("offer Poll");
    tour.keys("enter");
    tour.write("take your time");
    tour.keys("enter");
    tour.wait("stop-task");
    tour.shot("task-runs");
    tour.click("stop-task");
    tour.wait_gone("stop-task");
    tour.pass(Duration::from_millis(400));
    tour.shot("task-stopped");
}
