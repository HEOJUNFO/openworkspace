//! What the page draws of a form, in real windows that nobody sees:
//! `OWS_TOUR=… OWS_TOUR_COOKIE=… cargo test -p ows-forms --test pages`. Without them it does nothing.

use ows_client::Api;
use ows_ui::{Language, Route, Workspace};
use ows_web::testing::{Stage, Stages, play};
use serde_json::{Value, json};
use std::time::Duration;

fn call(api: &Api, id: &str, input: Value) -> Value {
    api.call_value(id, &input)
        .unwrap_or_else(|error| panic!("{id}: {error}"))
}
fn go<const N: usize>(stage: &Stage, path: [&str; N]) {
    let route = Route::of(path);
    stage.update(|window, cx| ows_ui::open(route, window, cx));
}

/// A form is built, filled in and answered in the page, and the client's list follows.
async fn form(stages: &Stages) {
    let language = match std::env::var("OWS_LANGUAGE").as_deref() {
        Ok("zh") => Language::Chinese,
        _ => Language::English,
    };
    let entries = vec![ows_forms::entry()];
    let stage = stages
        .shell("forms", "google:light", language, (1280., 800.), entries)
        .await;
    let api = stage.update(|_, cx| Workspace::of(cx).api.clone());
    let now = std::time::SystemTime::UNIX_EPOCH.elapsed().unwrap();
    let name = format!("Forms page {}", now.as_millis());
    let question = json!({
        "id": "q1", "sectionId": "sec-1", "order": 0, "type": "short_answer",
        "title": "What do you eat?", "required": true,
    });
    let input = json!({ "title": name, "questions": [question] });
    let made = call(&api, "forms.form.create", input);
    let id = made["id"].as_str().unwrap();

    go(&stage, ["forms"]);
    stage.wait(&format!("form {name}")).await;
    stage.click(&format!("form {name}")).await;
    let page = stage.page().await;
    page.wait("document.querySelector('[aria-label][contenteditable=true]')")
        .await;
    stage.pass(Duration::from_secs(1)).await;
    stage.shot("builder").await;
    // What is typed is saved some time later: going back at once waits for it.
    page.click("[...document.querySelectorAll('[contenteditable=true]')].find(at => at.innerText.includes('What do you eat?'))")
        .await;
    stage.write("And drink? ").await;
    go(&stage, ["forms"]);
    stage.wait(&format!("more {name}")).await;
    let read = call(&api, "forms.form.get", json!({ "id": id }));
    let title = read["form"]["questions"][0]["title"].as_str().unwrap();
    assert!(title.contains("And drink?"), "{title}");

    let audience = json!({ "kind": "organization" });
    call(
        &api,
        "forms.form.publish",
        json!({ "id": id, "audience": audience }),
    );
    go(&stage, ["forms", id, "respond"]);
    stage.wait("forms-back").await;
    let page = stage.page().await;
    page.wait("document.querySelector('input.fm-input')").await;
    page.click("document.querySelector('input.fm-input')").await;
    stage.write("Soup").await;
    stage.pass(Duration::from_millis(500)).await;
    stage.shot("fill").await;
    page.click("[...document.querySelectorAll('.fm-btn-primary')].at(-1)")
        .await;
    stage
        .until("the answer in the workspace", async || {
            let forms = call(&api, "forms.form.list", json!({}));
            let forms = forms["forms"].as_array().unwrap().iter();
            let form = forms.clone().find(|form| form["id"] == id)?;
            (form["responseCount"] == 1).then_some(())
        })
        .await;
    stage.shot("answered").await;
    stage.click("forms-back").await;
    stage.wait(&format!("form {name}")).await;
    stage.pass(Duration::from_millis(500)).await;
    stage.shot("one-answer").await;
    call(&api, "forms.form.delete", json!({ "id": id }));
    let base = made["baseFileId"].as_str().unwrap();
    call(&api, "drive.file.trash", json!({ "id": base }));
    stage.wait_gone(&format!("form {name}")).await;
    stage.close();
}

fn main() {
    play(async move |stages| {
        form(stages).await;
        println!("form ... ok");
    });
}
