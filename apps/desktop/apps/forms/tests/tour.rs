//! The forms, walked through as a person: `OWS_TOUR=… OWS_TOUR_COOKIE=… cargo test -p ows-forms --test tour -- --ignored`.
//! What the page draws is in `pages.rs`, which needs a real window.

use ows_client::Api;
use ows_shell::testing::tour;
use ows_ui::{Language, Workspace, tour::Tour};
use serde_json::{Value, json};

fn call(tour: &mut Tour, id: &str, input: Value) -> Value {
    let api: Api = tour.update(|_, cx| Workspace::of(cx).api.clone());
    api.call_value(id, &input)
        .unwrap_or_else(|error| panic!("{id}: {error}"))
}
fn form(tour: &mut Tour, title: &str) -> Option<Value> {
    let answer = call(tour, "forms.form.list", json!({}));
    let forms = answer["forms"].as_array().unwrap();
    forms.iter().find(|form| form["title"] == title).cloned()
}
fn trash(tour: &mut Tour, file: &str) {
    call(tour, "drive.file.trash", json!({ "id": file }));
}
/// Goes back to the forms from one that was opened.
fn home(tour: &mut Tour) {
    tour.update(|window, cx| ows_ui::open(ows_ui::Route::of(["forms"]), window, cx));
    tour.wait("view all");
}

fn walk(look: &str, language: Language, mark: &str) {
    let entries = vec![ows_forms::entry()];
    let Some(mut tour) = tour("forms", look, language, (1280., 800.), entries) else {
        return;
    };
    let now = std::time::SystemTime::UNIX_EPOCH.elapsed().unwrap();
    let name = format!("Forms {mark} {}", now.as_secs());
    home(&mut tour);
    tour.wait("template blank");
    tour.wait("template event-registration");
    tour.shot("home");
    tour.click("gallery");
    tour.wait("template travel-signup");
    tour.shot("gallery");

    // A form out of a template opens in the page; its name is given here.
    let known: Vec<_> = call(&mut tour, "forms.form.list", json!({}))["forms"]
        .as_array()
        .unwrap()
        .iter()
        .map(|form| form["id"].clone())
        .collect();
    tour.click("template travel-signup");
    tour.wait("form");
    let made = call(&mut tour, "forms.form.list", json!({}))["forms"]
        .as_array()
        .unwrap()
        .iter()
        .find(|form| !known.contains(&form["id"]))
        .cloned()
        .expect("a new form");
    assert_eq!(made["status"], "draft");
    let base = made["baseFileId"].as_str().unwrap().to_owned();
    let title = made["title"].as_str().unwrap().to_owned();
    home(&mut tour);
    tour.click("gallery");
    tour.wait(&format!("form {title}"));
    tour.right_click(&format!("form {title}"));
    tour.wait("rename-form");
    tour.shot("menu");
    tour.click("rename-form");
    tour.wait("confirm");
    tour.keys("cmd-a");
    tour.write(&name);
    tour.shot("rename");
    tour.keys("enter");
    tour.wait(&format!("form {name}"));
    assert!(form(&mut tour, &name).is_some());

    publish(&mut tour, &name);
    views(&mut tour, &name);
    let second = from_table(&mut tour, &base, &format!("{name} b"));

    for title in [format!("{name} b"), name] {
        tour.right_click(&format!("form {title}"));
        tour.click("delete-form");
        tour.wait("confirm");
        tour.shot("delete");
        tour.click("confirm");
        tour.wait_gone(&format!("form {title}"));
        assert!(form(&mut tour, &title).is_none());
    }
    trash(&mut tour, &base);
    if second != base {
        trash(&mut tour, &second);
    }
}

