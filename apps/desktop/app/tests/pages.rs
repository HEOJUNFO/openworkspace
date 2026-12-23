//! The client's apps together with pages of a running workspace, in real windows that nobody sees:
//! `OWS_TOUR=… OWS_TOUR_COOKIE=… cargo test -p ows-desktop --test pages`. Without them it does nothing.

#[path = "../src/apps.rs"]
mod apps;

use ows_ui::{Language, Route, Workspace, offer, open};
use ows_web::testing::{Stages, play};
use serde_json::{Value, json};
use std::{cell::Cell, rc::Rc, time::Duration};

/// A person starts on the company home where the organization has one, and leaves for a file. What they typed last is
/// in the workspace before the client goes.
async fn leaving(stages: &Stages) {
    let stage = stages
        .shell(
            "client",
            "slack:light",
            Language::Chinese,
            (1280., 800.),
            apps::all(),
        )
        .await;
    let api = stage.update(|_, cx| {
        offer::before_leaving(ows_web::leave_all, cx);
        Workspace::of(cx).api.clone()
    });
    let call = |id: &str, input: Value| {
        api.call_value(id, &input)
            .unwrap_or_else(|error| panic!("{id}: {error}"))
    };
    let home = call("sites.home.check", json!({}));
    if home["landing"] == true && home["published"] == true {
        stage.wait("company").await;
        stage
            .page()
            .await
            .wait("document.body.innerText.length")
            .await;
        stage.pass(Duration::from_secs(2)).await;
        stage.shot("home").await;
    }
    stage.click("app all").await;
    stage.wait("card files").await;
    // Where there is no home for the person, the client does not offer one.
    let offered = stage.update(|_, _| ows_ui::tour::Stands::place("card company").is_some());
    assert_eq!(offered, home["open"] == true);

    let made = call(
        "office.document.create",
        json!({ "kind": "doc", "name": "Leaving" }),
    );
    let id = made["id"].as_str().unwrap().to_owned();
    stage.update(|window, cx| open(Route::of(["file", &id]), window, cx));
    stage.wait("tab Leaving").await;
    let page = stage.page().await;
    page.wait("document.querySelector('canvas')").await;
    stage.pass(Duration::from_millis(1500)).await;
    page.click_at(400., 250.).await;
    stage.write("The last words").await;
    stage.shot("typed").await;
    let gone = Rc::new(Cell::new(false));
    let goes = gone.clone();
    stage.update(move |window, cx| offer::leave(window, cx, move |_, _| goes.set(true)));
    stage
        .until("the client may go", async || gone.get().then_some(()))
        .await;
    let text = call("office.doc.read", json!({ "id": id })).to_string();
    assert!(text.contains("The last words"), "{text}");
    call("drive.file.trash", json!({ "id": id }));
    stage.close();
}

fn main() {
    play(async |stages| {
        leaving(stages).await;
        println!("leaving ... ok");
    });
}
