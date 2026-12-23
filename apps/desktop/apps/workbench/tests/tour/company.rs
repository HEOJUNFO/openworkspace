//! What others send: a mention in a conversation, a request to approve, and a group of one's own.

use super::*;
use ows_client::{Address, Client};
use serde_json::{Value, json};

/// The other person of the workspace, whose cookie lies beside the one of the tour.
fn grace(tour: &mut Tour) -> Api {
    let mine = std::env::var("OWS_TOUR_COOKIE").expect("a tour has a cookie");
    let cookie = std::path::Path::new(&mine).with_file_name("grace.cookie");
    let cookie = std::fs::read_to_string(cookie).expect("the other person's cookie");
    let address: Address = tour.update(|_, cx| Workspace::of(cx).api.address().clone());
    Api::with_cookie(&Client::default(), address, cookie.trim(), "en-US")
}
fn call(api: &Api, id: &str, input: Value) -> Value {
    api.call_value(id, &input).expect(id)
}
fn id_of(answer: &Value) -> String {
    answer["id"].as_str().expect("an id").to_owned()
}

#[test]
#[ignore = "needs a workspace to walk through"]
fn others_light_in_chinese() {
    others(LIGHT);
}
#[test]
#[ignore = "needs a workspace to walk through"]
fn others_dark_in_english() {
    others(DARK);
}
fn others(look: (&str, Language)) {
    let Some(mut tour) = open("workbench-others", look) else {
        return;
    };
    let tour = &mut tour;
    let (ada, grace) = (api(tour), grace(tour));
    let me = tour.update(|_, cx| Workspace::of(cx).me.user.id.clone());
    let (room, request, group) = (own("room"), own("request"), own("group"));

    let space = json!({ "kind": "space", "people": [me], "name": room });
    let space = id_of(&call(&grace, "chat.conversation.create", space));
    let mention = json!({ "kind": "person", "id": me, "resource": { "workspace": "default", "type": "chat.conversation", "id": space } });
    let message = json!({
        "conversation": space,
        "text": "@Ada Lovelace please look at the draft",
        "mentions": [{ "ref": mention, "start": 0, "length": 13 }],
    });
    call(&grace, "chat.message.send", message);

    let templates = call(&grace, "approvals.template.list", json!({}));
    let templates = templates["templates"].as_array().expect("templates");
    let template = templates
        .iter()
        .find(|one| one["slug"] == "contract-review");
    let form = json!({
        "templateId": id_of(template.expect("the template for contracts")),
        "title": request,
        "formValues": {
            "counterparty": "Workbench", "contractType": "NDA", "currency": "USD", "contractValue": 100,
            "effectiveDate": "2027-01-04", "summary": "For the tour of the workbench",
        },
    });
    let asked = call(&grace, "approvals.request.create", form);
    let asked = asked["id"]
        .as_str()
        .or_else(|| asked["request"]["id"].as_str());
    let asked = asked.expect("a request").to_owned();
    let made = call(&ada, "organization.group.create", json!({ "name": group }));

    let (told, waits) = (format!("message {room}"), format!("pending {request}"));
    tour.wait(&waits);
    tour.shot("approval");
    tour.click(&waits);
    assert!(led(tour).contains("#/approvals"));
    tour.click("only");
    tour.keys("down");
    tour.keys("down");
    tour.keys("enter");
    tour.pass(Duration::from_millis(300));
    tour.shot("only");
    tour.scroll("overview", 700.);
    tour.wait(&told);
    tour.shot("told");
    tour.click(&told);
    assert!(led(tour).contains(&space));
    tour.scroll("overview", 1400.);
    tour.wait(&format!("group {group}"));
    tour.shot("group");

    // Seen elsewhere, decided elsewhere: it no longer waits here.
    call(
        &ada,
        "approvals.request.decide",
        json!({ "id": asked, "decision": "approved" }),
    );
    tour.wait_gone(&waits);
    call(
        &grace,
        "chat.conversation.delete",
        json!({ "conversation": space }),
    );
    tour.wait_gone(&told);
    call(
        &ada,
        "organization.group.delete",
        json!({ "id": id_of(&made) }),
    );
    tour.shot("decided");
}

#[test]
#[ignore = "needs a workspace to walk through"]
fn narrow_light_in_chinese() {
    narrow(LIGHT);
}
#[test]
#[ignore = "needs a workspace to walk through"]
fn narrow_dark_in_english() {
    narrow(DARK);
}
/// In a small window the cards stand in one column.
fn narrow((look, language): (&str, Language)) {
    let entries = vec![ows_workbench::entry()];
    let Some(mut tour) = tour("workbench-narrow", look, language, (860., 700.), entries) else {
        return;
    };
    tour.wait("metric drive");
    tour.wait("refresh");
    tour.shot("top");
    tour.scroll("overview", 900.);
    tour.pass(Duration::from_millis(200));
    tour.shot("middle");
    tour.scroll("overview", 5000.);
    tour.wait("groups");
    tour.shot("end");
    go(&mut tour, "#/workbench?view=management");
    tour.wait("refresh");
    tour.shot("duties");
}
