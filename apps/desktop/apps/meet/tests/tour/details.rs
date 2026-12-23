//! A meeting's details: everything its host sets, its agenda, and what someone sees who is only invited.

use super::{
    Style, ask, begin, meeting, moment, open, prepared, press, reach, said, until_told, walks,
};
use ows_ui::tour::Tour;
use serde_json::{Value, json};
use std::time::Duration;

walks! {
    hosting: hosting_in_chinese, hosting_in_english;
    inviting: inviting_in_chinese, inviting_in_english;
    planning: planning_in_chinese, planning_in_english;
    invited: invited_in_chinese, invited_in_english;
    sending: sending_in_chinese, sending_in_english;
}

/// Waits until the meeting is as `told` says.
fn until_so(tour: &mut Tour, id: &str, told: impl Fn(&Value) -> bool) {
    until_told(
        tour,
        "meet.meeting.get",
        json!({ "meeting": id }),
        |answer| told(&answer["meeting"]),
    );
    moment(tour);
}

/// Turns a switch on and off again, and sees that the meeting followed.
fn turn(tour: &mut Tour, id: &str, name: &str, value: impl Fn(&Value) -> bool) {
    let before = value(&meeting(tour, id));
    reach(tour, "detail", name);
    for wanted in [!before, before] {
        tour.click(name);
        until_so(tour, id, |meeting| value(meeting) == wanted);
    }
}

/// What the host sets on a meeting that is planned.
fn hosting(style: Style) {
    let Some(id) = prepared("review") else {
        return;
    };
    let Some(mut tour) = begin(style) else {
        return;
    };
    open(&mut tour, &format!("join/{id}"));
    tour.wait("detail");
    press(&mut tour, "detail", "access");
    let restricted = format!("choose {}", said(style, "meet.host.access.restricted"));
    tour.wait(&restricted);
    tour.shot("access");
    tour.click(&restricted);
    until_so(&mut tour, &id, |meeting| meeting["access"] == "restricted");
    tour.click("access");
    let trusted = format!("choose {}", said(style, "meet.host.access.trusted"));
    tour.click(&trusted);
    until_so(&mut tour, &id, |meeting| meeting["access"] == "trusted");
    turn(&mut tour, &id, "guests", |meeting| {
        meeting["guests"] == true
    });
    turn(&mut tour, &id, "attending", |meeting| {
        meeting["allowAttendingAgents"] == true
    });
    // Notes, the video with them, and how good it is.
    let notes = |meeting: &Value| meeting["autoCapture"]["notes"] == true;
    if !notes(&meeting(&mut tour, &id)) {
        press(&mut tour, "detail", "notes");
        until_so(&mut tour, &id, notes);
    }
    press(&mut tour, "detail", "video");
    until_so(&mut tour, &id, |meeting| {
        meeting["autoCapture"]["recording"] == true
    });
    press(&mut tour, "detail", "capture-quality");
    let high = format!("choose {}", said(style, "meet.recording.quality.high"));
    tour.click(&high);
    until_so(&mut tour, &id, |meeting| {
        meeting["autoCapture"]["quality"] == "high"
    });
    tour.shot("notes-on");
    tour.click("video");
    until_so(&mut tour, &id, |meeting| {
        meeting["autoCapture"]["recording"] != true
    });
    tour.click("notes");
    until_so(&mut tour, &id, |meeting| !notes(meeting));
    // After the meeting, its minutes go to a conversation.
    press(&mut tour, "detail", "post-to");
    tour.click("choose Weekly briefing");
    until_so(&mut tour, &id, |meeting| {
        meeting["conversation"]["id"].is_string()
    });
    turn(&mut tour, &id, "review", |meeting| {
        meeting["postMinutes"]["reviewBeforePost"] != false
    });
    press(&mut tour, "detail", "share-access");
    let edits = format!("choose {}", said(style, "meet.afterMeeting.shareEditor"));
    tour.click(&edits);
    until_so(&mut tour, &id, |meeting| {
        meeting["postMinutes"]["share"] == "editor"
    });
    tour.shot("after-the-meeting");
    press(&mut tour, "detail", "post-to");
    let none = format!("choose {}", said(style, "meet.afterMeeting.noConversation"));
    tour.click(&none);
    until_so(&mut tour, &id, |meeting| meeting["conversation"].is_null());
}

