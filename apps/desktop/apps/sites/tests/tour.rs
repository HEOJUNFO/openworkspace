//! The sites, walked through as a person: `OWS_TOUR=… OWS_TOUR_COOKIE=… cargo test -p ows-sites --test tour -- --ignored`.
//! What the page draws is in `pages.rs`, which needs a real window.

use ows_client::Api;
use ows_shell::testing::tour;
use ows_ui::{Language, Route, Workspace, tour::Tour};
use serde_json::{Value, json};
use std::time::Duration;

fn call(tour: &mut Tour, id: &str, input: Value) -> Value {
    let api: Api = tour.update(|_, cx| Workspace::of(cx).api.clone());
    api.call_value(id, &input)
        .unwrap_or_else(|error| panic!("{id}: {error}"))
}
/// Waits until the workspace answers what the tour did.
fn until(tour: &mut Tour, what: &str, id: &str, input: Value, done: fn(&Value) -> bool) -> Value {
    tour.until(what, |cx| {
        let answer = Workspace::of(cx).api.call_value(id, &input).ok()?;
        done(&answer).then_some(answer)
    })
}
/// Waits for a dialog, which slides to its place first.
fn dialog(tour: &mut Tour, holds: &str) {
    tour.wait(holds);
    tour.pass(Duration::from_millis(400));
}
fn home(tour: &mut Tour) {
    tour.update(|window, cx| ows_ui::open(Route::of(["sites"]), window, cx));
    tour.wait("view all");
}

fn walk(look: &str, language: Language, mark: &str) {
    let entries = vec![ows_sites::entry(), ows_sites::company_entry()];
    let Some(mut tour) = tour("sites", look, language, (1280., 800.), entries) else {
        return;
    };
    let now = std::time::SystemTime::UNIX_EPOCH.elapsed().unwrap();
    let name = format!("Sites {mark} {}", now.as_secs());
    home(&mut tour);
    tour.wait("template blank");
    tour.shot("home");
    tour.click("gallery");
    tour.wait("template type");
    tour.shot("gallery");

    // A site out of a template opens in its editor, which is the files' place; here it is only made.
    let ids = |answer: &Value| -> Vec<Value> {
        let sites = answer.as_array().unwrap().iter();
        sites.map(|site| site["id"].clone()).collect()
    };
    let known = ids(&call(&mut tour, "sites.project.list", json!({})));
    tour.click("template folio");
    let made = tour.until("a new site", |cx| {
        let api = Workspace::of(cx).api.clone();
        let sites = api.call_value("sites.project.list", &json!({})).ok()?;
        ids(&sites).into_iter().find(|id| !known.contains(id))
    });
    let id = made.as_str().unwrap().to_owned();
    let first = call(&mut tour, "sites.project.get", json!({ "site": id }))["name"]
        .as_str()
        .unwrap()
        .to_owned();
    home(&mut tour);
    tour.click("gallery");
    tour.wait(&format!("site {first}"));
    tour.right_click(&format!("site {first}"));
    tour.wait("rename-site");
    tour.shot("menu");
    tour.click("rename-site");
    dialog(&mut tour, "confirm");
    tour.keys("cmd-a");
    tour.write(&name);
    tour.keys("enter");
    tour.wait(&format!("site {name}"));

    tour.click(&format!("site {name}"));
    tour.wait("publish");
    tour.shot("detail");
    publish(&mut tour, &id, &format!("tour-{mark}-{}", now.as_secs()));
    share(&mut tour, &id);
    releases(&mut tour, &id);

    for view in ["mine", "published", "draft"] {
        tour.click(&format!("view {view}"));
    }
    tour.wait(&format!("site {name}"));
    tour.click("view all");
    tour.click("search");
    tour.write("zebra");
    tour.wait("empty");
    tour.keys("cmd-a backspace");
    tour.wait("template blank");
    tour.right_click(&format!("site {name}"));
    tour.click("trash-site");
    dialog(&mut tour, "confirm");
    tour.shot("trash");
    tour.click("confirm");
    tour.wait_gone(&format!("site {name}"));
    let left = call(&mut tour, "sites.project.list", json!({}));
    assert!(!ids(&left).contains(&made));

    // No administrator of the demo chose a company home.
    tour.update(|window, cx| ows_ui::open(Route::of(["company"]), window, cx));
    tour.wait("company-none");
    tour.shot("company-none");
}

