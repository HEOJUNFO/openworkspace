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
        tour.click("find-file");
        tour.keys("cmd-a");
        tour.write("Team handbook");
        tour.wait("file Team handbook");
        settle(&mut tour);
        tour.click("file Team handbook");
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
        // More requests than a page holds, and one taken away again.
        press(&mut tour, "paper", "link-requests");
        opens(&mut tour, "find-request");
        for page in 0..2 {
            for _ in 0..30 {
                if tour.sees("load-more") {
                    break;
                }
                let names = tour.names();
                let line = names.iter().find(|name| name.starts_with("link "));
                tour.scroll(line.expect("a request to link"), 200.);
                settle(&mut tour);
            }
            tour.shot(["first-page", "second-page"][page]);
            tour.click("load-more");
            settle(&mut tour);
        }
        tour.shot("more");
        tour.keys("escape");
        tour.wait_gone("find-request");
        press(&mut tour, "paper", "take-away Visit Initech");
        tour.wait_gone("linked Visit Initech");
        settle(&mut tour);
        tour.shot("taken-away");
        press(&mut tour, "paper", "link-requests");
        opens(&mut tour, "find-request");
        tour.click("find-request");
        tour.write("Visit Initech");
        tour.wait("link Visit Initech");
        settle(&mut tour);
        tour.click("link Visit Initech");
        tour.click("confirm");
        tour.wait_gone("confirm");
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
        // The files are taken along in the versions that were submitted.
        let folder = std::env::temp_dir().join(of_now("ows-approvals"));
        std::fs::create_dir_all(&folder).unwrap();
        tour.answer([folder.clone()]);
        press(&mut tour, &format!("open {title}"), "save-all");
        settle(&mut tour);
        settle(&mut tour);
        for name in ["Budget tracker", "Team handbook"] {
            let file = folder.join(format!("{name}.univer.json"));
            let file = std::fs::read(file).expect("a file that was saved");
            let file: serde_json::Value = serde_json::from_slice(&file).unwrap();
            assert_eq!(file["name"], name);
            assert!(file["data"].is_object());
        }
        std::fs::remove_dir_all(&folder).unwrap();
        tour.shot("saved");
        press(&mut tour, &format!("open {title}"), "comment");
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
        press(&mut tour, "paper", "cover-pending");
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
        // Both ways out lead back to where it began.
        for out in ["cancel-paper", "leave-paper"] {
            if !tour.sees("paper") {
                template(&mut tour, "days away", "Days away");
            }
            tour.click(out);
            tour.wait_gone("paper");
            settle(&mut tour);
            tour.shot(out);
        }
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

/// Walked as someone who owns the definition "Customer" and is no administrator.
#[test]
#[ignore = "needs a workspace that runs"]
fn asks_to_change_a_definition() {
    for (look, language) in LOOKS {
        let Some(mut tour) = begin("approvals-definition", look, language) else {
            return;
        };
        tour.click("new-request");
        opens(&mut tour, "find-template");
        settle(&mut tour);
        if !tour.sees("change-definition") {
            return;
        }
        tour.click("change-definition");
        opens(&mut tour, "definition-means");
        tour.shot("definition");
        tour.click("definition-states");
        tour.keys("cmd-right");
        tour.write(&of_now(", Paused"));
        settle(&mut tour);
        let paused = tour.names();
        let paused = paused.iter().find(|name| name.starts_with("watch Paused"));
        tour.click(&paused.expect("the new state").clone());
        tour.click("definition-reason");
        tour.write("Some customers pause for a season.");
        settle(&mut tour);
        tour.shot("changed");
        tour.click("confirm");
        tour.wait_gone("confirm");
        settle(&mut tour);
        tour.shot("asked");
    }
}
