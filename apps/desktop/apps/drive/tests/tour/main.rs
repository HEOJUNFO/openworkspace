//! Drive, walked through as a person: `OWS_TOUR=… OWS_TOUR_COOKIE=… cargo test -p ows-drive --test tour -- --ignored`.

use gpui::{Context, IntoElement, Modifiers, Render, Window, div, prelude::*};
use ows_client::{Address, Api, Client};
use ows_shell::testing::tour;
use ows_ui::{Entry, Language, Named, Page, Route, open, page, tour::Tour};
use serde_json::{Value, json};
use std::{
    io::{Read, Write},
    net::TcpStream,
    path::PathBuf,
    time::Duration,
};

mod acting;
mod details;
mod drives;
mod places;
mod preview;
mod search;
mod sharing;

/// Someone of the workspace beside the app that is walked through: to see what arrived there.
struct Person(Api);
impl Person {
    /// The one who walks.
    fn me() -> Self {
        Self::of("OWS_TOUR_COOKIE")
    }
    /// The second person, whose cookie `OWS_TOUR_OTHER` names: what is shared has to arrive somewhere.
    fn other() -> Self {
        Self::of("OWS_TOUR_OTHER")
    }
    fn of(variable: &str) -> Self {
        let address = std::env::var("OWS_TOUR").unwrap();
        let cookie =
            std::env::var(variable).unwrap_or_else(|_| panic!("{variable} names a cookie"));
        let cookie = std::fs::read_to_string(cookie).unwrap();
        let address = Address::parse(&address).unwrap().unencrypted();
        Self(Api::with_cookie(
            &Client::default(),
            address,
            cookie.trim(),
            "en-US",
        ))
    }
    fn call(&self, id: &str, input: Value) -> Value {
        self.0
            .call_value(id, &input)
            .unwrap_or_else(|error| panic!("{id}: {error:?}"))
    }
    /// A file as they have it, by its name.
    fn file(&self, name: &str) -> Option<Value> {
        let files: Vec<Value> = self.0.get("/workspace-api/files").unwrap();
        files.into_iter().find(|file| file["name"] == name)
    }
    fn id(&self) -> String {
        let session: Value = self.0.get("/workspace-api/session").unwrap();
        session["principal"]["user"]["id"]
            .as_str()
            .unwrap()
            .to_owned()
    }
    /// Their name, as others see it.
    fn name(&self) -> String {
        let session: Value = self.0.get("/workspace-api/session").unwrap();
        session["principal"]["user"]["name"]
            .as_str()
            .unwrap()
            .to_owned()
    }
}

/// What the stand-in for a model says to the next question.
fn next_answer(answer: Value) -> bool {
    let Ok(address) = std::env::var("OWS_TOUR_MODEL") else {
        return false;
    };
    let post = |path: &str, body: String| {
        let mut to = TcpStream::connect(&address).unwrap();
        let length = body.len();
        write!(
            to,
            "POST /stub/{path} HTTP/1.1\r\nHost: {address}\r\nContent-Type: application/json\r\n\
             Content-Length: {length}\r\nConnection: close\r\n\r\n{body}"
        )
        .unwrap();
        let mut said = String::new();
        to.read_to_string(&mut said).unwrap();
        assert!(said.starts_with("HTTP/1.1 2"), "{said}");
    };
    post("reset", String::new());
    let answers = json!([{ "text": answer.to_string() }]);
    post(
        "script",
        json!({ "model": "gpt-4.1", "responses": answers }).to_string(),
    );
    true
}

/// Something in the names of what a tour makes, so that it finds its own files, and nobody takes them for theirs.
fn mark() -> String {
    let now = std::time::SystemTime::UNIX_EPOCH.elapsed().unwrap();
    format!("Drive tour {}", now.as_millis() % 100_000_000)
}

fn begin(name: &str, look: &str, language: Language) -> Option<Tour> {
    let mut tour = tour(
        name,
        look,
        language,
        (1280., 800.),
        vec![ows_drive::entry(), stand_in()],
    )?;
    tour.wait("place files");
    Some(tour)
}

/// Stands where another app opens documents, forms and sites, so that a tour sees what Drive opened.
struct StandIn(String);
impl StandIn {
    fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self(String::new())
    }
}
impl Page for StandIn {
    fn go(&mut self, route: &Route, _: &mut Window, cx: &mut Context<Self>) {
        self.0 = route.part(1).unwrap_or_default().to_owned();
        cx.notify();
    }
}
impl Render for StandIn {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let id = self.0.clone();
        div().relative().size_full().named(format!("shown {id}"))
    }
}
fn stand_in() -> Entry {
    Entry {
        id: "files",
        name: "drive.name",
        icon: ows_drive::entry().icon,
        module: "files",
        routes: &["file"],
        pinned: false,
        admins: false,
        page: page!(StandIn),
    }
}

/// A folder of its own in the person's files, open.
fn folder(tour: &mut Tour, name: &str) {
    tour.click("place files");
    tour.wait("new");
    tour.click("new");
    tour.wait("new-folder");
    tour.click("new-folder");
    tour.wait("confirm");
    tour.keys("secondary-a");
    tour.write(name);
    tour.keys("enter");
    tour.wait(&format!("file {name}"));
    tour.double_click(&format!("file {name}"));
    tour.wait("step files");
    tour.wait("empty");
}

/// Moves the tour's folder to the trash, and deletes it there for good.
fn clean(tour: &mut Tour, name: &str) {
    tour.click("place files");
    tour.wait(&format!("file {name}"));
    tour.click(&format!("file {name}"));
    tour.shot("before-trash");
    tour.click("do trash");
    tour.wait_gone(&format!("file {name}"));
    tour.click("place trash");
    tour.wait(&format!("file {name}"));
    tour.click(&format!("file {name}"));
    tour.click("do delete");
    tour.wait("confirm");
    tour.shot("delete");
    tour.click("confirm");
    tour.wait_gone(&format!("file {name}"));
}

/// Files of the computer to send, in a folder of the test's own.
fn local(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let folder = std::env::temp_dir().join(name);
    for (file, words) in files {
        let path = folder.join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, words).unwrap();
    }
    folder
}

/// Sends one text file of this name into the folder that is open.
fn send(tour: &mut Tour, name: &str, text: &str) {
    let here = local(name, &[(name, text)]);
    tour.drop_files(vec![here.join(name)], "files", |_| {});
    tour.wait(&format!("file {name}"));
    tour.wait("close-transfers");
    tour.click("close-transfers");
    std::fs::remove_dir_all(here).unwrap();
}
