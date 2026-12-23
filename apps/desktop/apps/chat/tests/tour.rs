//! The chat, walked through as a person while a second one writes: `OWS_TOUR=… OWS_TOUR_COOKIE=… OWS_TOUR_OTHER=…
//! cargo test -p ows-chat --test tour -- --ignored`. `OWS_TOUR_OTHER` holds the session of someone else there. Each
//! tour makes a space of its own, and takes it away again.

use ows_client::{Address, Api, Client};
use ows_shell::testing::tour;
use ows_ui::{Language, tour::Tour};
use serde_json::{Value, json};

struct Sample {
    me: Api,
    other: Api,
    room: String,
    name: String,
}

impl Sample {
    fn new(mark: &str) -> Option<Self> {
        let (address, cookie) = Tour::at()?;
        let other = std::env::var("OWS_TOUR_OTHER").expect("OWS_TOUR_OTHER names a file");
        let other = std::fs::read_to_string(other).expect("OWS_TOUR_OTHER can be read");
        let api = |cookie: &str| {
            let address = Address::parse(&address).unwrap().unencrypted();
            Api::with_cookie(&Client::default(), address, cookie.trim(), "en-US")
        };
        let (me, other) = (api(&cookie), api(&other));
        let asked = json!({ "query": "Grace", "kinds": ["member"] });
        let found = ask(&me, "chat.recipient.search", asked);
        let now = std::time::SystemTime::UNIX_EPOCH.elapsed().unwrap();
        let name = format!("Chat {mark} {}", now.as_secs());
        let people = [&found["results"][0]["id"]];
        let made = json!({ "kind": "space", "name": name, "people": people });
        let made = ask(&me, "chat.conversation.create", made);
        let room = made["id"]
            .as_str()
            .expect("a conversation has an id")
            .to_owned();
        Some(Self {
            me,
            other,
            room,
            name,
        })
    }

    fn say(&self, who: &Api, text: &str) -> Value {
        let input = json!({ "conversation": self.room, "text": text });
        ask(who, "chat.message.send", input)
    }
    /// One message, as the server has it now.
    fn message(&self, id: &str) -> Value {
        let input = json!({ "conversation": self.room, "message": id });
        ask(&self.me, "chat.message.get", input)
    }
    fn replies(&self, thread: &str) -> Vec<Value> {
        let input = json!({ "conversation": self.room, "thread": thread });
        let list = ask(&self.me, "chat.message.list", input);
        list["messages"].as_array().cloned().unwrap_or_default()
    }
    /// The texts of the conversation, as the server has them.
    fn texts(&self) -> Vec<String> {
        let list = ask(
            &self.me,
            "chat.message.list",
            json!({ "conversation": self.room }),
        );
        let messages = list["messages"].as_array().cloned().unwrap_or_default();
        let texts = messages
            .iter()
            .filter_map(|message| message["text"].as_str());
        texts.map(str::to_owned).collect()
    }
}

impl Drop for Sample {
    fn drop(&mut self) {
        let input = json!({ "conversation": self.room });
        if let Err(error) = self.me.call_value("chat.conversation.delete", &input) {
            eprintln!("{} is still there: {error:?}", self.name);
        }
    }
}

fn ask(who: &Api, capability: &str, input: Value) -> Value {
    let answer = who.call_value(capability, &input);
    answer.unwrap_or_else(|error| panic!("{capability}: {error:?}"))
}

fn open(name: &str, look: &str, language: Language) -> Option<Tour> {
    let entries = vec![ows_chat::entry()];
    let mut tour = tour(name, look, language, (1280., 800.), entries)?;
    tour.wait("app chat");
    tour.click("app chat");
    Some(tour)
}

/// Reads and writes in a space while someone else does too.
fn talk(look: &str, language: Language, mark: &str) {
    let Some(sample) = Sample::new(mark) else {
        return;
    };
    sample.say(
        &sample.other,
        "*Launch plan*\n- _Venue_ is booked\n- ~Print~ the [agenda](https://example.com/agenda)",
    );
    sample.say(
        &sample.other,
        "> When do we start?\nAt nine. Run `make ready` first:\n```\nmake ready\n```",
    );
    let mut tour = open("chat", look, language).unwrap();
    let room = format!("room {}", sample.name);
    tour.wait(&room);
    tour.shot("side");
    tour.click(&room);
    tour.wait("field");
    tour.wait("new-line");
    tour.shot("room");

    tour.click("field");
    tour.write("I will bring the *badges*");
    tour.keys("shift-enter");
    tour.write("and the lists");
    tour.shot("writing");
    tour.keys("enter");
    tour.wait("message I will bring the badges and the lists");
    let sent = "I will bring the *badges*\nand the lists";
    tour.until("the message on the server", |_| {
        sample.texts().iter().any(|text| text == sent).then_some(())
    });

    // Someone else writes while the conversation is open.
    sample.say(&sample.other, "Thanks!");
    tour.wait("message Thanks!");
    tour.until("the answer to be read", |_| {
        let asked = json!({ "conversation": sample.room });
        let room = ask(&sample.me, "chat.conversation.get", asked);
        (room["unread"] == 0).then_some(())
    });
    tour.pass(std::time::Duration::from_millis(600));
    tour.shot("answered");
}

