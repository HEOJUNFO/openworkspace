//! The agent of a space: appointed, asked to sum up and to find times for a meeting, and stopped again. A workspace
//! without agents for spaces has nothing to walk through here.

use crate::{Sample, ask, open, tours};
use ows_ui::Language;
use serde_json::{Value, json};
use std::time::Duration;

tours!(agents);

fn agents(look: &str, language: Language, mark: &str) {
    let Some(sample) = Sample::new(mark) else {
        return;
    };
    let read = |capability: &str| {
        let input = json!({ "conversation": sample.room });
        ask(&sample.me, capability, input)
    };
    if read("chat.conversation.get")["may"]["appointAgent"]["allowed"] != true {
        eprintln!("this workspace has no agents for spaces");
        return;
    }
    let agent = || read("chat.agent.get")["agent"].clone();
    sample.say(&sample.other, "Morning, all");
    let mut tour = open("chat-agents", look, language).unwrap();
    let name = format!("room {}", sample.name);
    tour.wait(&name);
    tour.click(&name);
    tour.wait("message Morning, all");

    // A manager appoints their own agent.
    tour.click("room-title");
    tour.wait("room-agent");
    tour.click("room-agent");
    tour.wait("agent-choice 1");
    tour.pass(Duration::from_millis(400));
    tour.shot("offer");
    tour.click("agent-choice 1");
    for duty in ["answering", "summaries", "meetings", "housekeeping"] {
        tour.click(&format!("duty {duty}"));
    }
    tour.click("agent-rules");
    tour.wait("add-rule");
    tour.click("add-rule");
    tour.wait("agent-rule 1");
    tour.write("Keep the driveway free");
    tour.shot("rules");
    tour.click("save-agent");
    tour.until("the agent", |_| {
        let agent = agent();
        let ruled = agent["rules"][0] == "Keep the driveway free";
        let four = agent["duties"].as_array().map(Vec::len) == Some(4);
        (ruled && four).then_some(())
    });
    tour.wait("managed");
    tour.pass(Duration::from_millis(400));
    tour.shot("appointed");
    tour.click("managed");
    tour.until("the managed mode", |_| {
        (agent()["mode"] == "managed").then_some(())
    });

    // Its digest, for everyone and for oneself.
    tour.wait("managed");
    tour.scroll("managed", 2000.);
    tour.wait("digest-often");
    tour.click("digest-often");
    let daily = match language {
        Language::Chinese => "choose \u{6bcf}\u{65e5}",
        _ => "choose Daily",
    };
    tour.wait(daily);
    tour.click(daily);
    let digest = || read("chat.digest.get");
    tour.until("the digest", |_| {
        (digest()["frequency"] == "daily").then_some(())
    });
    tour.wait("digest-posted");
    tour.scroll("digest-posted", 800.);
    tour.wait("digest-mine");
    tour.click("digest-mine");
    tour.until("one's own digest", |_| {
        (digest()["subscribed"] == true).then_some(())
    });
    tour.shot("digest");
    tour.keys("escape");
    tour.wait_gone("managed");
    tour.wait("space-agent");

    // It stands among the members, apart from the people.
    tour.click("tool-members");
    tour.wait("about-agent");
    tour.pass(Duration::from_millis(400));
    tour.shot("member");

    // Every line about what happened is read in full, however little place there is.
    let about = json!({ "conversation": sample.room });
    let with = |more: Value| {
        let mut input = about.clone();
        let fields = more.as_object().cloned().unwrap();
        input.as_object_mut().unwrap().extend(fields);
        input
    };
    let long = "for everyone who loads the van on Sunday and drives it";
    let long = format!("{} {long}", sample.name);
    let people = ask(
        &sample.me,
        "chat.recipient.search",
        json!({ "query": "Bob" }),
    );
    let bob = &people["results"][0]["id"];
    for (capability, input) in [
        ("chat.conversation.update", with(json!({ "name": long }))),
        ("chat.member.add", with(json!({ "people": [bob] }))),
        ("chat.member.remove", with(json!({ "user": bob }))),
        (
            "chat.conversation.history.set",
            with(json!({ "historyEnabled": false })),
        ),
        (
            "chat.conversation.history.set",
            with(json!({ "historyEnabled": true })),
        ),
    ] {
        ask(&sample.me, capability, input);
    }
    ask(&sample.other, "chat.conversation.leave", about.clone());
    for told in ["renamed", "removed", "history", "left"] {
        tour.wait(&format!("told {told}"));
    }
    tour.pass(Duration::from_millis(400));
    tour.shot("notices");
    tour.resize(860., 560.);
    tour.wait("panel");
    tour.click("close-panel");
    tour.wait_gone("panel");
    tour.pass(Duration::from_millis(300));
    tour.shot("notices-smallest");
    tour.resize(1280., 800.);
    tour.click("tool-members");
    tour.wait("about-agent");
    let grace = with(json!({ "people": [sample.grace], "history": { "mode": "all" } }));
    ask(&sample.me, "chat.member.add", grace);
    let named = with(json!({ "name": sample.name }));
    ask(&sample.me, "chat.conversation.update", named);
    tour.click("close-panel");
    tour.wait_gone("panel");

    // What came while one was away, summed up where it begins.
    tour.click("go home");
    tour.wait_gone("room-title");
    sample.say(&sample.other, "The van comes at nine");
    sample.say(&sample.other, "Bring the long straps");
    tour.click(&name);
    tour.wait("catch-up");
    tour.click("catch-up");
    tour.wait("catch-up-card");
    tour.wait("catch-up-source 1 1");
    tour.shot("catch-up");
    tour.click("close-catch-up");
    tour.wait_gone("catch-up-card");

    // Times for a meeting.
    tour.click("add");
    tour.wait("add-times");
    tour.click("add-times");
    tour.wait("meeting-title");
    tour.pass(Duration::from_millis(400));
    tour.click("meeting-title");
    tour.write("Loading plan");
    tour.shot("arrange");
    tour.click("confirm");
    tour.wait_gone("meeting-title");
    let proposed = |message: &Value| message["meetingProposal"]["title"] == "Loading plan";
    tour.until("the times", |_| {
        let found = read("chat.message.list");
        let messages = found["messages"].as_array().cloned().unwrap_or_default();
        messages.iter().any(proposed).then_some(())
    });
    tour.pass(Duration::from_millis(600));
    tour.shot("times");

    // And it is stopped.
    tour.click("space-agent");
    tour.wait("stop-agent");
    tour.pass(Duration::from_millis(400));
    tour.click("stop-agent");
    tour.wait("confirm");
    tour.shot("stop");
    tour.click("confirm");
    tour.until("nobody", |_| agent().is_null().then_some(()));
    tour.wait_gone("space-agent");
}
