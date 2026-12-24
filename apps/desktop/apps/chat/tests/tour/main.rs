//! The chat, walked through as a person while a second one writes: `OWS_TOUR=… OWS_TOUR_COOKIE=… OWS_TOUR_OTHER=…
//! cargo test -p ows-chat --test tour -- --ignored`. `OWS_TOUR_OTHER` holds the session of someone else there. Each
//! tour makes a space of its own, and takes it away again.

mod act;
mod agents;
mod answered;
mod asked;
mod bare;
mod cards;
mod direct;
mod emoji;
mod feeds;
mod forwarding;
mod given;
mod guests;
mod invited;
mod kept;
mod line;
mod list;
mod lists;
mod long;
mod manage;
mod more;
mod secretary;
mod talk;
mod translated;
mod unsent;
mod vanish;
mod write;

use ows_client::{Address, Api, Client};
use ows_shell::testing::{tour, tour_at};
use ows_ui::{Language, tour::Tour};
use serde_json::{Value, json};
use std::{
    sync::{Mutex, MutexGuard, PoisonError},
    time::Duration,
};

/// One walk at a time: they are the same person, whose list of conversations moves with each of them.
static ALONE: Mutex<()> = Mutex::new(());

struct Sample {
    _alone: MutexGuard<'static, ()>,
    me: Api,
    other: Api,
    /// The ids of the two.
    ada: String,
    grace: String,
    room: String,
    name: String,
}

impl Sample {
    fn new(mark: &str) -> Option<Self> {
        let (address, cookie) = Tour::at()?;
        let alone = ALONE.lock().unwrap_or_else(PoisonError::into_inner);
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
        let grace = found["results"][0]["id"].as_str().unwrap().to_owned();
        let ada = ask(&me, "chat.conversation.self", json!({}));
        let ada = ada["people"][0]["id"].as_str().unwrap().to_owned();
        let people = [&grace];
        let made = json!({ "kind": "space", "name": name, "people": people });
        let made = ask(&me, "chat.conversation.create", made);
        let room = made["id"]
            .as_str()
            .expect("a conversation has an id")
            .to_owned();
        Some(Self {
            _alone: alone,
            me,
            other,
            ada,
            grace,
            room,
            name,
        })
    }

    fn say(&self, who: &Api, text: &str) -> Value {
        let input = json!({ "conversation": self.room, "text": text });
        ask(who, "chat.message.send", input)
    }
    /// What was said last.
    fn last(&self) -> Value {
        let list = ask(
            &self.me,
            "chat.message.list",
            json!({ "conversation": self.room }),
        );
        let messages = list["messages"].as_array().cloned().unwrap_or_default();
        messages.last().cloned().unwrap_or_default()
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
        // What was sent lies in a folder of the person's own Drive that is called like the conversation.
        let asked = json!({ "query": self.name });
        let found = self.me.call_value("drive.file.search", &asked);
        let found = found
            .map(|found| found["files"].clone())
            .unwrap_or_default();
        for folder in found.as_array().into_iter().flatten() {
            if folder["kind"] == "folder" && folder["name"] == self.name.as_str() {
                ask(&self.me, "drive.file.trash", json!({ "id": folder["id"] }));
            }
        }
        for who in [&self.me, &self.other] {
            let clear = |capability: &str, id: &str, remove: &str| {
                let things = who.call_value(capability, &json!({})).unwrap_or_default();
                for thing in things.as_array().into_iter().flatten() {
                    let name = thing["name"].as_str().unwrap_or_default();
                    if name.contains(&self.name) && (id == "section" || thing["role"] == "manager")
                    {
                        let gone = who.call_value(remove, &json!({ id: thing["id"] }));
                        let _ = gone.map_err(|error| eprintln!("{name} is still there: {error:?}"));
                    }
                }
            };
            clear(
                "chat.conversation.list",
                "conversation",
                "chat.conversation.delete",
            );
            clear("chat.section.list", "section", "chat.section.delete");
        }
    }
}

fn ask(who: &Api, capability: &str, input: Value) -> Value {
    loop {
        match who.call_value(capability, &input) {
            Ok(answer) => return answer,
            // A person may only write so much in a minute, and several walks write as the same two.
            Err(error) if error.code() == "rate_limited" => {
                std::thread::sleep(Duration::from_secs(5));
            }
            Err(error) => panic!("{capability}: {error:?}"),
        }
    }
}

/// The same walk in both languages and both lights, each as a test of its own that needs a workspace that runs.
macro_rules! tours {
    ($walk:ident) => {
        #[test]
        #[ignore = "needs a workspace that runs"]
        fn light_in_chinese() {
            $walk(
                "slack:light",
                Language::Chinese,
                concat!(stringify!($walk), " zh"),
            );
        }
        #[test]
        #[ignore = "needs a workspace that runs"]
        fn dark_in_english() {
            $walk(
                "slack.emerald:dark",
                Language::English,
                concat!(stringify!($walk), " en"),
            );
        }
    };
}
use tours;

fn open(name: &str, look: &str, language: Language) -> Option<Tour> {
    let entries = vec![ows_chat::entry()];
    let mut tour = tour(name, look, language, (1280., 800.), entries)?;
    tour.wait("app chat");
    tour.click("app chat");
    Some(tour)
}

/// The same through a line of the test's own.
fn open_at(address: &str, name: &str, look: &str, language: Language) -> Tour {
    let (entries, cookie) = (vec![ows_chat::entry()], Tour::at().unwrap().1);
    let size = (1280., 800.);
    let mut tour = tour_at(address, &cookie, name, look, language, size, entries);
    tour.wait("app chat");
    tour.click("app chat");
    tour
}

/// A small drawing, a text and a photo, as files of the computer.
fn files(mark: &str) -> Vec<std::path::PathBuf> {
    let folder = std::env::temp_dir().join(format!("chat-tour-{mark}-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let (picture, text) = (folder.join("plan.svg"), folder.join("notes.txt"));
    let drawn = "<svg xmlns='http://www.w3.org/2000/svg' width='320' height='180'>\
        <rect width='320' height='180' fill='#4285f4'/><circle cx='160' cy='90' r='50' fill='#fff'/></svg>";
    std::fs::write(&picture, drawn).unwrap();
    std::fs::write(&text, "The room is on the second floor.").unwrap();
    let photo = folder.join("van.png");
    std::fs::write(&photo, include_bytes!("van.png")).unwrap();
    vec![picture, text, photo]
}