/// Does everything that can be done with a message.
fn act(look: &str, language: Language, mark: &str) {
    let Some(sample) = Sample::new(mark) else {
        return;
    };
    let first = sample.say(&sample.other, "Who brings the projector?");
    let first = first["id"].as_str().unwrap().to_owned();
    let mut tour = open("chat", look, language).unwrap();
    let room = format!("room {}", sample.name);
    tour.wait(&room);
    tour.click(&room);
    let asked = "message Who brings the projector?";
    tour.wait(asked);

    // A reaction from the buttons, one from the picker, and the first taken back.
    tour.hover(asked);
    tour.wait("more");
    tour.shot("toolbar");
    tour.click("quick \u{1f44d}");
    tour.wait("reaction \u{1f44d}");
    tour.hover(asked);
    tour.click("add-reaction");
    tour.wait("emoji-picker");
    tour.write("rocket");
    tour.wait("emoji \u{1f680}");
    tour.shot("emoji");
    tour.click("emoji \u{1f680}");
    tour.wait("reaction \u{1f680}");
    tour.wait_gone("emoji-picker");
    tour.click("reaction \u{1f44d}");
    tour.wait_gone("reaction \u{1f44d}");
    let given = sample.message(&first)["reactions"].clone();
    assert_eq!(given.as_array().map(Vec::len), Some(1), "{given}");

    // The menu, by the right button.
    tour.right_click(asked);
    tour.wait("act star");
    tour.shot("menu");
    tour.click("act star");
    tour.until("the star on the server", |_| {
        (sample.message(&first)["starred"] == true).then_some(())
    });
    tour.right_click(asked);
    tour.wait("act pin");
    tour.click("act pin");
    tour.until("the pin on the server", |_| {
        let pins = ask(
            &sample.me,
            "chat.pin.list",
            json!({ "conversation": sample.room }),
        );
        (pins["pins"][0]["message"] == first).then_some(())
    });

    // An answer that quotes, written anew afterwards, and recalled in the end.
    tour.hover(asked);
    tour.click("button act quote");
    tour.wait("above-field");
    tour.write("I do");
    tour.shot("quoting");
    tour.keys("enter");
    tour.wait("message I do");
    tour.wait("quote Who brings the projector?");
    tour.hover("message I do");
    tour.click("button act edit");
    tour.wait("above-field");
    tour.keys("end");
    tour.write(", and the cables");
    tour.keys("enter");
    tour.wait("message I do, and the cables");
    tour.wait_gone("above-field");
    assert!(sample.texts().contains(&"I do, and the cables".to_owned()));
    assert!(
        !sample.texts().contains(&"I do".to_owned()),
        "edited, not sent again"
    );

    // A thread, with an answer from each side.
    tour.hover(asked);
    tour.click("button act thread");
    tour.wait("thread-field");
    tour.write("Which one?");
    tour.keys("enter");
    tour.until("the reply on the server", |_| {
        let replies = sample.replies(&first);
        replies
            .iter()
            .any(|reply| reply["text"] == "Which one?")
            .then_some(())
    });
    assert!(
        !sample.texts().contains(&"Which one?".to_owned()),
        "only in the thread"
    );
    let input = json!({ "conversation": sample.room, "thread": first, "text": "The small one" });
    ask(&sample.other, "chat.message.send", input);
    tour.wait("message The small one");
    tour.wait("replies 2");
    // The thread is in sight, so nothing in it is new any more.
    tour.wait_gone("replies-new");
    tour.shot("thread");
    tour.click("close-thread");
    tour.wait_gone("thread");

    tour.right_click("message I do, and the cables");
    tour.wait("act remove");
    tour.click("act remove");
    tour.wait_gone("message I do, and the cables");
    tour.pass(std::time::Duration::from_millis(400));
    tour.shot("removed");
}

#[test]
#[ignore = "needs a workspace that runs"]
fn act_light_in_chinese() {
    act("slack:light", Language::Chinese, "three");
}

#[test]
#[ignore = "needs a workspace that runs"]
fn act_dark_in_english() {
    act("slack.emerald:dark", Language::English, "four");
}

#[test]
#[ignore = "needs a workspace that runs"]
fn talk_light_in_chinese() {
    talk("slack:light", Language::Chinese, "one");
}

#[test]
#[ignore = "needs a workspace that runs"]
fn talk_dark_in_english() {
    talk("slack.emerald:dark", Language::English, "two");
}
