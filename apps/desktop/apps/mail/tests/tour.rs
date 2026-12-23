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
    fn begin(
        name: &str,
        look: &str,
        language: Language,
        size: (f32, f32),
        mark: &str,
    ) -> Option<Self> {
        std::env::var_os("OWS_TOUR_ALONE")?;
        let entries = vec![ows_mail::entry()];
        let mut tour = tour(name, look, language, size, entries)?;
        let now = SystemTime::UNIX_EPOCH.elapsed().unwrap().as_secs();
        let mark = format!("{mark}{}", now % 1_000_000);
        let folder = std::env::temp_dir().join(format!("ows-mail-{mark}"));
        std::fs::create_dir_all(&folder).unwrap();
        tour.wait("card mail");
        tour.click("card mail");
        tour.wait("folder inbox");
        tour.wait("choose-all");
        tour.pass(Duration::from_millis(600));
        let chinese = language == Language::Chinese;
        let mut walk = Self {
            tour,
            mark,
            folder,
            chinese,
        };
        walk.tidy();
        Some(walk)
    }
    /// Puts away what a walk wrote, this one or one that broke off, so that each finds the mailbox as the first did.
    /// The workspace is the tour's own, and so are all of its drafts.
    fn tidy(&mut self) {
        for draft in self.find("", "drafts") {
            let input = json!({ "mailbox": MINE, "draft": draft["id"] });
            self.call("mail.draft.discard", input);
        }
        let marked = |message: &Value| {
            let last = message["subject"].as_str()?.split(' ').next_back()?;
            let number = last.strip_prefix(['A', 'B', 'C'])?;
            number.parse::<u32>().ok().map(|_| message["id"].clone())
        };
        let written: Vec<_> = self.find("", "all").iter().filter_map(marked).collect();
        if !written.is_empty() {
            let input = json!({ "mailbox": MINE, "messages": written, "to": "trash" });
            self.call("mail.message.move", input);
        }
    }
    /// Presses a button that something which passes may cover, until what it opens is there.
    fn press(&mut self, button: &str, opens: &str) {
        for _ in 0..20 {
            self.tour.click(button);
            self.tour.pass(Duration::from_millis(700));
            if self.tour.sees(opens) {
                return;
            }
            // What passes stays for as long as the pointer is on it.
            self.tour.hover("folder inbox");
            self.tour.pass(Duration::from_secs(2));
        }
        self.tour.wait(opens);
    }
    fn call(&mut self, id: &str, input: Value) -> Value {
        self.tour
            .update(|_, cx| Workspace::of(cx).api.call_value(id, &input).unwrap())
    }
    /// What the server finds by a subject, everywhere in the mailbox.
    fn find(&mut self, subject: &str, folder: &str) -> Vec<Value> {
        let mut input = json!({ "mailbox": MINE, "folder": folder, "limit": 100 });
        if !subject.is_empty() {
            input["subject"] = subject.into();
        }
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
    let size = (1360., 860.);
    let Some(mut walk) = Walk::begin("mail", look, language, size, mark) else {
        return;
    };
    walk.tour.wait("message Budget, draft 3");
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
    walk.tidy();
}

#[test]
#[ignore = "needs a workspace that runs"]
fn light_in_chinese() {
    walk("slack:light", Language::Chinese, "A");
}

/// What is on the screen keeps its names and its buttons in the smallest window there is.
#[test]
#[ignore = "needs a workspace that runs"]
fn in_the_smallest_window() {
    let _alone = ALONE.lock();
    let (language, size) = (Language::English, (860., 560.));
    let Some(mut walk) = Walk::begin("mail-small", "slack:light", language, size, "C") else {
        return;
    };
    walk.small();
    walk.tidy();
}

/// The assistant beside a conversation leaves it the least room there is: the time stands below the names then.
#[test]
#[ignore = "needs a workspace that runs"]
fn in_the_narrowest_pane() {
    let _alone = ALONE.lock();
    let (language, size) = (Language::Chinese, (1020., 700.));
    let Some(mut walk) = Walk::begin("mail-narrow", "slack:light", language, size, "C") else {
        return;
    };
    walk.narrow();
    walk.tidy();
}

#[test]
#[ignore = "needs a workspace that runs"]
fn dark_in_english() {
    walk("slack.emerald:dark", Language::English, "B");
}
