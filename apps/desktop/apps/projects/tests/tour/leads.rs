//! The buttons that lead to another app: the assistant, Mail, Flows, Approvals, Calendar, Tasks, Chat and Drive. Each is
//! seen where it stands, and the place it leads to is read from what the browser was handed.

use crate::common::*;
use gpui::{App, ClipboardItem};

fn copied(cx: &mut App) -> Option<String> {
    cx.read_from_clipboard()
        .as_ref()
        .and_then(ClipboardItem::text)
}

#[test]
#[ignore = "needs a workspace that runs"]
fn asks_the_assistant() {
    for (look, language) in LOOKS {
        let Some(mut tour) = begin("projects-assistant", look, language) else {
            return;
        };
        tour.wait("plan-with-secretary");
        settle(&mut tour);
        tour.shot("list");
        tour.click("plan-with-secretary");
        led(&mut tour, "#/copilot?new=1&prompt=");
        quay(&mut tour);
        press(&mut tour, "project overview", "ask-project");
        led(&mut tour, "&project=");
        section(&mut tour, "automation");
        tour.shot("flows");
        tour.click("ask-secretary");
        led(&mut tour, "#/copilot?new=1&prompt=");
        section(&mut tour, "graph");
        tour.wait("node Ask for the permits");
        tour.click("node Ask for the permits");
        tour.wait("evidence");
        settle(&mut tour);
        reach(&mut tour, "evidence", "ask-connection");
        tour.shot("connection");
        tour.click("ask-connection");
        led(&mut tour, "#/copilot?new=1&prompt=");
    }
}

#[test]
#[ignore = "needs a workspace that runs"]
fn leads_to_other_apps() {
    for (look, language) in LOOKS {
        let Some(mut tour) = begin("projects-leads", look, language) else {
            return;
        };
        quay(&mut tour);
        tour.click("open-chat");
        led(&mut tour, "#/chat/c/");
        section(&mut tour, "communication");
        tour.shot("mail");
        tour.click("search-mail");
        led(&mut tour, "#/mail//search/Quay");
        section(&mut tour, "automation");
        tour.click("open-studio");
        led(&mut tour, "#/flows/mine");
        tour.click("link-more");
        opens(&mut tour, "find-offer");
        settle(&mut tour);
        tour.shot("link");
        tour.keys("escape");
        settle(&mut tour);
        section(&mut tour, "approvals");
        tour.click("refresh-requests");
        settle(&mut tour);
        tour.shot("approvals");
        tour.click("start-request");
        led(&mut tour, "#/approvals/new?project=");
        tour.click("approval-center");
        led(&mut tour, "#/approvals");
        section(&mut tour, "progress");
        tour.click("item Ask for the permits");
        opens(&mut tour, "task-open");
        tour.click("task-open");
        led(&mut tour, "#/tasks/item/");
        tour.click("view-month");
        tour.wait("month");
        tour.click("in-calendar");
        led(&mut tour, "#/calendar?projectCalendar=");
    }
}

#[test]
#[ignore = "needs a workspace that runs"]
fn copies_the_link() {
    for (look, language) in LOOKS {
        let Some(mut tour) = begin("projects-copy-link", look, language) else {
            return;
        };
        quay(&mut tour);
        act(&mut tour, "copy-project-link");
        settle(&mut tour);
        tour.shot("copied");
        let link = tour.until("a link on the clipboard", copied);
        assert!(link.contains("/#/projects/p/"), "{link}");
        tour.update(|_, cx| cx.write_to_clipboard(ClipboardItem::new_string(String::new())));
        tour.click("share-project");
        opens(&mut tour, "copy-link");
        tour.click("copy-link");
        settle(&mut tour);
        tour.shot("shared");
        assert_eq!(tour.until("the same link", copied), link);
    }
}

#[test]
#[ignore = "needs a workspace that runs"]
fn opens_the_file_of_a_policy() {
    for (look, language) in LOOKS {
        let Some(mut tour) = begin("projects-policy-file", look, language) else {
            return;
        };
        tour.wait("my-policies");
        tour.click("my-policies");
        tour.wait("policy Quotes and discounts");
        tour.click("policy Quotes and discounts");
        tour.wait("open-policy-file");
        settle(&mut tour);
        tour.shot("policy");
        tour.click("open-policy-file");
        led(&mut tour, "#/file/");
    }
}
