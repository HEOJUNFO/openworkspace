//! A letter as its sender laid it out.

use ows_ui::{Language, Route, Workspace};
use ows_web::testing::{Stages, browsed, play};
use serde_json::json;
use std::time::Duration;

/// The mailbox of the mail stand-in, as in the tour.
const MINE: &str = "alice@openworkspace.test";
const LETTER: &str = "This week at Northwind: five stories";

/// The layout is shown over the conversation, runs nothing, and its links lead to the browser.
async fn layout(stages: &Stages, look: &'static str, language: Language) {
    let entries = vec![ows_mail::entry()];
    let stage = stages
        .shell("mail", look, language, (1280., 800.), entries)
        .await;
    let api = stage.update(|_, cx| Workspace::of(cx).api.clone());
    let input = json!({ "mailbox": MINE, "subject": LETTER, "folder": "all", "limit": 1 });
    let found = api.call_value("mail.message.search", &input).unwrap();
    let id = found["messages"][0]["id"].as_str().expect("the letter");
    let route = Route::of(["mail", "message", id]).with("mailbox", MINE);
    stage.update(|window, cx| ows_ui::open(route, window, cx));
    stage.wait("show-layout").await;
    stage.shot("letter").await;
    stage.click("show-layout").await;
    stage.wait("web-text").await;
    stage.pass(Duration::from_secs(1)).await;
    stage.shot("letter-layout").await;

    browsed();
    let page = stage.page().await;
    page.click("document.querySelector('a[href*=warehouse]')")
        .await;
    stage.pass(Duration::from_millis(300)).await;
    let led = browsed();
    assert!(
        led.len() == 1 && led[0].contains("/warehouse"),
        "a link leads to the browser: {led:?}"
    );
    stage.close();
}

pub fn main() {
    play(async move |stages| {
        layout(stages, "slack:light", Language::Chinese).await;
        layout(stages, "slack.emerald:dark", Language::English).await;
        println!("layout ... ok");
    });
}
