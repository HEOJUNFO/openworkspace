//! Files of a running workspace in the app, in real windows that nobody sees:
//! `OWS_TOUR=… OWS_TOUR_COOKIE=… cargo test -p ows-files --test pages`. Without them it does nothing. A word after `--`
//! names the one part to run.

use ows_client::Api;
use ows_ui::{Language, Route, Workspace};
use ows_web::testing::{Stage, Stages, browsed, play};
use serde_json::{Value, json};
use std::{
    io::{Read, Write},
    time::Duration,
};

async fn at(stages: &Stages, look: &str, language: Language) -> Stage {
    let entries = vec![ows_files::entry()];
    stages
        .shell("files", look, language, (1280., 800.), entries)
        .await
}
fn api(stage: &Stage) -> Api {
    stage.update(|_, cx| Workspace::of(cx).api.clone())
}
fn call(api: &Api, id: &str, input: Value) -> Value {
    api.call_value(id, &input)
        .unwrap_or_else(|error| panic!("{id}: {error}"))
}
/// A file of the test's own, and its name.
fn make(api: &Api, kind: &str) -> (String, String) {
    let now = std::time::SystemTime::UNIX_EPOCH.elapsed().unwrap();
    let name = format!("Files {kind} {}", now.as_millis());
    let input = json!({ "kind": kind, "name": name });
    let made = call(api, "office.document.create", input);
    (made["id"].as_str().unwrap().to_owned(), name)
}
/// Sends `page.pdf` as the workspace takes files.
fn upload(api: &Api) -> (String, String) {
    const PDF: &[u8] = include_bytes!("page.pdf");
    const SUM: &str = "728124d9f6225e10b7b849df14e41c58a167ef896ede097959c87c6984241a9f";
    let now = std::time::SystemTime::UNIX_EPOCH.elapsed().unwrap();
    let name = format!("Files pdf {}.pdf", now.as_millis());
    let input =
        json!({ "name": name, "mediaType": "application/pdf", "size": PDF.len(), "sha256": SUM });
    let begun = call(api, "drive.upload.start", input);
    let address = api.address().to_string();
    let host = address.trim_start_matches("http://");
    let path = begun["url"].as_str().unwrap();
    let path = path.strip_prefix(&address).unwrap_or(path);
    let cookie = std::fs::read_to_string(std::env::var("OWS_TOUR_COOKIE").unwrap()).unwrap();
    let mut wire = std::net::TcpStream::connect(host).unwrap();
    let head = format!(
        "PATCH {path} HTTP/1.1\r\nHost: {host}\r\nOrigin: {address}\r\nCookie: {}\r\nConnection: close\r\n\
         Upload-Offset: 0\r\nContent-Type: application/offset+octet-stream\r\nContent-Length: {}\r\n\r\n",
        cookie.trim(),
        PDF.len()
    );
    wire.write_all(head.as_bytes()).unwrap();
    wire.write_all(PDF).unwrap();
    let mut answer = String::new();
    wire.read_to_string(&mut answer).unwrap();
    let input = json!({ "upload": begun["id"] });
    let done = call(api, "drive.upload.get", input);
    let file = done["fileId"]
        .as_str()
        .unwrap_or_else(|| panic!("{answer}"));
    (file.to_owned(), name)
}
fn trash(api: &Api, id: &str) {
    call(api, "drive.file.trash", json!({ "id": id }));
}
fn text_of(api: &Api, id: &str) -> String {
    call(api, "office.doc.read", json!({ "id": id })).to_string()
}
fn go(stage: &Stage, route: Route) {
    stage.update(|window, cx| ows_ui::open(route, window, cx));
}

/// The language of the workspace's own person, which the pages follow: Chinese where `OWS_LANGUAGE` says so.
fn language() -> Language {
    match std::env::var("OWS_LANGUAGE").as_deref() {
        Ok("zh") => Language::Chinese,
        _ => Language::English,
    }
}

