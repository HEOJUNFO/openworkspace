//! What comes from another app: a question about what was open there, and an address that brings one along. The apps
//! are stand-ins here: every app of the client says where the person was, and leads here, in the same way.

use crate::support::{answers, call, go, stamp, start_with, until};
use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div};
use ows_ui::{Entry, Language, Named, Page, Route, tour::Tour};
use serde_json::{Value, json};
use std::time::Duration;

const SOON: Duration = Duration::from_millis(700);

struct File;
impl File {
    fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self
    }
}
impl Render for File {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().relative().child("A file").named("a file")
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

/// The app that has search and notebooks: it says which place it was asked for.
struct Knowledge(Route);
impl Knowledge {
    fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self(Route::default())
    }
}
impl Render for Knowledge {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let at = self.0.to_string();
        div().relative().child(at.clone()).named(format!("at {at}"))
    }
}
impl Page for Knowledge {
    fn go(&mut self, route: &Route, _: &mut Window, cx: &mut Context<Self>) {
        self.0 = route.clone();
        cx.notify();
    }
}
fn knowledge() -> Entry {
    Entry {
        id: "knowledge",
        routes: &["knowledge"],
        page: ows_ui::page!(Knowledge),
        ..files()
    }
}

fn open(tour: &mut Tour, route: &Route) {
    let route = route.clone();
    tour.update(|window, cx| ows_ui::open(route, window, cx));
}

/// The questions of the conversation whose first one says `mark`, as the workspace keeps them.
fn asked(mark: &str) -> Vec<Value> {
    let sessions = call("copilot.session.list", json!({}));
    let mut sessions = sessions.as_array().cloned().unwrap_or_default().into_iter();
    let mine = sessions.find(|one| one["title"].as_str().is_some_and(|it| it.contains(mark)));
    let kept = mine.map(|one| call("copilot.session.read", json!({ "id": one["id"] })));
    let turns = kept.and_then(|kept| kept["turns"].as_array().cloned());
    turns.unwrap_or_default()
}

fn begins(look: &str, language: Language) {
    let others = vec![files(), knowledge()];
    let Some(mut tour) = start_with("copilot-begins", look, language, others) else {
        return;
    };
    let mark = stamp();
    let words = format!("What needs me today? {mark}");
    let new = Route::of(["copilot"]).with("new", "1");
    let told = new.clone().with("prompt", &words);
    open(&mut tour, &told);
    tour.wait("welcome");
    tour.pass(SOON);
    tour.shot("words");
    assert!(asked(&mark).is_empty(), "the person sends it themselves");
    // Away and back: the words are there once.
    go(&mut tour, "file/sample-notes");
    tour.wait("a file");
    tour.keys("cmd-[");
    tour.wait("welcome");
    answers(&mark, [json!({ "text": "Two decisions wait for you." })]);
    tour.keys("enter");
    tour.wait("copy-answer");
    until("the question is kept", || !asked(&mark).is_empty());
    assert_eq!(asked(&mark)[0]["prompt"], *words);

    let mark = stamp();
    let (title, late) = (format!("Line {mark}"), format!("What is late? {mark}"));
    let project = call("projects.project.create", json!({ "title": title }));
    let id = project["id"].as_str().unwrap();
    let about = new.clone().with("prompt", &late);
    open(&mut tour, &about.clone().with("project", id));
    tour.wait(&format!("source {title}"));
    tour.pass(SOON);
    tour.shot("project");
    assert!(asked(&late).is_empty(), "the person sends it themselves");
    answers(&mark, [json!({ "text": "Nothing of it is late." })]);
    tour.keys("enter");
    tour.wait("leave-projects");
    until("the question is kept", || !asked(&late).is_empty());
    let run = asked(&late)[0].clone();
    assert_eq!(run["prompt"], format!("@{title} {late}"));
    assert!(run["sourceSelection"].to_string().contains(id), "{run}");
    tour.pass(SOON);
    tour.shot("project-asked");
    // One that is gone is said, and the words are kept.
    open(&mut tour, &about.with("project", "gone"));
    tour.wait("welcome");
    tour.pass(SOON);
    tour.shot("project-gone");
    let end = json!({ "projectId": id, "state": "cancelled" });
    call("projects.project.update", end);

    // What moved leads on, and going back does not lead there again.
    go(&mut tour, "file/sample-notes");
    go(&mut tour, "agent/search?q=line");
    tour.wait("at #/knowledge/search?q=line");
    tour.keys("cmd-[");
    tour.wait("a file");
    tour.pass(SOON);
    assert!(tour.sees("a file"), "back stays where the person was");
    go(&mut tour, "agent/notebooks/n1");
    tour.wait("at #/knowledge/notebooks/n1");
    // The agent's page shows its own work when it is opened next.
    go(&mut tour, "agent");
    tour.wait("agent-head");
    tour.pass(SOON);
    tour.shot("agent");
    go(&mut tour, "copilot/skills/new");
    tour.wait("confirm");
    tour.shot("new-skill");
    tour.keys("escape");
    tour.wait_gone("confirm");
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
#[test]
#[ignore = "needs a workspace, a model stand-in and a screen"]
fn begins_light_in_chinese() {
    begins("slack:light", Language::Chinese);
}
#[test]
#[ignore = "needs a workspace, a model stand-in and a screen"]
fn begins_dark_in_english() {
    begins("slack.emerald:dark", Language::English);
}
