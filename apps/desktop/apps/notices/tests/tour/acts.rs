//! A program asks before it acts for a person: they see what exactly will be done, and only then it is.

use super::*;

/// The person's own rule for what an agent or a program changes in the workspace.
const CHANGES: &str = "copilot.agentWriteActions";
const MAILBOX: &str = "alice@openworkspace.test";

/// The request the workspace made of an act it held.
fn held(capability: &str, input: &Value) -> String {
    let (state, answer) = program(capability, input).expect("a program");
    assert_eq!(state, 403, "{answer}");
    text(&answer["detail"]["request"], "id")
}

/// A message to someone outside.
fn mail(how: How) {
    let Some(mut tour) = open("notices-mail", how) else {
        return;
    };
    let tour = &mut tour;
    let (ada, mut made) = (api(tour), Made::default());
    let subject = own("offer");
    let input = json!({
        "mailbox": MAILBOX, "to": ["bob@openworkspace.test"], "cc": ["mara@example.com"], "subject": subject,
        "text": "Hello Bob,\n\nhere is the offer we spoke of. It holds until the end of January.\n\nAda",
    });
    let Some((403, _)) = program("mail.message.send", &input) else {
        return;
    };
    let id = held("mail.message.send", &input);
    forget(&ada, &mut made, &id);
    put_away(tour);
    go(tour, &format!("#/requests/{id}"));
    tour.wait("approve");
    tour.shot("asked");
    tour.click("approve");
    tour.wait("state approved");
    tour.shot("approved");
    assert_eq!(request(&ada, &id)["state"], "approved");
    // The program says the same again, and now it is done.
    let (state, answer) = program("mail.message.send", &input).expect("a program");
    assert_eq!(state, 200, "{answer}");
    // The server that stands in for mail delivers inside and sends nothing outside.
    assert_eq!(answer["state"], "partial");
}
#[test]
#[ignore = "needs a workspace that runs"]
fn mail_light_in_chinese() {
    mail(LIGHT);
}
#[test]
#[ignore = "needs a workspace that runs"]
fn mail_dark_in_english() {
    mail(DARK);
}

/// An event with a guest, its new time, and its end.
fn event(how: How) {
    let Some((grace, guest)) = other() else {
        return;
    };
    let Some(mut tour) = open("notices-event", how) else {
        return;
    };
    let tour = &mut tour;
    let (ada, mut made) = (api(tour), Made::default());
    let title = own("review");
    let time = |from: &str, to: &str| {
        let at = |hour: &str| format!("2027-01-12T{hour}:00");
        json!({ "kind": "zoned", "timeZone": "Asia/Tokyo", "start": at(from), "end": at(to) })
    };
    let input = json!({
        "title": title, "time": time("10:00", "11:00"), "attendees": [guest], "location": "Room 4",
        "description": "Bring the numbers of the last quarter.",
    });
    let Some((403, _)) = program("calendar.event.create", &input) else {
        return;
    };
    let id = held("calendar.event.create", &input);
    forget(&ada, &mut made, &id);
    put_away(tour);
    go(tour, &format!("#/requests/{id}"));
    tour.wait("approve");
    tour.shot("new");
    tour.click("approve");
    tour.wait("state approved");
    let (state, answer) = program("calendar.event.create", &input).expect("a program");
    assert_eq!(state, 200, "{answer}");
    let event = text(&answer, "id");
    made.then(&ada, "calendar.event.delete", json!({ "event": event }));
    assert_eq!(answer["title"], title);

    // Another time: both are shown, and it is declined. The person wants to be asked before anything is changed.
    let rules = ask(&ada, "copilot.policy.get", json!({}));
    let mut rules = rules.as_array().into_iter().flatten();
    let before = rules.find(|rule| rule["key"] == CHANGES);
    let before = before.expect("the rule for changes");
    let rule = |value: Value, now: &Value| {
        let version = &now["version"];
        json!({ "key": CHANGES, "value": value, "expectedVersion": version })
    };
    let set = "copilot.policy.update";
    let now = ask(&ada, set, rule(json!("ask"), before));
    made.then(&ada, set, rule(before["own"].clone(), &now));
    let input = json!({
        "event": event, "expectedVersion": answer["version"], "time": time("15:00", "16:30"),
    });
    let id = held("calendar.event.update", &input);
    forget(&ada, &mut made, &id);
    put_away(tour);
    go(tour, &format!("#/requests/{id}"));
    tour.wait("decline");
    tour.shot("moved");
    tour.click("decline");
    tour.wait("state declined");
    let now = ask(&grace, "calendar.event.get", json!({ "event": event }));
    assert!(now["time"]["start"].as_str().unwrap().contains("T10:00"));

    let input = json!({ "event": event });
    let id = held("calendar.event.delete", &input);
    forget(&ada, &mut made, &id);
    put_away(tour);
    go(tour, &format!("#/requests/{id}"));
    tour.wait("decline");
    tour.shot("deleted");
    tour.click("decline");
    tour.wait("state declined");
    let gone = ada.call_value("calendar.event.get", &json!({ "event": event }));
    assert!(gone.is_ok(), "what was declined is not done");
}
#[test]
#[ignore = "needs a workspace that runs"]
fn event_light_in_chinese() {
    event(LIGHT);
}
#[test]
#[ignore = "needs a workspace that runs"]
fn event_dark_in_english() {
    event(DARK);
}
