//! What the page draws of a site, in real windows that nobody sees:
//! `OWS_TOUR=… OWS_TOUR_COOKIE=… cargo test -p ows-sites --test pages`. Without them it does nothing. A word after `--`
//! names the one part to run: `company` changes who the organization's home belongs to, and is only for a workspace of
//! one's own, so it runs when it is named.

use ows_client::Api;
use ows_ui::{Language, Route, Workspace};
use ows_web::testing::{Stage, Stages, browsed, play};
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
async fn at(stages: &Stages, look: &str) -> Stage {
    let language = match std::env::var("OWS_LANGUAGE").as_deref() {
        Ok("zh") => Language::Chinese,
        _ => Language::English,
    };
    let entries = vec![ows_sites::entry(), ows_sites::company_entry()];
    stages
        .shell("sites", look, language, (1280., 800.), entries)
        .await
}
fn api(stage: &Stage) -> Api {
    stage.update(|_, cx| Workspace::of(cx).api.clone())
}
/// A site of the test's own that is published, and its name.
fn make(api: &Api, template: &str) -> (String, String) {
    let now = std::time::SystemTime::UNIX_EPOCH.elapsed().unwrap();
    let name = format!("Sites page {}", now.as_millis());
    let input = json!({ "name": name, "template": template });
    let made = call(api, "sites.project.create", input);
    let id = made["id"].as_str().unwrap().to_owned();
    let review = json!({ "site": id, "publication": true });
    let review = call(api, "sites.preview.create", review);
    let input = json!({
        "site": id, "address": format!("page-{}", now.as_millis()),
        "review": review["publication"]["token"],
    });
    call(api, "sites.release.publish", input);
    (id, name)
}
/// A frame of the site's own origin is on the page, and had time to draw.
async fn drawn(stage: &Stage) {
    let page = stage.page().await;
    page.wait("document.querySelector('iframe')").await;
    stage.pass(Duration::from_secs(3)).await;
}

async fn shown(stages: &Stages) {
    let stage = at(stages, "google:light").await;
    let api = api(&stage);
    let (id, name) = make(&api, "folio");
    go(&stage, ["sites"]);
    stage.wait(&format!("site {name}")).await;
    stage.click(&format!("site {name}")).await;
    stage.wait("view-published").await;
    stage.click("view-published").await;
    stage.wait("sites-back").await;
    drawn(&stage).await;
    stage.shot("view").await;
    go(&stage, ["sites", "preview", &id, "1"]);
    drawn(&stage).await;
    stage.shot("preview").await;
    // The page's own switch between a phone, a tablet and the whole width.
    let page = stage.page().await;
    let wide = "document.querySelector('iframe').getBoundingClientRect().width";
    page.wait(&format!("{wide} > 900")).await;
    page.click("document.querySelector('.ss-preview-bar button')")
        .await;
    page.wait(&format!("{wide} < 500")).await;
    stage.pass(Duration::from_secs(1)).await;
    stage.shot("phone").await;
    // Its way out leads to the editor, which is the files' place and none of this shell's.
    browsed();
    page.click("[...document.querySelectorAll('.ss-preview-bar button')].at(-1)")
        .await;
    let editor = format!("/#/file/{id}");
    stage
        .until("the editor's place", async || {
            let led = browsed().iter().any(|address| address.ends_with(&editor));
            led.then_some(())
        })
        .await;
    stage.click("sites-back").await;
    stage.wait("visits").await;
    stage.shot("visited").await;
    call(&api, "drive.file.trash", json!({ "id": id }));
    // It is gone from the list by itself, and its details with it.
    stage.wait_gone(&format!("site {name}")).await;
    stage.wait_gone("detail").await;
    stage.close();
}

/// None chosen, one that is published, and one whose release was taken away.
async fn company(stages: &Stages) {
    let stage = at(stages, "slack:light").await;
    let api = api(&stage);
    go(&stage, ["company"]);
    let chosen = api.call_value("sites.home.get", &json!({})).is_ok();
    if !chosen {
        stage.wait("company-none").await;
        stage.shot("company-none").await;
    }
    let (id, _) = make(&api, "hub");
    call(&api, "sites.home.designate", json!({ "site": id }));
    let everyone = json!({ "subjects": [{ "kind": "members" }] });
    call(&api, "sites.home.audience.set", everyone);
    drawn(&stage).await;
    stage.shot("company").await;
    call(&api, "sites.release.unpublish", json!({ "site": id }));
    stage.wait("company-unpublished").await;
    stage.shot("company-unpublished").await;
    stage.close();
}

fn main() {
    let part = std::env::args().nth(1);
    play(async move |stages| match part.as_deref() {
        Some("company") => {
            company(stages).await;
            println!("company ... ok");
        }
        _ => {
            shown(stages).await;
            println!("shown ... ok");
        }
    });
}
