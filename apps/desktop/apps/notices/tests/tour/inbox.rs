//! The list: what is new, what is to be done, what was put aside, and everything one can do with an entry.

use super::*;

/// What asks for nothing: it stays in the list and never comes up as a card.
fn news(title: &str) -> Value {
    json!({
        "kind": "notifications.digest", "title": title, "level": "P3", "decision": false,
        "body": "Five documents changed since yesterday.",
    })
}
/// What asks for a decision, with everything a decision needs.
fn decision(title: &str, level: &str) -> Value {
    let act = |id: &str, label: &str, primary: bool| {
        json!({
            "id": id, "label": label, "capability": "notifications.attention.act",
            "fingerprint": format!("tour-{id}"), "primary": primary,
        })
    };
    json!({
        "kind": "admin.incident", "title": title, "level": level, "decision": true,
        "levelReason": "A customer waits for it.",
        "body": "The export to the customer stopped twice this morning.",
        "account": "The export stopped because the target folder is full. Two files of 48 are missing.",
        "facts": {
            "kind": "request", "summaryLines": ["Two files are missing", "The customer was told"],
            "outsideRecipients": ["mara@example.com"], "outsideOrg": true, "affectedPeopleCount": 3,
        },
        "evidence": [
            { "label": "The run at 09:12", "link": "/#/flows", "checkResult": "46 of 48 files", "status": "warning" },
            { "label": "The folder's size", "status": "ok" },
        ],
        "secondLevelLinks": [{ "kind": "flow", "label": "Open the flow", "href": "/#/flows" }],
        "actions": [act("confirm", "Approve", true), act("decline", "Decline", false)],
        "canUndo": false,
    })
}

fn list(how: How) {
    let Some(mut tour) = open_at("notices-list", how, "#/notifications") else {
        return;
    };
    let tour = &mut tour;
    let (ada, mut made) = (api(tour), Made::default());
    let ids = ["first", "second", "third"].map(|name| tell(&ada, &mut made, news(&own(name))));
    let row = |at: usize| format!("notice {}", ids[at]);
    let act = |what: &str, at: usize| format!("{what} {}", ids[at]);
    // It comes by itself.
    tour.wait(&row(2));
    tour.shot("all");

    let is_read = |at: usize| item(&ada, &ids[at])["readAt"].is_number();
    tour.hover(&row(0));
    tour.wait(&act("read", 0));
    tour.shot("hovered");
    tour.click(&act("read", 0));
    settle(tour, "read", || is_read(0));
    tour.hover(&row(0));
    tour.wait(&act("unread", 0));
    tour.click(&act("unread", 0));
    settle(tour, "unread", || !is_read(0));

    // Put aside, taken back at once, and put aside again.
    let state = |at: usize| text(&item(&ada, &ids[at]), "state");
    tour.hover(&row(1));
    tour.wait(&act("dismiss", 1));
    tour.click(&act("dismiss", 1));
    tour.wait("toast-action");
    tour.shot("dismissed");
    settle(tour, "dismissed", || state(1) == "dismissed");
    tour.click("toast-action");
    settle(tour, "restored", || state(1) != "dismissed");
    tour.wait(&row(1));
    tour.pass(Duration::from_millis(400));
    tour.hover(&row(1));
    tour.wait(&act("dismiss", 1));
    tour.click(&act("dismiss", 1));
    settle(tour, "dismissed again", || state(1) == "dismissed");

    tour.click("list dismissed");
    tour.wait(&row(1));
    tour.hover(&row(1));
    tour.wait(&act("restore", 1));
    tour.shot("list-dismissed");
    tour.click(&act("restore", 1));
    settle(tour, "restored", || state(1) != "dismissed");

    tour.click("list unread");
    tour.wait(&row(2));
    tour.shot("list-unread");
    // The keyboard: down to the first, and in.
    tour.keys("down");
    tour.keys("down");
    tour.keys("up");
    tour.shot("keyboard");

    tour.click("list all");
    tour.wait(&row(2));
    tour.hover(&row(2));
    tour.wait(&act("remove", 2));
    tour.click(&act("remove", 2));
    tour.wait_gone(&row(2));
    let gone = json!({ "id": ids[2] });
    let gone = ada.call_value("notifications.attention.get", &gone);
    assert!(gone.is_err(), "what was removed is gone");
}
#[test]
#[ignore = "needs a workspace that runs"]
fn list_light_in_chinese() {
    list(LIGHT);
}
#[test]
#[ignore = "needs a workspace that runs"]
fn list_dark_in_english() {
    list(DARK);
}