/// Publishes the draft at an address of the tour's own.
fn publish(tour: &mut Tour, id: &str, address: &str) {
    tour.click("publish");
    dialog(tour, "review");
    tour.click("address");
    tour.keys("cmd-a");
    tour.write("Not an address");
    tour.wait("address-wrong");
    tour.shot("publish-wrong");
    tour.keys("cmd-a");
    tour.write(address);
    tour.wait_gone("address-wrong");
    tour.shot("publish");
    tour.click("confirm");
    tour.wait_gone("publish-dialog");
    let site = json!({ "site": id });
    let project = until(tour, "it is published", "sites.project.get", site, |site| {
        !site["published"].is_null()
    });
    assert_eq!(project["address"], address);
    let copied = tour.update(|_, cx| cx.read_from_clipboard().and_then(|copied| copied.text()));
    assert!(copied.is_some_and(|link| link.ends_with(&format!("/s/{address}"))));
    tour.wait("unpublish");
    tour.shot("published");
}

fn share(tour: &mut Tour, id: &str) {
    const ELENA: &str = "Elena Vance \u{b7} Demo";
    let input = json!({ "site": id });
    tour.click("share");
    dialog(tour, "add-published");
    tour.click("add-published");
    tour.write("el");
    tour.wait(&format!("found {ELENA}"));
    tour.click(&format!("found {ELENA}"));
    tour.click("send published");
    tour.wait(&format!("role published {ELENA}"));
    let of = |grants: &Value, kind: &str| {
        let grants = grants["grants"].as_array().unwrap().iter();
        grants.filter(|one| one["subject"]["kind"] == kind).count()
    };
    let access = call(tour, "sites.access.get", input.clone());
    assert_eq!(of(&access, "user"), 1);
    tour.shot("share");
    // Everyone in the organization, by the menu's keys: the second of its lines.
    tour.click("general published");
    tour.keys("down down enter");
    until(
        tour,
        "the organization sees it",
        "sites.access.get",
        input.clone(),
        |access| {
            let grants = access["grants"].as_array().unwrap().iter();
            grants
                .filter(|one| one["subject"]["kind"] == "members")
                .count()
                == 1
        },
    );
    tour.click(&format!("role published {ELENA}"));
    tour.keys("up enter");
    until(
        tour,
        "she is removed",
        "sites.access.get",
        input.clone(),
        |access| {
            let grants = access["grants"].as_array().unwrap().iter();
            grants
                .filter(|one| one["subject"]["kind"] == "user")
                .count()
                == 0
        },
    );
    tour.click("editors-publish");
    until(
        tour,
        "editors publish",
        "sites.project.get",
        input,
        |site| site["editorsPublish"] == true,
    );
    tour.shot("shared");
    tour.keys("escape");
    tour.wait_gone("access-dialog");
}

/// A second release, the first one again, a proposal that is accepted, and the end of publishing.
fn releases(tour: &mut Tour, id: &str) {
    let input = json!({ "site": id });
    let project = call(tour, "sites.project.get", input.clone());
    let review = json!({ "site": id, "publication": true });
    let review = call(tour, "sites.preview.create", review);
    let again = json!({
        "site": id, "address": project["address"], "review": review["publication"]["token"],
    });
    call(tour, "sites.release.publish", again);
    // The change comes from elsewhere, and shows by itself.
    tour.wait("restore 1");
    tour.shot("releases");
    tour.click("restore 1");
    until(
        tour,
        "it is restored",
        "sites.project.get",
        input.clone(),
        |site| site["published"]["restoredFrom"].is_string() || site["published"]["number"] == 3,
    );
    let items = json!([{ "label": "Home", "target": { "page": "index.html" } }]);
    let proposal = json!({ "site": id, "kind": "navigation", "content": { "items": items } });
    call(tour, "sites.proposal.create", proposal);
    tour.wait("accept navigation");
    tour.shot("proposal");
    tour.click("accept navigation");
    tour.wait_gone("accept navigation");
    let decided = call(tour, "sites.proposal.list", input.clone());
    assert_eq!(decided[0]["state"], "accepted");
    tour.click("unpublish");
    dialog(tour, "confirm");
    tour.click("confirm");
    until(
        tour,
        "it is taken down",
        "sites.project.get",
        input,
        |site| site["published"].is_null(),
    );
    tour.wait_gone("unpublish");
}

#[test]
#[ignore = "needs a workspace that runs"]
fn light_in_chinese() {
    walk("slack:light", Language::Chinese, "one");
}

#[test]
#[ignore = "needs a workspace that runs"]
fn dark_in_english() {
    walk("google:dark", Language::English, "two");
}
