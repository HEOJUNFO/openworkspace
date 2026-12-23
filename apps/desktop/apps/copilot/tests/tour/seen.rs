//! A question about what was open before Copilot. The app it was open in is a stand-in here: every app of the client
//! says where the person was in the same way.

use crate::support::{answers, call, go, stamp, start_with, until};
use gpui::{Context, IntoElement, ParentElement, Render, Window, div};
use ows_ui::{Entry, Language, Page, Route};
use serde_json::json;

struct File;
impl File {
    fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self
    }
}
impl Render for File {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().child("A file")
    }
}
impl Page for File {
    fn go(&mut self, _: &Route, _: &mut Window, _: &mut Context<Self>) {}
}
fn files() -> Entry {
    Entry {
        id: "files",
        name: "ui.done",
        icon: "folder",
        module: "",
        routes: &["file"],
        pinned: false,
        admins: false,
        page: ows_ui::page!(File),
    }
}

fn asks_about(look: &str, language: Language) {
    let Some(mut tour) = start_with("copilot-seen", look, language, vec![files()]) else {
        return;
    };
    let mark = stamp();
    go(&mut tour, "file/sample-notes");
    go(&mut tour, "copilot?new=1");
    tour.wait("ask-about");
    tour.shot("offered");
    tour.click("ask-about");
    tour.wait("about-page");
    let said = json!({ "text": "It names two decisions and one open question." });
    answers(&mark, [said]);
    tour.write(&format!("What does it leave open? {mark}"));
    tour.shot("asking");
    tour.keys("enter");
    tour.wait("copy-answer");
    let run = || {
        let list = call("copilot.session.list", json!({}));
        let sessions = list.as_array().cloned().unwrap_or_default();
        let mut sessions = sessions.into_iter();
        let mine = sessions.find(|one| one["title"].as_str().is_some_and(|it| it.contains(&mark)));
        mine.map(|one| call("copilot.session.read", json!({ "id": one["id"] })).to_string())
    };
    until("the question names the file", || {
        run().is_some_and(|run| run.contains("sample-notes"))
    });
    tour.shot("answered");
    tour.click("leave-out-page");
    tour.wait_gone("about-page");
}

#[test]
#[ignore = "needs a workspace, a model stand-in and a screen"]
fn seen_light_in_chinese() {
    asks_about("slack:light", Language::Chinese);
}
#[test]
#[ignore = "needs a workspace, a model stand-in and a screen"]
fn seen_dark_in_english() {
    asks_about("slack.emerald:dark", Language::English);
}
