//! What the other walks leave out: taking a request back out of a project, the day of a reminder and of a policy, and
//! meeting about a task.

use crate::common::*;

#[test]
#[ignore = "needs a workspace that runs"]
fn takes_a_request_out_again() {
    for (look, language) in LOOKS {
        let Some(mut tour) = begin("projects-unlink", look, language) else {
            return;
        };
        tour.wait("begin-project");
        fresh(&mut tour, "Tour unlink");
        section(&mut tour, "approvals");
        tour.click("link-request");
        opens(&mut tour, "find-offer");
        settle(&mut tour);
        let offer = first(&mut tour, "offer ");
        tour.click(&offer);
        settle(&mut tour);
        tour.shot("chosen");
        agree(&mut tour);
        tour.wait_gone("confirm");
        let request = offer.replacen("offer", "request", 1);
        tour.wait(&request);
        settle(&mut tour);
        tour.shot("linked");
        tour.click(&request);
        opens(&mut tour, "unlink-request");
        tour.shot("request");
        tour.click("unlink-request");
        agree(&mut tour);
        tour.wait_gone(&request);
        settle(&mut tour);
        tour.shot("unlinked");

        section(&mut tour, "overview");
        press(&mut tour, "project overview", "new-reminder");
        opens(&mut tour, "remind-words");
        tour.click("remind-words");
        tour.write("Ask for the proof");
        some_day(&mut tour, "remind-day");
        tour.shot("reminder");
        tour.keys("escape");
        settle(&mut tour);
        if tour.sees("confirm") {
            tour.keys("escape");
            settle(&mut tour);
        }
        clear(&mut tour);
    }
}

#[test]
#[ignore = "needs a workspace that runs"]
fn asks_a_policy_of_a_day() {
    for (look, language) in LOOKS {
        let Some(mut tour) = begin("projects-day", look, language) else {
            return;
        };
        tour.wait("my-policies");
        tour.click("my-policies");
        tour.wait("policy Travel and expenses");
        some_day(&mut tour, "policy-day");
        tour.wait("policy Travel and expenses");
        tour.click("policy-question");
        tour.write("What may a hotel cost?");
        tour.click("ask-policy");
        tour.wait("answer");
        settle(&mut tour);
        tour.shot("answer");
    }
}

#[test]
#[ignore = "needs a workspace that runs"]
fn meets_about_a_task() {
    for (look, language) in LOOKS {
        let Some(mut tour) = begin("projects-about", look, language) else {
            return;
        };
        atlas(&mut tour);
        for (button, shot) in [("task-schedule-meeting", "later"), ("task-meet", "now")] {
            section(&mut tour, "progress");
            press(&mut tour, "project progress", "item Write the launch page");
            opens(&mut tour, "task-connections");
            tour.click(button);
            tour.wait_gone("task-connections");
            opens(&mut tour, "confirm");
            tour.shot(shot);
            tour.keys("escape");
            tour.wait_gone("confirm");
        }
    }
}
