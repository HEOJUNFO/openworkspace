//! Mail, walked through as a person in a workspace of the tour's own, with a mail server that keeps everything to
//! itself: `OWS_TOUR=… OWS_TOUR_COOKIE=… OWS_TOUR_ALONE=1 cargo test -p ows-mail --test tour -- --ignored`. It sends to
//! the workspace's own people only. `OWS_TOUR_PARTS=read,write` walks some parts alone.

#[path = "tour/around.rs"]
mod around;
#[path = "tour/assistant.rs"]
mod assistant;
#[path = "tour/reading.rs"]
mod reading;
#[path = "tour/settings.rs"]
mod settings;
#[path = "tour/writing.rs"]
mod writing;

use ows_shell::testing::tour;
use ows_ui::{Language, Route, Workspace, tour::Tour, workspace::open};
use serde_json::{Value, json};
use std::{
    path::PathBuf,
    sync::Mutex,
    time::{Duration, SystemTime},
};

/// The mailbox of the one who walks.
const MINE: &str = "alice@openworkspace.test";

struct Walk {
    tour: Tour,
    /// Stands in the subject of all that the tour writes.
    mark: String,
    folder: PathBuf,
    chinese: bool,
}

impl Walk {
    fn begin(look: &str, language: Language, mark: &str) -> Option<Self> {
        std::env::var_os("OWS_TOUR_ALONE")?;
        let entries = vec![ows_mail::entry()];
        let mut tour = tour("mail", look, language, (1360., 860.), entries)?;
        let now = SystemTime::UNIX_EPOCH.elapsed().unwrap().as_secs();
        let mark = format!("{mark}{}", now % 1_000_000);
        let folder = std::env::temp_dir().join(format!("ows-mail-{mark}"));
        std::fs::create_dir_all(&folder).unwrap();
        tour.wait("card mail");
        tour.click("card mail");
        tour.wait("folder inbox");
        tour.wait("message Budget, draft 3");
        let chinese = language == Language::Chinese;
        Some(Self {
            tour,
            mark,
            folder,
            chinese,
        })
    }
    fn call(&mut self, id: &str, input: Value) -> Value {
        self.tour
            .update(|_, cx| Workspace::of(cx).api.call_value(id, &input).unwrap())
    }
    /// What the server finds by a subject, everywhere in the mailbox.
    fn find(&mut self, subject: &str, folder: &str) -> Vec<Value> {
        let input = json!({ "mailbox": MINE, "subject": subject, "folder": folder });
        let found = self.call("mail.message.search", input);
        found["messages"].as_array().unwrap().clone()
    }
    fn choose(&mut self, button: &str, choice: &str) {
        self.tour.click(button);
        self.tour.click(&format!("choose {choice}"));
        self.tour.pass(Duration::from_millis(200));
    }
    fn folder(&mut self, folder: &str) {
        self.tour.click(&format!("folder {folder}"));
        self.tour.pass(Duration::from_millis(400));
    }
    /// Opens a message from the list, or by its address where it is further down.
    fn open(&mut self, subject: &str) {
        let line = format!("message {subject}");
        if self.tour.sees(&line) {
            self.tour.click(&line);
        } else {
            let found = self.find(subject, "all");
            let id = found[0]["id"].as_str().unwrap().to_owned();
            let route = Route::of(["mail", "message", id.as_str()]).with("mailbox", MINE);
            self.tour.update(|window, cx| open(route, window, cx));
        }
        self.tour.wait("back");
        self.tour.pass(Duration::from_millis(500));
    }
    fn back(&mut self) {
        self.tour.click("back");
        self.tour.wait_gone("back");
        self.tour.pass(Duration::from_millis(200));
    }
}

/// One walk at a time: both look at the same mailbox.
static ALONE: Mutex<()> = Mutex::new(());

fn walk(look: &str, language: Language, mark: &str) {
    let _alone = ALONE.lock();
    let Some(mut walk) = Walk::begin(look, language, mark) else {
        return;
    };
    type Part = fn(&mut Walk);
    let parts: [(&str, Part); 13] = [
        ("around", Walk::around),
        ("several", Walk::several),
        ("labels", Walk::labels),
        ("read", Walk::read),
        ("search", Walk::search),
        ("write", Walk::write),
        ("answers", Walk::answers),
        ("warnings", Walk::warnings),
        ("cards", Walk::cards),
        ("merge", Walk::merge),
        ("helped", Walk::helped),
        ("settings", Walk::settings),
        ("assistant", Walk::assistant),
    ];
    let chosen = std::env::var("OWS_TOUR_PARTS").ok();
    for (name, part) in parts {
        if chosen
            .as_deref()
            .is_none_or(|chosen| chosen.split(',').any(|one| one == name))
        {
            part(&mut walk);
        }
    }
}

#[test]
#[ignore = "needs a workspace that runs"]
fn light_in_chinese() {
    walk("slack:light", Language::Chinese, "A");
}

#[test]
#[ignore = "needs a workspace that runs"]
fn dark_in_english() {
    walk("slack.emerald:dark", Language::English, "B");
}
