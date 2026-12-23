//! What reaches outside: a flow described in words, the person's connections, and a webhook that starts a flow. The
//! services are stand-ins beside the workspace, named by `OWS_TOUR_MODEL` and `OWS_TOUR_SERVICE`.

use crate::{Server, begin, choose, edit, fill, go, needs, own_name, saved};
use base64::prelude::*;
use ows_client::{Address, Api, Client};
use ows_ui::{Language, tour::Tour};
use ring::hmac;
use serde_json::{Value, json};
use std::{
    io::{Read, Write},
    net::TcpStream,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

/// Tells the stand-in for a model what to answer next.
fn answers(model: &str, responses: &Value) {
    let address = Address::parse(model).expect("OWS_TOUR_MODEL is an address");
    let stub = Api::with_cookie(&Client::default(), address.unencrypted(), "", "en-US");
    let script = json!({ "model": "gpt-4.1", "responses": responses });
    stub.post::<Value>("/stub/script", &script)
        .expect("the stand-in takes a script");
}

/// Where a service of this computer sends the browser on to.
fn sent_on(address: &str) -> String {
    let rest = address.strip_prefix("http://").expect("a plain address");
    let (host, path) = rest.split_once('/').expect("a path");
    let mut stream = TcpStream::connect(host).expect("the service answers");
    write!(
        stream,
        "GET /{path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n"
    )
    .unwrap();
    let mut answer = String::new();
    stream.read_to_string(&mut answer).unwrap();
    let to = answer.lines().find_map(|line| {
        let (name, to) = line.split_once(": ")?;
        name.eq_ignore_ascii_case("location").then(|| to.to_owned())
    });
    to.unwrap_or_else(|| panic!("no redirection: {answer}"))
}
fn part(address: &str, name: &str) -> String {
    let (_, query) = address.split_once('?').expect("a query");
    let mut parts = query.split('&').filter_map(|part| part.split_once('='));
    let part = parts.find(|(key, _)| *key == name);
    part.unwrap_or_else(|| panic!("no {name}")).1.to_owned()
}

fn words(look: &str, language: Language) {
    let Some(model) = needs("flows-words", look, "OWS_TOUR_MODEL") else {
        return;
    };
    let name = own_name("words");
    let plan = json!({
        "name": name,
        "starter": { "kind": "event", "event": "files.file.created" },
        "steps": [
            { "kind": "step", "name": "extract", "function": "automation.ai.extract", "input": {
                "text": "${ $workflow.input[0].data.name }", "fields": { "amount": { "type": "number" } } } },
            { "kind": "checkIf", "when": "${ $context.extract.values.amount > 1000 }",
                "yes": { "label": "Over 1,000", "steps": [{ "kind": "step", "name": "task", "function": "todos.item.create", "input": { "title": "Look at it" } }] },
                "otherwise": { "label": "Otherwise", "steps": [] } },
        ],
    });
    answers(&model, &json!([{ "text": plan.to_string() }]));
    let Some(mut tour) = begin("flows-words", look, language) else {
        return;
    };
    tour.wait("description");
    tour.click("description");
    tour.write(
        "When a file with an invoice arrives, find its amount and make a to-do if it is over 1,000",
    );
    tour.pass(Duration::from_millis(400));
    tour.shot("described");
    tour.wait("describe");
    tour.click("describe");
    tour.wait("flow-name");
    saved(&mut tour);
    tour.shot("drafted");
    // What fits next, for a goal said in words.
    let suggestions =
        json!({ "suggestions": [{ "id": "chat.flowmessage.send", "reason": "Tells the team" }] });
    answers(&model, &json!([{ "text": suggestions.to_string() }]));
    tour.click("place /do#2");
    tour.wait("suggest");
    tour.click("suggest");
    tour.wait("goal");
    tour.write("Tell the team about it");
    tour.click("send-goal");
    tour.wait("entry chat.flowmessage.send");
    tour.pass(Duration::from_millis(600));
    tour.shot("suggested");
    let server = Server::new();
    let (id, _, _) = server.definition(&name);
    server.remove(&id);
}

fn connections(look: &str, language: Language) {
    if needs("flows-connections", look, "OWS_TOUR_SERVICE").is_none() {
        return;
    }
    let Some(mut tour) = begin("flows-connections", look, language) else {
        return;
    };
    let server = Server::new();
    go(&mut tour, ["flows", "connections", "catalog"]);
    tour.wait("connect Sales Cloud");
    tour.shot("offered");
    tour.opened();
    tour.click("connect Sales Cloud");
    tour.pass(Duration::from_millis(1200));
    tour.shot("signing-in");
    let address = tour.opened().pop().expect("the browser signs in");
    let back = sent_on(&format!("{address}&user=ada"));
    server.call(
        "automation.connector.finish",
        json!({ "state": part(&back, "state"), "code": part(&back, "code") }),
    );
    go(&mut tour, ["flows", "connections", "mine"]);
    tour.wait("check Sales Cloud");
    tour.shot("connected");
    tour.click("check Sales Cloud");
    tour.pass(Duration::from_millis(1200));
    tour.shot("checked");
    // A step that reads through it.
    let steps = json!([
        { "read": { "call": "automation.connection.read:1@default", "with": {} } },
        { "order": { "call": "automation.connection.call:1@default", "with": {} } },
    ]);
    let id = server.flow(&own_name("connections"), json!({}), steps);
    go(&mut tour, ["flows", "f", &id]);
    tour.wait("step read");
    tour.click("step read");
    tour.pass(Duration::from_millis(900));
    tour.shot("step-read");
    tour.click("step order");
    tour.pass(Duration::from_millis(900));
    choose(&mut tour, "/do/1/order/with/connection", "Warehouse");
    tour.pass(Duration::from_millis(500));
    tour.shot("step-service");
    server.remove(&id);
    go(&mut tour, ["flows", "connections", "mine"]);
    tour.wait("disconnect Sales Cloud");
    tour.click("disconnect Sales Cloud");
    tour.pass(Duration::from_millis(900));
    if tour.sees("confirm") {
        tour.shot("disconnect");
        tour.click("confirm");
    }
    tour.wait("connect Sales Cloud");
    tour.shot("disconnected");
}

fn webhook(look: &str, language: Language) {
    let Some(mut tour) = begin("flows-webhook", look, language) else {
        return;
    };
    let name = edit::make(&mut tour, "webhook");
    let kind = language.text("flows.starter.incomingWebhook");
    choose(&mut tour, "starter-kind", &kind);
    tour.wait("payload-schema");
    let schema =
        r#"{"type":"object","properties":{"amount":{"type":"number"}},"required":["amount"]}"#;
    fill(&mut tour, "payload-schema", schema);
    saved(&mut tour);
    tour.scroll("panel", 900.);
    tour.wait("save-webhook");
    tour.shot("filled");
    tour.click("save-webhook");
    tour.wait("copy-secret");
    tour.pass(Duration::from_millis(900));
    tour.shot("made");
    tour.click("copy-url");
    let address = copied(&mut tour);
    tour.click("copy-secret");
    let secret = copied(&mut tour);
    tour.click("dismiss-secret");
    tour.wait_gone("copy-secret");
    edit::add(&mut tour, "/do#0", "", "todos.item.create");
    let title = "/do/0/itemCreate/with/title";
    let task = format!("{name}: pay ");
    fill(&mut tour, title, &task);
    tour.click(&format!("variable {title}"));
    tour.pass(Duration::from_millis(500));
    tour.shot("payload");
    tour.keys("enter");
    saved(&mut tour);
    tour.click("turn");
    tour.pass(Duration::from_millis(1500));
    // Another service calls it: signed it starts a run, unsigned it is refused.
    assert_eq!(deliver(&address, &secret, r#"{"amount":12}"#), "202");
    assert_eq!(deliver(&address, "whsec_AAAA", r#"{"amount":12}"#), "401");
    tour.click("runs");
    tour.pass(Duration::from_millis(2500));
    tour.shot("came");
    let server = Server::new();
    let (id, revision, _) = server.definition(&name);
    let checked = server.call(
        "automation.flow.verify",
        json!({ "id": id, "revision": revision }),
    );
    assert_eq!(checked["findings"], json!([]), "{checked}");
    tour.click("step starter");
    tour.wait("rotate-secret");
    tour.click("rotate-secret");
    tour.pass(Duration::from_millis(900));
    tour.shot("rotated");
    tour.scroll("panel", 1200.);
    tour.wait("remove-webhook");
    tour.click("remove-webhook");
    tour.pass(Duration::from_millis(500));
    tour.shot("remove");
    tour.click("confirm");
    tour.wait("save-webhook");
    saved(&mut tour);
    tour.shot("removed");
    server.remove(&id);
    assert_eq!(server.tasks(&task).len(), 1, "the signed call made a to-do");
    server.forget_tasks(&task);
}

/// What was copied for the person to paste elsewhere.
fn copied(tour: &mut Tour) -> String {
    let copied = tour.update(|_, cx| cx.read_from_clipboard());
    copied
        .and_then(|item| item.text())
        .expect("something copied")
}
/// Calls a webhook as the Standard Webhooks say, and answers how it was received.
fn deliver(address: &str, secret: &str, body: &str) -> String {
    let (host, path) = address
        .strip_prefix("http://")
        .and_then(|rest| rest.split_once('/'))
        .expect("an address of this computer");
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let (id, at) = (format!("tour_{}", now.as_nanos()), now.as_secs());
    let key = BASE64_STANDARD.decode(secret.trim_start_matches("whsec_"));
    let key = hmac::Key::new(hmac::HMAC_SHA256, &key.expect("a secret"));
    let signature = hmac::sign(&key, format!("{id}.{at}.{body}").as_bytes());
    let signature = BASE64_STANDARD.encode(signature);
    let mut stream = TcpStream::connect(host).expect("the workspace answers");
    write!(
        stream,
        "POST /{path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\nContent-Type: application/json\r\n\
         webhook-id: {id}\r\nwebhook-timestamp: {at}\r\nwebhook-signature: v1,{signature}\r\n\
         Content-Length: {}\r\n\r\n{body}",
        body.len()
    )
    .unwrap();
    let mut answer = String::new();
    stream.read_to_string(&mut answer).unwrap();
    let status = answer.split(' ').nth(1);
    status.unwrap_or_default().to_owned()
}

walks!(words, connections, webhook);