/// Who comes: people of the workspace, guests by a link and by their address, and agents.
fn inviting(style: Style) {
    let Some(mut tour) = begin(style) else {
        return;
    };
    let title = "Tour of the invitations";
    let made = ask(&mut tour, "meet.meeting.create", json!({ "title": title }));
    let id = made["meeting"]["id"].as_str().unwrap().to_owned();
    open(&mut tour, &format!("join/{id}"));
    tour.wait("detail");
    let grace = "Grace Hopper";
    let choose = |tour: &mut Tour, what: &str| {
        tour.click(&format!("person {grace}"));
        tour.wait(what);
        moment(tour);
        tour.click(what);
    };
    tour.click("invite-people");
    tour.write("grace");
    moment(&mut tour);
    let found = tour
        .names()
        .into_iter()
        .find(|it| it.starts_with(&format!("found {grace}")));
    tour.click(&found.expect("Grace is found"));
    until_so(&mut tour, &id, |meeting| {
        meeting["invitees"].as_array().unwrap().len() == 1
    });
    tour.click(&format!("person {grace}"));
    tour.wait("cohost");
    tour.shot("person");
    tour.click("cohost");
    until_so(&mut tour, &id, |meeting| {
        meeting["cohosts"].as_array().unwrap().len() == 1
    });
    tour.shot("cohost");
    choose(&mut tour, "cohost");
    until_so(&mut tour, &id, |meeting| {
        meeting["cohosts"].as_array().unwrap().is_empty()
    });
    choose(&mut tour, "transfer");
    tour.wait("confirm");
    tour.shot("transfer");
    tour.keys("escape");
    tour.wait_gone("confirm");
    // A link for people without an account, and taking it back.
    press(&mut tour, "detail", "copy-guest");
    tour.wait("made-link");
    tour.shot("guest-link");
    // What says that it was copied lies over the place for a while.
    tour.pass(Duration::from_secs(6));
    press(&mut tour, "detail", "revoke-link");
    tour.wait("confirm");
    moment(&mut tour);
    tour.click("confirm");
    tour.wait_gone("made-link");
    tour.wait_gone("confirm");
    moment(&mut tour);
    // An invitation by address keeps the address with the meeting, and sends nothing while guests sign in.
    press(&mut tour, "detail", "external");
    tour.write("guest@partner.example");
    tour.click("invite-external");
    tour.wait("revoke guest@partner.example");
    tour.shot("external");
    tour.click("revoke guest@partner.example");
    if tour.sees("confirm") {
        tour.click("confirm");
    }
    tour.wait_gone("revoke guest@partner.example");
    tour.scroll("detail", -4000.);
    tour.wait(&format!("person {grace}"));
    choose(&mut tour, "uninvite");
    until_so(&mut tour, &id, |meeting| {
        meeting["invitees"].as_array().unwrap().is_empty()
    });
    tour.keys("escape");
    tour.wait_gone("detail");
}

/// The agenda: its goal, its items in their order, and what is put aside.
fn planning(style: Style) {
    let Some(mut tour) = begin(style) else {
        return;
    };
    let made = ask(
        &mut tour,
        "meet.meeting.create",
        json!({ "title": "Tour of the agenda" }),
    );
    let id = made["meeting"]["id"].as_str().unwrap().to_owned();
    let agenda = json!({ "meeting": id });
    let titles = |answer: &Value| -> Vec<String> {
        let items = answer["agenda"]["items"].as_array().unwrap().iter();
        items
            .map(|item| item["title"].as_str().unwrap().to_owned())
            .collect()
    };
    open(&mut tour, &format!("join/{id}"));
    tour.wait("detail");
    tour.click("tab agenda");
    tour.wait("goal");
    tour.click("goal");
    tour.write("Agree on the venue");
    tour.keys("enter");
    until_told(&mut tour, "meet.agenda.get", agenda.clone(), |answer| {
        answer["agenda"]["goal"] == "Agree on the venue"
    });
    for title in ["Offers", "Catering", "Travel"] {
        press(&mut tour, "detail", "item-title");
        tour.write(title);
        tour.keys("enter");
        until_told(&mut tour, "meet.agenda.get", agenda.clone(), |answer| {
            titles(answer).last().is_some_and(|last| last == title)
        });
        moment(&mut tour);
    }
    tour.shot("items");
    let up = tour
        .names()
        .into_iter()
        .rfind(|name| name.starts_with("up "));
    tour.click(&up.expect("an item to move"));
    until_told(&mut tour, "meet.agenda.get", agenda.clone(), |answer| {
        titles(answer) == ["Offers", "Travel", "Catering"]
            || titles(answer) == ["Catering", "Offers", "Travel"]
    });
    moment(&mut tour);
    let remove = tour
        .names()
        .into_iter()
        .find(|name| name.starts_with("remove "));
    tour.click(&remove.expect("an item to take out"));
    until_told(&mut tour, "meet.agenda.get", agenda.clone(), |answer| {
        titles(answer).len() == 2
    });
    // What was decided about an item, before the meeting and without it.
    moment(&mut tour);
    let record = tour
        .names()
        .into_iter()
        .find(|name| name.starts_with("record "));
    tour.click(&record.expect("an item to decide about"));
    tour.wait("outcome-text");
    moment(&mut tour);
    tour.click("outcome-text");
    tour.write("Take the second offer");
    tour.shot("deciding");
    tour.click("confirm");
    until_told(&mut tour, "meet.agenda.get", agenda.clone(), |answer| {
        answer.to_string().contains("Take the second offer")
    });
    tour.wait_gone("confirm");
    moment(&mut tour);
    press(&mut tour, "detail", "park");
    tour.write("Whether to stream it");
    tour.click("park-item");
    until_told(&mut tour, "meet.agenda.get", agenda, |answer| {
        answer["agenda"]["parked"].as_array().unwrap().len() == 1
    });
    tour.shot("planned");
}

/// A meeting that someone else hosts.
fn invited(style: Style) {
    let Some(id) = prepared("theirs") else {
        return;
    };
    let Some(mut tour) = begin(style) else {
        return;
    };
    open(&mut tour, &format!("join/{id}"));
    tour.wait("detail");
    moment(&mut tour);
    assert!(!tour.sees("access"), "only the host sets who may come in");
    tour.shot("invited");
    tour.click("tab agenda");
    moment(&mut tour);
    assert!(!tour.sees("item-title"), "only the host plans");
    tour.shot("invited-agenda");
}

/// The person's own agent goes in their place, with an update to read out.
fn sending(style: Style) {
    let Some(id) = prepared("theirs") else {
        return;
    };
    let Some(mut tour) = begin(style) else {
        return;
    };
    open(&mut tour, &format!("join/{id}"));
    tour.wait("detail");
    press(&mut tour, "detail", "agent-update");
    tour.write("The parser is done. The type checker needs one more week.");
    press(&mut tour, "detail", "send-agent");
    tour.wait("cancel-agent");
    tour.shot("agent-sent");
    tour.click("cancel-agent");
    tour.wait("send-agent");
}