/// Files side by side: typing in one, another beside it, their names, links into them, and closing right after typing.
async fn tabs(stages: &Stages) {
    let stage = at(stages, "google:light", language()).await;
    let api = api(&stage);
    stage.click("card files").await;
    stage.wait("empty").await;
    stage.shot("none").await;

    let (doc, name) = make(&api, "doc");
    go(&stage, Route::of(["file", &doc]));
    stage.wait(&format!("tab {name}")).await;
    let page = stage.page().await;
    page.wait("document.querySelector('canvas')").await;
    stage.pass(Duration::from_millis(1500)).await;
    page.click_at(400., 250.).await;
    stage.write("Agenda for Monday").await;
    stage
        .until("the text in the workspace", async || {
            text_of(&api, &doc)
                .contains("Agenda for Monday")
                .then_some(())
        })
        .await;

    // A comment, and the link a notification has for it, in the file that is open already.
    let said = call(
        &api,
        "office.comment.add",
        json!({ "id": doc, "quote": "Agenda", "text": "Shall we start earlier?" }),
    );
    let comment = said["commentId"].as_str().unwrap();
    go(&stage, Route::of(["file", &doc]).with("commentId", comment));
    stage
        .page()
        .await
        .wait("document.body.innerText.includes('Shall we start earlier?')")
        .await;
    stage.shot("comment").await;

    // Another file beside it.
    let (sheet, sheets_name) = make(&api, "sheet");
    go(&stage, Route::of(["file", &sheet]));
    stage.wait(&format!("tab {sheets_name}")).await;
    stage
        .page()
        .await
        .wait("document.querySelector('canvas')")
        .await;
    stage.pass(Duration::from_millis(1500)).await;
    stage.shot("two").await;

    // The page renames the file, and the tab follows.
    let renamed = format!("{sheets_name} b");
    let input = json!({ "id": sheet, "name": renamed });
    call(&api, "drive.file.update", input);
    stage.wait(&format!("tab {renamed}")).await;

    stage.click("more").await;
    stage.wait("zoom-in").await;
    stage.shot("menu").await;
    stage.click("copy-link").await;
    let copied = stage.update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text()));
    assert!(copied.unwrap().ends_with(&format!("/#/file/{sheet}")));
    browsed();
    stage.click("browser").await;
    assert!(browsed()[0].ends_with(&format!("/#/file/{sheet}")));

    // Back to the text, and closed while the last word is still on its way.
    stage.click(&format!("tab {name}")).await;
    let page = stage.page().await;
    page.click_at(400., 250.).await;
    stage.write(" soon").await;
    stage.click(&format!("close {name}")).await;
    stage.wait_gone(&format!("tab {name}")).await;
    assert!(
        text_of(&api, &doc).contains(" soon"),
        "{}",
        text_of(&api, &doc)
    );
    stage.key("cmd-w").await;
    stage.wait("empty").await;
    trash(&api, &doc);
    trash(&api, &sheet);
    stage.close();
}

/// More files than stay awake, of every kind there is.
async fn kinds(stages: &Stages) {
    let stage = at(stages, "slack.plum:dark", language()).await;
    let api = api(&stage);
    let mut made = vec![];
    for kind in ["doc", "smartdoc", "sheet", "slide", "base", "board"] {
        let (id, name) = make(&api, kind);
        go(&stage, Route::of(["file", &id]));
        stage.wait(&format!("tab {name}")).await;
        stage
            .page()
            .await
            .wait("document.querySelector('canvas, [contenteditable=true]')")
            .await;
        stage.pass(Duration::from_secs(2)).await;
        stage.shot(kind).await;
        made.push((id, name));
    }
    // One that was made elsewhere and is only uploaded.
    let (pdf, name) = upload(&api);
    go(&stage, Route::of(["file", &pdf]));
    stage.wait(&format!("tab {name}")).await;
    let page = stage.page().await;
    page.wait("document.body.innerText.includes('PDF')").await;
    stage.pass(Duration::from_secs(2)).await;
    stage.shot("pdf").await;
    // The strip is full, and the shown tab is wholly in it.
    let (tab, more) = (
        stage.wait(&format!("tab {name}")).await,
        stage.wait("browser").await,
    );
    assert!(tab.right() <= more.left(), "{tab:?} {more:?}");
    stage.wait(&format!("close {name}")).await;
    trash(&api, &pdf);
    // The first one was put away, and comes back.
    go(&stage, Route::of(["file", &made[0].0]));
    stage.wait(&format!("tab {}", made[0].1)).await;
    stage
        .page()
        .await
        .wait("document.querySelector('canvas')")
        .await;
    for (id, _) in made {
        trash(&api, &id);
    }
    stage.close();
}

fn main() {
    let part = std::env::args().nth(1);
    play(async move |stages| {
        macro_rules! run {
            ($($name:ident)*) => {$(
                if part.as_deref().is_none_or(|part| part == stringify!($name)) {
                    $name(stages).await;
                    println!("{} ... ok", stringify!($name));
                }
            )*};
        }
        run!(tabs kinds);
    });
}