/// Publishes for chosen people, then for everyone, and closes the form again.
fn publish(tour: &mut Tour, name: &str) {
    let open = |tour: &mut Tour| {
        tour.right_click(&format!("form {name}"));
        tour.click("publish-form");
        tour.wait("audience organization");
    };
    let state = |tour: &mut Tour| form(tour, name).unwrap()["status"].clone();
    open(tour);
    tour.shot("publish");
    tour.click("audience users");
    tour.click("confirm");
    tour.wait("nobody");
    assert_eq!(state(tour), "draft", "nobody was chosen");
    tour.click("people");
    tour.write("el");
    tour.wait("found Elena Vance \u{b7} Demo");
    tour.click("found Elena Vance \u{b7} Demo");
    tour.wait_gone("nobody");
    tour.shot("publish-people");
    tour.click("confirm");
    tour.wait_gone("publish");
    let at = tour.until("the form is published", |cx| {
        let api = Workspace::of(cx).api.clone();
        let answer = api.call_value("forms.form.list", &json!({})).ok()?;
        let forms = answer["forms"].as_array()?;
        let form = forms.iter().find(|form| form["title"] == name)?;
        (form["status"] == "published").then(|| form["id"].as_str().unwrap().to_owned())
    });
    let read = call(tour, "forms.form.get", json!({ "id": at }));
    let audience = &read["form"]["publishing"]["audience"];
    assert_eq!(audience["kind"], "users");
    assert_eq!(audience["userIds"].as_array().map(Vec::len), Some(1));
    let copied = tour.update(|_, cx| cx.read_from_clipboard().and_then(|copied| copied.text()));
    assert!(copied.is_some_and(|link| link.ends_with(&format!("#/forms/{at}/respond"))));

    open(tour);
    // Who was chosen is named, though the form keeps only an id.
    tour.wait("chosen Elena Vance \u{b7} Demo");
    tour.shot("published");
    tour.click("accepting");
    tour.until("no more answers", |cx| {
        let api = Workspace::of(cx).api.clone();
        let read = api
            .call_value("forms.form.get", &json!({ "id": at }))
            .ok()?;
        (read["form"]["publishing"]["acceptingResponses"] == false).then_some(())
    });
    tour.click("close-form");
    tour.wait_gone("publish");
    tour.until("the form is closed", |cx| {
        let api = Workspace::of(cx).api.clone();
        let read = api
            .call_value("forms.form.get", &json!({ "id": at }))
            .ok()?;
        (read["form"]["status"] == "closed").then_some(())
    });
}

fn views(tour: &mut Tour, name: &str) {
    for view in ["editor", "closed"] {
        tour.click(&format!("view {view}"));
        tour.wait(&format!("form {name}"));
    }
    tour.shot("closed");
    tour.click("view draft");
    tour.wait_gone(&format!("form {name}"));
    tour.click("view all");
    tour.click("search");
    tour.write("zebra");
    tour.wait("empty");
    tour.shot("none-found");
    tour.keys("cmd-a backspace");
    tour.wait("template blank");
}

/// A second form for the table of the first. Answers the file its answers go to.
fn from_table(tour: &mut Tour, base: &str, name: &str) -> String {
    let file = call(tour, "drive.file.versions", json!({ "id": base }))["fileName"]
        .as_str()
        .unwrap()
        .to_owned();
    tour.click("from-table");
    tour.wait(&format!("base {file}"));
    tour.shot("tables");
    tour.click("search-fields");
    tour.write(&file);
    tour.wait(&format!("base {file}"));
    tour.click(&format!("base {file}"));
    tour.wait("every");
    tour.click("every");
    tour.click("form-title");
    tour.keys("cmd-a");
    tour.write(name);
    tour.shot("fields");
    tour.click("confirm");
    tour.wait("form");
    let made = form(tour, name).expect("the second form");
    let read = call(tour, "forms.form.get", json!({ "id": made["id"] }));
    let questions = read["form"]["questions"].as_array().unwrap();
    assert!(!questions.is_empty());
    assert!(questions.iter().all(|one| one["linkedField"] == true));
    home(tour);
    tour.wait(&format!("form {name}"));
    made["baseFileId"].as_str().unwrap().to_owned()
}

/// A model drafts a form, for a workspace that has one; where it has none, there is no button for it.
fn drafted(look: &str, language: Language) {
    let entries = vec![ows_forms::entry()];
    let Some(mut tour) = tour("forms", look, language, (1280., 800.), entries) else {
        return;
    };
    home(&mut tour);
    tour.wait("template event-registration");
    let offered = tour.update(|_, cx| {
        let api = Workspace::of(cx).api.clone();
        let path = "/workspace-api/capabilities?availability=forms.ai.draft";
        api.get::<Value>(path).unwrap()[0]["availability"]["state"] == "ready"
    });
    if !offered {
        assert!(!tour.sees("draft"));
        return;
    }
    tour.wait("draft");
    tour.click("draft");
    tour.wait("prompt");
    tour.click("prompt");
    tour.write("Five questions about a workshop");
    tour.click("generate");
    tour.wait("drafted");
    tour.shot("drafted");
    tour.click("confirm");
    tour.wait("form");
    let forms = call(&mut tour, "forms.form.list", json!({}));
    let mut forms = forms["forms"].as_array().unwrap().clone();
    forms.sort_by_key(|form| std::cmp::Reverse(form["createdAt"].as_i64()));
    let made = &forms[0];
    call(&mut tour, "forms.form.delete", json!({ "id": made["id"] }));
    trash(&mut tour, made["baseFileId"].as_str().unwrap());
}

#[test]
#[ignore = "needs a workspace that runs"]
fn drafted_by_a_model() {
    drafted("slack:light", Language::Chinese);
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
