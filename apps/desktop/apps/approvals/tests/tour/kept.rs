//! What a person keeps and links while a request is written: a draft, files, other requests, and who decides meanwhile.
//! The walks need the templates "Time with a customer" and "Days away".

use crate::common::*;
use ows_ui::{Workspace, tour::Tour};
use serde_json::json;

fn template(tour: &mut Tour, words: &str, name: &str) {
    tour.click("new-request");
    opens(tour, "find-template");
    tour.click("find-template");
    tour.write(words);
    tour.wait(&format!("template {name}"));
    settle(tour);
    tour.keys("enter");
    tour.wait("paper");
    settle(tour);
    if tour.sees("discard") {
        tour.click("discard");
        agree(tour);
        tour.wait_gone("discard");
        settle(tour);
    }
}
/// The third week of a month always has every day.
fn day(tour: &mut Tour, name: &str) {
    press(tour, "paper", name);
    settle(tour);
    let field = tour.wait(name);
    tour.click_at(gpui::point(
        field.left() + gpui::px(94.),
        field.top() + gpui::px(170.),
    ));
    settle(tour);
}

#[test]
#[ignore = "needs a workspace that runs"]
fn keeps_a_draft_and_what_is_linked() {
    for (look, language) in LOOKS {
        let Some(mut tour) = begin("approvals-kept", look, language) else {
            return;
        };
        template(&mut tour, "time with", "Time with a customer");
        press(&mut tour, "paper", "field Customer");
        tour.write("North Rail");
        settle(&mut tour);
        press(&mut tour, "paper", "attach-files");
        opens(&mut tour, "find-file");
        tour.click("find-file");
        tour.write("Budget tracker");
        tour.wait("file Budget tracker");
        settle(&mut tour);
        tour.click("file Budget tracker");
        tour.click("confirm");
        tour.wait_gone("confirm");
        press(&mut tour, "paper", "link-requests");
        opens(&mut tour, "find-request");
        tour.click("find-request");
        tour.write("Visit Initech");
        tour.wait("link Visit Initech");
        settle(&mut tour);
        tour.shot("link");
        tour.click("link Visit Initech");
        tour.click("confirm");
        tour.wait_gone("confirm");
        reach(&mut tour, "paper", "linked Visit Initech");
        settle(&mut tour);
        tour.shot("materials");
        // Gone and come back: everything is as it was left.
        tour.click("awaiting_me");
        settle(&mut tour);
        tour.click("new-request");
        opens(&mut tour, "find-template");
        settle(&mut tour);
        tour.shot("drafts");
        tour.click("find-template");
        tour.write("time with");
        settle(&mut tour);
        tour.keys("enter");
        tour.wait("discard");
        settle(&mut tour);
        tour.shot("draft");
        press(&mut tour, "paper", "field Cost");
        tour.write("75");
        day(&mut tour, "field Day");
        press(&mut tour, "paper", "request-title");
        tour.keys("cmd-a");
        let title = of_now("Act of a draft");
        tour.write(&title);
        press(&mut tour, "paper", "copy-to");
        tour.write("grace");
        tour.wait("found Grace Hopper");
        tour.click("found Grace Hopper");
        settle(&mut tour);
        tour.click("send");
        tour.wait("request-menu");
        settle(&mut tour);
        tour.shot("sent");
        tour.click("comment");
        tour.write("The budget is in the file.");
        tour.click("post");
        settle(&mut tour);
        settle(&mut tour);
        tour.shot("comment");
    }
}

#[test]
#[ignore = "needs a workspace that runs"]
fn says_who_decides_meanwhile() {
    for (look, language) in LOOKS {
        let Some(mut tour) = begin("approvals-cover", look, language) else {
            return;
        };
        template(&mut tour, "days away", "Days away");
        day(&mut tour, "field First day");
        day(&mut tour, "field Last day");
        press(&mut tour, "paper", "cover");
        settle(&mut tour);
        press(&mut tour, "paper", "cover-person");
        tour.write("grace");
        tour.wait("found Grace Hopper");
        tour.click("found Grace Hopper");
        settle(&mut tour);
        reach(&mut tour, "paper", "cover-limit");
        settle(&mut tour);
        tour.shot("cover");
        tour.click("preview");
        settle(&mut tour);
        settle(&mut tour);
        tour.shot("preview");
        // Nothing is sent: the draft is thrown away again.
        if tour.sees("cancel") {
            tour.keys("escape");
            settle(&mut tour);
        }
        press(&mut tour, "paper", "discard");
        agree(&mut tour);
        settle(&mut tour);
    }
}

#[test]
#[ignore = "needs a workspace that runs"]
fn follows_what_happens_meanwhile() {
    for (look, language) in LOOKS {
        let Some(mut tour) = begin("approvals-live", look, language) else {
            return;
        };
        tour.click("sent");
        settle(&mut tour);
        // Someone else's program sends a request as the same person: it comes into the list by itself.
        let title = of_now("Act from afar");
        tour.update(|_, cx| {
            let api = Workspace::of(cx).api.clone();
            let all = api.call_value("approvals.template.list", &json!({}));
            let all = all.expect("the templates")["templates"].clone();
            let visit = all.as_array().unwrap().iter();
            let mut visit = visit.filter(|one| one["name"] == "Time with a customer");
            let input = json!({
                "templateId": visit.next().expect("the template")["id"],
                "title": title,
                "formValues": { "who": "Far Rail", "cost": 90, "day": "2026-12-30" },
                "copyToUserIds": [],
            });
            api.call_value("approvals.request.create", &input)
                .expect("a request");
        });
        tour.wait(&format!("request {title}"));
        settle(&mut tour);
        tour.shot("arrived");
        tour.click(&format!("request {title}"));
        tour.wait("request-menu");
        settle(&mut tour);
        tour.keys("down");
        settle(&mut tour);
        settle(&mut tour);
        tour.shot("arrows");
    }
}
