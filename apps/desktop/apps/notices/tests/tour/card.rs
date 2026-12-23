//! The card that comes up by itself, whichever app is open.

use super::{
    inbox::{easy, urgent},
    *,
};

/// What is urgent stays until something is done with it.
fn urgency(how: How) {
    let Some(mut tour) = open("notices-urgent", how) else {
        return;
    };
    let tour = &mut tour;
    let (ada, mut made) = (api(tour), Made::default());
    let id = tell(&ada, &mut made, urgent(&own("export"), "P0"));
    tour.wait("card P0");
    tour.shot("urgent");
    // Escape does not put it away.
    tour.keys("escape");
    tour.pass(Duration::from_millis(300));
    assert!(tour.sees("card P0"));
    tour.click("card-details");
    tour.wait("action confirm");
    tour.shot("details");
    // Whoever read it knows of it: it stays in the list and comes up no more.
    tour.click("action confirm");
    tour.wait_gone("details");
    settle(tour, "decided", || item(&ada, &id)["state"] == "decided");
    assert!(!tour.sees("card P0"));

    // What can be taken back is decided on the card.
    let id = tell(&ada, &mut made, easy(&own("import"), "P0"));
    tour.wait("card P0");
    tour.wait("card-act");
    tour.shot("easy");
    tour.click("card-act");
    tour.wait_gone("card P0");
    tour.shot("done");
    settle(tour, "decided", || item(&ada, &id)["state"] == "decided");
    let now = item(&ada, &id);
    assert_eq!(now["decidedVia"], "card");
}
#[test]
#[ignore = "needs a workspace that runs"]
fn urgency_light_in_chinese() {
    urgency(LIGHT);
}
#[test]
#[ignore = "needs a workspace that runs"]
fn urgency_dark_in_english() {
    urgency(DARK);
}

/// Anything else can be put off, put away, dismissed, or its kind kept quiet.
fn ordinary(how: How) {
    let Some(mut tour) = open("notices-card", how) else {
        return;
    };
    let tour = &mut tour;
    let (ada, mut made) = (api(tour), Made::default());
    let id = tell(&ada, &mut made, urgent(&own("export"), "P1"));
    tour.wait("card P1");
    tour.click("card-later");
    tour.wait("card later 15");
    tour.shot("later");
    tour.click("card later 15");
    tour.wait_gone("card P1");
    settle(tour, "put off", || item(&ada, &id)["state"] == "snoozed");
    tour.shot("put-off");

    let id = tell(&ada, &mut made, urgent(&own("import"), "P1"));
    tour.wait("card P1");
    tour.keys("escape");
    tour.wait_gone("card P1");
    settle(tour, "put away", || {
        item(&ada, &id)["collapsedAt"].is_number()
    });

    let id = tell(&ada, &mut made, urgent(&own("report"), "P1"));
    tour.wait("card P1");
    tour.click("card-close");
    tour.wait("toast-action");
    tour.shot("dismissed");
    settle(tour, "dismissed", || {
        item(&ada, &id)["state"] == "dismissed"
    });

    // Its kind comes up no more, until the settings say otherwise.
    tell(&ada, &mut made, urgent(&own("backup"), "P1"));
    let wanted = ask(&ada, "notifications.attention.preferences.get", json!({}));
    let back = json!({ "mutedKinds": wanted["mutedKinds"] });
    made.then(&ada, "notifications.attention.preferences.update", back);
    tour.wait("card P1");
    tour.click("card-mute");
    tour.wait_gone("card P1");
    tour.shot("muted");
    settle(tour, "kept quiet", || {
        let now = ask(&ada, "notifications.attention.preferences.get", json!({}));
        now["mutedKinds"].to_string().contains("admin.incident")
    });
    let quiet = urgent(&own("quiet"), "P1");
    let quiet = ask(&ada, "notifications.attention.create", quiet);
    made.notice(&ada, &text(&quiet["items"][0], "id"));
    tour.pass(Duration::from_millis(1500));
    assert!(!tour.sees("card P1") && !tour.sees("card P2"));
}
#[test]
#[ignore = "needs a workspace that runs"]
fn ordinary_light_in_chinese() {
    ordinary(LIGHT);
}
#[test]
#[ignore = "needs a workspace that runs"]
fn ordinary_dark_in_english() {
    ordinary(DARK);
}

/// Left alone, a card goes back into the list by itself; the settings say after how long.
#[test]
#[ignore = "needs a workspace that runs"]
fn a_card_left_alone_goes() {
    let Some(mut tour) = open("notices-alone", LIGHT) else {
        return;
    };
    let tour = &mut tour;
    let (ada, mut made) = (api(tour), Made::default());
    let wanted = ask(&ada, "notifications.attention.preferences.get", json!({}));
    let set = |seconds: &Value| json!({ "cardCollapseSeconds": seconds });
    let update = "notifications.attention.preferences.update";
    made.then(&ada, update, set(&wanted["cardCollapseSeconds"]));
    ask(&ada, update, set(&json!(5)));
    let id = tell(&ada, &mut made, urgent(&own("alone"), "P1"));
    tour.wait("card P1");
    // While someone points at it, it stays.
    tour.hover("card P1");
    tour.pass(Duration::from_secs(7));
    assert!(tour.sees("card P1"));
    tour.hover("bell");
    tour.pass(Duration::from_secs(7));
    assert!(!tour.sees("card P1"));
    settle(tour, "put away", || {
        item(&ada, &id)["collapsedAt"].is_number()
    });
}
