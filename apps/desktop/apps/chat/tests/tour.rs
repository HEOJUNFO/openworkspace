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
