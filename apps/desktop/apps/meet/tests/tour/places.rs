//! The places on the left, and starting and joining meetings.

use super::{Style, ask, begin, moment, prepared, until_told, walks};
use ows_ui::{When, tour::Tour};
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
    // The newest is the first. Their number says nothing, as no more than a hundred are listed.
    let newest = |tour: &mut _| {
        let all = ask(tour, "meet.meeting.list", json!({ "limit": 1 }));
        all["meetings"][0]["id"].clone()
    };
    let before = newest(&mut tour);
    tour.click("new-meeting");
    tour.wait("for-later");
    tour.shot("new");
    tour.click("for-later");
    tour.wait("copy-new");
    tour.shot("for-later");
    tour.click("copy-new");
    tour.shot("copied");
    let later = newest(&mut tour);
    assert_ne!(later, before);
    tour.keys("escape");
    tour.wait_gone("copy-new");
    // Arrows and Enter choose in the menu as well. Now is the second of its entries.
    tour.click("new-meeting");
    tour.wait("instant");
    tour.keys("down down enter");
    tour.wait("lobby");
    moment(&mut tour);
    tour.shot("lobby");
    assert_ne!(newest(&mut tour), later);
    tour.click("back");
    tour.wait("new-meeting");
}

/// The list is gone through by keys, and what someone else changes shows by itself.
fn keys(style: Style) {
    let Some(mut tour) = begin(style) else {
        return;
    };
    // At the beginning of the day it stands at the top, however much there is on that day.
    let today = tour.update(|_, cx| cx.clock().now()).start_of_day();
    let start = today.unwrap().timestamp().as_millisecond();
    let asked = json!({
        "title": "Tour of the keys", "start": start, "end": start + 30 * 60_000, "timeZone": "UTC",
    });
    let made = ask(&mut tour, "meet.meeting.create", asked);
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
    let Some(code) = prepared("weeklyCode") else {
        return;
    };
    let Some(mut tour) = begin(style) else {
        return;
    };
    for title in ["Hiring plan", "Garden party"] {
        ask(&mut tour, "meet.meeting.create", json!({ "title": title }));
    }
    tour.click("code");
    tour.write("abc-defg-hij");
    tour.keys("enter");
    tour.wait("trouble");
    tour.shot("unknown-code");
    tour.click("code");
    tour.keys("secondary-a");
    tour.write(&code);
    tour.click("join-code");
    tour.wait("lobby");
    tour.click("back");
    tour.click("place all");
    tour.click("search");
    tour.write("hiring");
    tour.wait("meeting Hiring plan");
    tour.wait_gone("meeting Garden party");
    tour.shot("search");
    tour.keys("secondary-a");
    tour.write("nothing like it");
    tour.wait("empty");
    tour.shot("nothing-found");
    tour.keys("secondary-a");
    tour.write("garden");
    tour.wait("menu Garden party");
    tour.click("menu Garden party");
    tour.wait("copy-link");
    tour.shot("menu");
    tour.click("copy-code");
}
