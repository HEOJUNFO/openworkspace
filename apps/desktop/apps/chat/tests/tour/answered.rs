//! The agent of a space answers from the files of the space: whether it was right is said under its answer, and what
//! is asked often it proposes to keep. `OWS_TOUR_ANSWERS` names the file in which the workspace is told which file it
//! answers from.

use crate::{Sample, ask, open, tours};
use ows_ui::Language;
use serde_json::json;
use std::time::Duration;

tours!(answered);

fn answered(look: &str, language: Language, mark: &str) {
    let Ok(told) = std::env::var("OWS_TOUR_ANSWERS") else {
        return;
    };
    let Some(sample) = Sample::new(mark) else {
        return;
    };
    let policy = json!({ "name": "Refund policy" });
    let policy = ask(&sample.me, "drive.folder.create", policy)["id"].clone();
    let reader = json!({
        "id": policy, "role": "viewer", "subject": { "kind": "user", "id": sample.grace },
    });
    ask(&sample.me, "drive.access.grant", reader);
    std::fs::write(told, policy.as_str().unwrap()).unwrap();
    let input = json!({ "conversation": sample.room, "text": "Our policy", "files": [policy] });
    ask(&sample.me, "chat.message.send", input);
    let duty = json!({ "conversation": sample.room, "duties": ["answering"] });
    ask(&sample.me, "chat.agent.appoint", duty);

    let mut tour = open("chat-answered", look, language).unwrap();
    let room = format!("room {}", sample.name);
    tour.wait(&room);
    tour.click(&room);
    tour.wait("message Our policy");
    tour.click("field");
    tour.write("@Moc");
    tour.wait("offer Mochi");
    tour.keys("enter");
    tour.write("what is the refund window?");
    tour.keys("enter");
    tour.wait("replies 1");
    tour.click("replies 1");
    tour.wait("thread");
    tour.wait("answer helpful");
    tour.pass(Duration::from_millis(500));
    tour.shot("answer");

    // Someone says that it was wrong, and who manages the space sets it right.
    let list = json!({ "conversation": sample.room });
    let posts = ask(&sample.me, "chat.message.list", list);
    let asked = posts["messages"].as_array().unwrap().last().unwrap()["id"].clone();
    let list = json!({ "conversation": sample.room, "thread": asked });
    let answer = || ask(&sample.me, "chat.message.list", list.clone())["messages"][0].clone();
    tour.click("answer helpful");
    tour.until("what Ada thinks of it", |_| {
        (answer()["agentAnswer"]["mine"] == "helpful").then_some(())
    });
    let wrong = json!({
        "conversation": sample.room, "message": answer()["id"], "verdict": "wrong",
    });
    ask(&sample.other, "chat.agent.feedback", wrong);
    tour.wait("answer corrected");
    tour.shot("disputed");
    tour.click("answer corrected");
    tour.wait_gone("answer corrected");

    // The question is settled, and its answer kept for the next one who asks.
    tour.click("resolve-thread");
    tour.pass(Duration::from_millis(500));
    tour.click("close-thread");
    tour.wait_gone("thread");
    tour.click("space-agent");
    let question = "what is the refund window?";
    let kept = json!({ "conversation": sample.room });
    let kept = || ask(&sample.me, "chat.faq.list", kept.clone());
    tour.until("the question among the frequent ones", |_| {
        kept().to_string().contains(question).then_some(())
    });
    let accept = tour.until("the question on the screen", |_| {
        let kept = kept();
        let entries = kept["entries"].as_array().or_else(|| kept.as_array())?;
        let entry = entries.first()?;
        Some(entry["question"].as_str()?.to_owned())
    });
    let accept = format!("faq-accept {accept}");
    tour.wait("managed");
    tour.pass(Duration::from_millis(500));
    for _ in 0..12 {
        if !tour.sees(&accept) {
            tour.scroll("agent-body", 250.);
        }
    }
    tour.wait(&accept);
    tour.shot("question");
    tour.click(&accept);
    tour.wait_gone(&accept);
}