/// One entry in full: read, asked about, put off, handed over, decided.
fn details(how: How) {
    let Some((_, grace)) = other() else { return };
    let Some(mut tour) = open_at("notices-details", how, "#/notifications?status=todo") else {
        return;
    };
    let tour = &mut tour;
    let (ada, mut made) = (api(tour), Made::default());
    let ids = ["export", "import", "report", "backup"]
        .map(|name| tell(&ada, &mut made, decision(&own(name), "P2")));
    for _ in &ids {
        put_away(tour);
    }
    let row = |at: usize| format!("notice {}", ids[at]);
    let state = |at: usize| text(&item(&ada, &ids[at]), "state");
    tour.wait(&row(3));
    tour.shot("todo");
    tour.click(&row(0));
    tour.wait("action confirm");
    tour.shot("details");
    tour.scroll("details", 600.);
    tour.shot("details-below");
    tour.scroll("details", -2000.);
    tour.click("action confirm");
    tour.wait_gone("details");
    settle(tour, "decided", || state(0) == "decided");
    tour.shot("decided");
    assert_eq!(item(&ada, &ids[0])["decidedAction"], "confirm");
    assert_eq!(item(&ada, &ids[0])["decidedVia"], "panel");

    tour.click(&row(1));
    tour.wait("ask-changes");
    tour.click("ask-changes");
    tour.wait("changes");
    tour.write("Please name the two files.");
    tour.shot("changes");
    tour.click("send-changes");
    tour.wait_gone("details");
    settle(tour, "changes asked", || {
        item(&ada, &ids[1])["decidedAction"] == "ask_changes"
    });

    tour.click(&row(2));
    tour.wait("later");
    tour.click("later");
    tour.wait("later 60");
    tour.shot("later");
    tour.click("later 60");
    tour.wait_gone("details");
    settle(tour, "put off", || state(2) == "snoozed");

    tour.click(&row(3));
    tour.wait("hand-over");
    tour.click("hand-over");
    tour.wait("hand-over-to");
    tour.write("Grace");
    tour.wait("found Grace Hopper");
    tour.shot("people");
    tour.click("found Grace Hopper");
    tour.click("hand-over-note");
    tour.write("You know this customer.");
    tour.shot("hand-over");
    tour.click("confirm-hand-over");
    tour.wait_gone("details");
    settle(tour, "handed over", || {
        item(&ada, &ids[3]).to_string().contains(&grace)
    });
    tour.click("list done");
    tour.wait(&row(0));
    tour.shot("done");
}
#[test]
#[ignore = "needs a workspace that runs"]
fn details_light_in_chinese() {
    details(LIGHT);
}
#[test]
#[ignore = "needs a workspace that runs"]
fn details_dark_in_english() {
    details(DARK);
}

/// Everything at once: a summary of what was not looked at, and all of it read.
fn together(how: How) {
    let Some(mut tour) = open_at("notices-together", how, "#/notifications") else {
        return;
    };
    let tour = &mut tour;
    let (ada, mut made) = (api(tour), Made::default());
    let id = tell(&ada, &mut made, news(&own("news")));
    tour.wait(&format!("notice {id}"));
    tour.click("more-actions");
    tour.wait("digest");
    tour.pass(Duration::from_millis(300));
    tour.shot("menu");
    tour.click("digest");
    tour.pass(Duration::from_millis(900));
    tour.shot("digest");
    let all = json!({ "status": "all", "limit": 100 });
    let list = ask(&ada, "notifications.attention.list", all);
    for item in list["items"].as_array().into_iter().flatten() {
        if item["kind"] == "notifications.digest" && item["at"].as_i64() > Some(0) {
            made.notice(&ada, &text(item, "id"));
        }
    }
    tour.click("read-all");
    settle(tour, "all read", || {
        ask(&ada, "notifications.notification.count", json!({}))["unread"] == 0
    });
    tour.pass(Duration::from_millis(300));
    tour.shot("read");
}
#[test]
#[ignore = "needs a workspace that runs"]
fn together_light_in_chinese() {
    together(LIGHT);
}
#[test]
#[ignore = "needs a workspace that runs"]
fn together_dark_in_english() {
    together(DARK);
}

pub fn urgent(title: &str, level: &str) -> Value {
    decision(title, level)
}
/// A decision that can be taken back and stays inside, so that it may be taken on the card itself.
pub fn easy(title: &str, level: &str) -> Value {
    let mut decision = decision(title, level);
    decision["canUndo"] = true.into();
    decision["facts"] = json!({ "kind": "request", "summaryLines": ["Two files are missing"] });
    decision
}
