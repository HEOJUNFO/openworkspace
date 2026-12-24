//! When the person does not want to be disturbed, and the settings of what comes up and when.

use super::{inbox::easy, *};

const GET: &str = "notifications.attention.preferences.get";
const UPDATE: &str = "notifications.attention.preferences.update";

fn quiet(how: How) {
    let Some(mut tour) = open("notices-quiet", how) else {
        return;
    };
    let tour = &mut tour;
    // The list behind the bell leads to all of them.
    tour.click("bell");
    tour.wait("notices-page");
    tour.shot("bell");
    tour.click("notices-page");
    tour.wait("list decider");
    tour.wait_gone("notices-page");
    assert!(!tour.sees("quiet-moon"));
    let (ada, mut made) = (api(tour), Made::default());
    let paused = |ada: &Api| ask(ada, GET, json!({}))["pausedUntil"].is_number();
    assert!(!paused(&ada), "nothing is held before the walk");
    tour.click("quiet-button");
    tour.wait("length 60");
    tour.pass(Duration::from_millis(400));
    tour.shot("lengths");
    tour.click("length 60");
    tour.click("confirm");
    tour.wait("quiet-on");
    tour.wait("quiet-moon");
    settle(tour, "held", || paused(&ada));
    tour.pass(Duration::from_millis(400));
    tour.shot("on");
    // Not even what is urgent comes up.
    tell(&ada, &mut made, easy(&own("held"), "P0"));
    tour.pass(Duration::from_millis(1500));
    assert!(!tour.sees("card P0"));
    // The person's own menu says it too, and ends it.
    tour.click("me");
    tour.wait("account-quiet on");
    tour.pass(Duration::from_millis(400));
    tour.shot("account");
    tour.click("account-quiet on");
    tour.wait("resume");
    tour.pass(Duration::from_millis(400));
    tour.shot("ending");
    tour.click("resume");
    tour.wait_gone("quiet-on");
    tour.wait_gone("quiet-moon");
    settle(tour, "over", || !paused(&ada));
    tour.wait("card P0");
    tour.shot("after");
    tour.click("card-act");
    tour.wait_gone("card P0");

    // A moment of one's own.
    tour.click("quiet-button");
    tour.wait("length custom");
    tour.pass(Duration::from_millis(400));
    tour.click("length custom");
    tour.wait("quiet-date");
    tour.shot("moment");
    tour.click("confirm");
    tour.wait("quiet-on");
    settle(tour, "held", || paused(&ada));
    tour.pass(Duration::from_millis(400));
    tour.click("quiet-on");
    tour.wait("resume");
    tour.pass(Duration::from_millis(400));
    tour.click("resume");
    settle(tour, "over", || !paused(&ada));
}
#[test]
#[ignore = "needs a workspace that runs"]
fn quiet_light_in_chinese() {
    quiet(LIGHT);
}
#[test]
#[ignore = "needs a workspace that runs"]
fn quiet_dark_in_english() {
    quiet(DARK);
}

fn settings(how: How) {
    let Some((_, grace)) = other() else { return };
    let Some(mut tour) = open_at("notices-settings", how, "#/notifications") else {
        return;
    };
    let tour = &mut tour;
    let (ada, mut made) = (api(tour), Made::default());
    let before = ask(&ada, GET, json!({}));
    let delegate = before["delegateUserId"].clone();
    let back = json!({
        "allowP0OutsideHours": before["allowP0OutsideHours"], "digestMail": before["digestMail"],
        "cardCollapseSeconds": before["cardCollapseSeconds"], "digestTimes": before["digestTimes"],
        "desktopKinds": before["desktopKinds"], "mutedKinds": before["mutedKinds"], "delegateUserId": delegate,
    });
    made.then(&ada, UPDATE, back);
    ask(&ada, UPDATE, json!({ "mutedKinds": ["admin.incident"] }));
    let file = made.file(&ada, &own("followed"));
    let follow = json!({ "resourceType": "drive.file", "resourceId": file, "comments": "all", "edits": "all" });
    ask(&ada, "notifications.subscription.set", follow);

    tour.update(|_, cx| ows_notices::settings().add(cx));
    tour.click("notice-settings");
    tour.wait("attention-settings");
    tour.wait("seconds");
    tour.shot("settings");
    let now = |ada: &Api| ask(ada, GET, json!({}));
    tour.click("outside-hours");
    settle(tour, "outside hours", || {
        now(&ada)["allowP0OutsideHours"] != before["allowP0OutsideHours"]
    });
    tour.click("seconds");
    tour.keys("cmd-a");
    tour.write("45");
    tour.keys("enter");
    settle(tour, "seconds", || now(&ada)["cardCollapseSeconds"] == 45);
    tour.click("digest-mail");
    settle(tour, "mail", || {
        now(&ada)["digestMail"] != before["digestMail"]
    });
    tour.click("add-time");
    tour.wait("time 12:00");
    settle(tour, "a time", || {
        now(&ada)["digestTimes"].to_string().contains("12:00")
    });
    tour.click("time 12:00");
    tour.wait_gone("time 12:00");

    tour.click("delegate");
    tour.write("Grace");
    tour.wait("found Grace Hopper");
    tour.click("found Grace Hopper");
    tour.wait("clear-delegate");
    settle(tour, "someone stands in", || {
        now(&ada)["delegateUserId"] == grace.as_str()
    });
    tour.shot("changed");
    tour.click("clear-delegate");
    settle(tour, "nobody stands in", || {
        now(&ada)["delegateUserId"].is_null()
    });
    reach(tour, "unmute admin.incident");
    tour.click("unmute admin.incident");
    settle(tour, "heard again", || {
        now(&ada)["mutedKinds"]
            .as_array()
            .is_some_and(Vec::is_empty)
    });
    reach(tour, "test");
    tour.shot("phones");
    tour.click("push drive");
    let push = |ada: &Api| {
        let apps = ask(ada, "notifications.preference.get", json!({}));
        let apps = apps["apps"].as_array().cloned().unwrap_or_default();
        apps.iter()
            .any(|one| one["app"] == "drive" && one["push"] == true)
    };
    settle(tour, "no push of Drive", || !push(&ada));
    tour.click("push drive");
    settle(tour, "push of Drive", || push(&ada));
    tour.click("test");
    tour.pass(Duration::from_millis(900));
    tour.shot("test");
    reach(tour, "reset-file");
    tour.shot("files");
    tour.click("reset-file");
    tour.wait_gone("reset-file");
    reach(tour, "find-kind");
    tour.scroll("attention-settings", 2000.);
    tour.pass(Duration::from_millis(300));
    tour.shot("kinds");
    tour.click("find-kind");
    tour.write("zzz");
    tour.wait("no-kinds");
    let list = ask(
        &ada,
        "notifications.attention.list",
        json!({ "status": "all" }),
    );
    for item in list["items"].as_array().into_iter().flatten() {
        if item["kind"] == "notifications.test" {
            made.notice(&ada, &text(item, "id"));
        }
    }
}
/// Scrolls the settings to one of them.
fn reach(tour: &mut Tour, name: &str) {
    for _ in 0..30 {
        if tour.sees(name) {
            return;
        }
        tour.scroll("attention-settings", 200.);
        tour.pass(Duration::from_millis(100));
    }
    tour.wait(name);
}
#[test]
#[ignore = "needs a workspace that runs"]
fn settings_light_in_chinese() {
    settings(LIGHT);
}
#[test]
#[ignore = "needs a workspace that runs"]
fn settings_dark_in_english() {
    settings(DARK);
}
