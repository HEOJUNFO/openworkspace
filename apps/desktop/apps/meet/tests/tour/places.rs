//! The places on the left, and starting and joining meetings.

use super::{Style, ask, begin, handed, meeting, moment, prepared, until_told, walks};
use ows_ui::tour::Tour;
use serde_json::json;

walks! {
    places: places_in_chinese, places_in_english;
    starting: starting_in_chinese, starting_in_english;
    finding: finding_in_chinese, finding_in_english;
    keys: keys_in_chinese, keys_in_english;
}

fn places(style: Style) {
    let Some(mut tour) = begin(style) else {
        return;
    };
    tour.wait("new-meeting");
    moment(&mut tour);
    tour.shot("home");
    tour.click("week-after");
    moment(&mut tour);
    tour.shot("next-week");
    tour.click("today");
    for place in ["all", "calls", "notes", "settings"] {
        tour.click(&format!("place {place}"));
        moment(&mut tour);
        tour.shot(place);
    }
    // A preference is kept for the person, and put back.
    let lighting = |tour: &mut Tour| {
        ask(tour, "meet.preferences.get", json!({}))["preferences"]["lightingAdjustment"].clone()
    };
    let kept = lighting(&mut tour);
    for _ in 0..2 {
        let before = ask(&mut tour, "meet.preferences.get", json!({}));
        tour.click("lighting");
        until_told(&mut tour, "meet.preferences.get", json!({}), |now| {
            *now != before
        });
    }
    assert_eq!(kept, lighting(&mut tour));
}

fn starting(style: Style) {
    let Some(mut tour) = begin(style) else {
        return;
    };
    let count = |tour: &mut _| {
        let all = ask(tour, "meet.meeting.list", json!({ "limit": 100 }));
        all["meetings"].as_array().unwrap().len()
    };
    let before = count(&mut tour);
    tour.click("new-meeting");
    tour.wait("for-later");
    tour.shot("new");
    tour.click("for-later");
    tour.wait("copy-new");
    tour.shot("for-later");
    tour.click("copy-new");
    tour.shot("copied");
    assert_eq!(count(&mut tour), before + 1);
    tour.keys("escape");
    tour.wait_gone("copy-new");
    // Arrows and Enter choose in the menu as well. Now is the second of its entries.
    tour.click("new-meeting");
    tour.wait("instant");
    tour.keys("down down enter");
    let address = handed(&mut tour);
    assert!(address.contains("#/meet/"), "{address}");
    tour.shot("in-browser");
}

/// The list is gone through by keys, and what someone else changes shows by itself.
fn keys(style: Style) {
    let Some(mut tour) = begin(style) else {
        return;
    };
    let made = ask(
        &mut tour,
        "meet.meeting.create",
        json!({ "title": "Tour of the keys" }),
    );
    tour.wait("meeting Tour of the keys");
    let id = made["meeting"]["id"].as_str().unwrap();
    let renamed = json!({ "meeting": id, "title": "Tour of the keys, renamed" });
    ask(&mut tour, "meet.meeting.update", renamed);
    tour.wait("meeting Tour of the keys, renamed");
    tour.click("place meetings");
    tour.keys("down");
    tour.wait("detail");
    tour.keys("down");
    moment(&mut tour);
    tour.shot("by-keys");
    tour.keys("escape");
    tour.wait_gone("detail");
    tour.keys("right");
    tour.wait_gone("meeting Tour of the keys, renamed");
    tour.keys("left");
    tour.wait("meeting Tour of the keys, renamed");
}

fn finding(style: Style) {
    let (Some(weekly), Some(code)) = (prepared("weekly"), prepared("weeklyCode")) else {
        return;
    };
    let Some(mut tour) = begin(style) else {
        return;
    };
    tour.click("code");
    tour.write("abc-defg-hij");
    tour.keys("enter");
    tour.wait("trouble");
    tour.shot("unknown-code");
    tour.click("code");
    tour.keys("secondary-a");
    tour.write(&code);
    tour.click("join-code");
    let address = handed(&mut tour);
    assert!(address.ends_with(&format!("#/meet/{code}")), "{address}");
    tour.click("place all");
    tour.click("search");
    tour.write("budget");
    tour.wait("meeting Budget planning");
    tour.wait_gone("meeting Weekly briefing");
    tour.shot("search");
    tour.keys("secondary-a");
    tour.write("nothing like it");
    tour.wait("empty");
    tour.shot("nothing-found");
    tour.keys("secondary-a");
    tour.write("weekly");
    tour.wait("menu Weekly briefing");
    tour.click("menu Weekly briefing");
    tour.wait("copy-link");
    tour.shot("menu");
    tour.click("copy-code");
    moment(&mut tour);
    let title = meeting(&mut tour, &weekly)["title"].clone();
    assert_eq!(title, "Weekly briefing");
}
