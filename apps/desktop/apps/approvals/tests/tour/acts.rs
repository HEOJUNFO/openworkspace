//! What is done with a request: decided, sent back, handed on, taken back and asked about again. The requests it needs
//! are made before it, new for each walk: `Act <what> <zh or en> <run>`, with the run in `OWS_ACTS`.

use crate::common::*;
use ows_ui::{Language, tour::Tour};

/// A request of this walk, by what is done with it.
fn act(what: &str, language: Language) -> String {
    let tag = if language == Language::Chinese {
        "zh"
    } else {
        "en"
    };
    let run = std::env::var("OWS_ACTS").expect("the run of the requests that were made");
    format!("Act {what} {tag} {run}")
}
fn show(tour: &mut Tour, title: &str) {
    let line = format!("request {title}");
    // What was done before may still move the list.
    settle(tour);
    reach(tour, "requests", &line);
    tour.click(&line);
    tour.wait(&format!("open {title}"));
    settle(tour);
}
fn choose(tour: &mut Tour, entry: &str) {
    tour.click("request-menu");
    opens(tour, entry);
    tour.click(entry);
}

#[test]
#[ignore = "needs a workspace that runs"]
fn decides() {
    for (look, language) in LOOKS {
        let Some(mut tour) = begin("approvals-decide", look, language) else {
            return;
        };
        let title = act("approve", language);
        show(&mut tour, &title);
        tour.click("approve");
        opens(&mut tour, "decision-note");
        tour.shot("approve");
        // Enter does not decide by itself: the button has to be meant.
        tour.write("Have a good trip.");
        tour.keys("enter");
        settle(&mut tour);
        assert!(tour.sees("decision-note"));
        agree(&mut tour);
        tour.wait_gone("decision-note");
        settle(&mut tour);
        tour.shot("approved");
        tour.wait_gone(&format!("request {title}"));

        let title = act("decline", language);
        show(&mut tour, &title);
        tour.click("decline");
        opens(&mut tour, "decision-note");
        tour.write("Not this month.");
        tour.shot("decline");
        tour.keys("escape");
        tour.wait_gone("decision-note");
        assert!(tour.sees("decline"));
        tour.click("decline");
        opens(&mut tour, "decision-note");
        tour.write("Not this month.");
        agree(&mut tour);
        tour.wait_gone(&format!("request {title}"));
        settle(&mut tour);
        tour.click("decided_by_me");
        tour.wait(&format!("request {title}"));
        show(&mut tour, &title);
        tour.shot("declined");
    }
}

#[test]
#[ignore = "needs a workspace that runs"]
fn sends_back_and_asks_another() {
    for (look, language) in LOOKS {
        let Some(mut tour) = begin("approvals-back", look, language) else {
            return;
        };
        let title = act("return", language);
        show(&mut tour, &title);
        tour.click("return");
        opens(&mut tour, "return-words");
        tour.shot("return");
        // Without words nothing is sent.
        agree(&mut tour);
        settle(&mut tour);
        assert!(tour.sees("return-words"));
        tour.write("Which day suits them?");
        agree(&mut tour);
        tour.wait_gone(&format!("request {title}"));

        let title = act("extra", language);
        show(&mut tour, &title);
        press(&mut tour, &format!("open {title}"), "comment");
        tour.write("Elena knows them best.");
        tour.keys("enter");
        settle(&mut tour);
        choose(&mut tour, "add-approver");
        opens(&mut tour, "approver");
        tour.write("elena");
        tour.wait("found Elena Vance \u{b7} Demo");
        tour.click("found Elena Vance \u{b7} Demo");
        tour.click("step-label");
        tour.write("Sales");
        tour.shot("approver");
        agree(&mut tour);
        tour.wait_gone("approver");
        settle(&mut tour);
        tour.shot("asked");
    }
}

#[test]
#[ignore = "needs a workspace that runs"]
fn follows_what_was_sent() {
    for (look, language) in LOOKS {
        let Some(mut tour) = begin("approvals-sent", look, language) else {
            return;
        };
        tour.click("sent");
        let title = act("remind", language);
        show(&mut tour, &title);
        choose(&mut tour, "remind");
        opens(&mut tour, "confirm");
        tour.shot("remind");
        agree(&mut tour);
        tour.wait_gone("confirm");
        settle(&mut tour);
        tour.shot("reminded");

        let title = act("withdraw", language);
        show(&mut tour, &title);
        choose(&mut tour, "withdraw");
        opens(&mut tour, "confirm");
        tour.shot("withdraw");
        agree(&mut tour);
        tour.wait_gone("confirm");
        settle(&mut tour);
        tour.shot("withdrawn");

        let title = act("again", language);
        show(&mut tour, &title);
        tour.shot("returned");
        tour.click("write-again");
        tour.wait("paper");
        settle(&mut tour);
        press(&mut tour, "paper", "field Why");
        tour.keys("cmd-a");
        tour.write("They meet us on Tuesday.");
        press(&mut tour, "paper", "resubmit-note");
        tour.write("The day is in it now.");
        settle(&mut tour);
        tour.shot("again");
        tour.click("send");
        tour.wait_gone("paper");
        tour.wait("request-menu");
        settle(&mut tour);
        tour.shot("resubmitted");
    }
}

#[test]
#[ignore = "needs a workspace that runs"]
fn decides_several() {
    for (look, language) in LOOKS {
        let Some(mut tour) = begin("approvals-several", look, language) else {
            return;
        };
        let two = [act("first", language), act("second", language)];
        tour.wait(&format!("request {}", two[0]));
        tour.click("choose-several");
        settle(&mut tour);
        for title in &two {
            press(&mut tour, "requests", &format!("choose {title}"));
        }
        settle(&mut tour);
        tour.shot("chosen");
        tour.click("approve-chosen");
        opens(&mut tour, "confirm");
        tour.shot("ask");
        agree(&mut tour);
        for title in &two {
            tour.wait_gone(&format!("request {title}"));
        }
        settle(&mut tour);
        tour.shot("done");
        tour.click("all");
        settle(&mut tour);
        tour.click("filters");
        tour.wait("filter-person");
        tour.click("filter-person");
        tour.write("grace");
        tour.wait("found Grace Hopper");
        tour.click("found Grace Hopper");
        settle(&mut tour);
        tour.shot("narrowed");
        tour.click("clear-filters");
        settle(&mut tour);
        tour.keys("escape");
    }
}

#[test]
#[ignore = "needs a workspace that runs"]
fn sums_up_a_request() {
    for (look, language) in LOOKS {
        let Some(mut tour) = begin("approvals-summary", look, language) else {
            return;
        };
        let title = act("sum", language);
        show(&mut tour, &title);
        choose(&mut tour, "summarize");
        tour.wait("summary");
        settle(&mut tour);
        tour.shot("summary");
        tour.click("use-comment");
        settle(&mut tour);
        tour.shot("used");
        // The decision begins with the words that were taken over.
        tour.click("approve");
        opens(&mut tour, "decision-note");
        tour.shot("decision");
        tour.keys("escape");
        tour.wait_gone("decision-note");
        tour.click("close-summary");
        tour.wait_gone("summary");
        tour.click("close-request");
        tour.wait_gone("request-menu");
        settle(&mut tour);
        tour.shot("closed");
    }
}
