//! Steering the schedule, talking and meeting in a project, and following up what was found.

use crate::common::*;

#[test]
#[ignore = "needs a workspace that runs"]
fn steers_the_schedule() {
    for (look, language) in LOOKS {
        let Some(mut tour) = begin("projects-steer", look, language) else {
            return;
        };
        atlas(&mut tour);
        section(&mut tour, "progress");
        tour.click("find-item");
        tour.write("launch");
        settle(&mut tour);
        tour.shot("found");
        tour.keys("cmd-a backspace");
        settle(&mut tour);
        tour.click("item Write the launch page");
        opens(&mut tour, "task-connections");
        tour.shot("task");
        tour.click("task-connections");
        tour.wait("evidence");
        settle(&mut tour);
        tour.shot("connections");

        section(&mut tour, "progress");
        tour.click("view-gantt");
        tour.wait("timeline");
        settle(&mut tour);
        tour.click("zoom-out");
        tour.click("zoom-out");
        settle(&mut tour);
        tour.shot("far");
        tour.click("zoom-in");
        tour.click("zoom-in");
        tour.click("zoom-in");
        settle(&mut tour);
        tour.click("timeline-today");
        tour.click("events-track");
        settle(&mut tour);
        tour.shot("near");
        tour.click("events-track");
        tour.click("fit");
        tour.click("wide");
        settle(&mut tour);
        if tour.sees("compare") {
            tour.click("compare");
            settle(&mut tour);
        }
        tour.shot("wide");
        tour.keys("escape");
        settle(&mut tour);
        if tour.sees("wide") && !tour.sees("section progress") {
            tour.click("wide");
        }
        tour.wait("section progress");
    }
}

#[test]
#[ignore = "needs a workspace that runs"]
fn talks_and_meets() {
    for (look, language) in LOOKS {
        let Some(mut tour) = begin("projects-talk", look, language) else {
            return;
        };
        tour.wait("begin-project");
        fresh(&mut tour, "Tour talk");
        section(&mut tour, "people");
        tour.click("make-group");
        opens(&mut tour, "group-name");
        settle(&mut tour);
        tour.click("confirm");
        tour.wait_gone("confirm");
        settle(&mut tour);
        settle(&mut tour);
        tour.shot("group");
        section(&mut tour, "overview");
        tour.wait("chat-words");
        tour.click("chat-words");
        tour.write("The text is ready.");
        tour.click("send-chat");
        settle(&mut tour);
        settle(&mut tour);
        tour.shot("sent");
        section(&mut tour, "communication");
        settle(&mut tour);
        tour.shot("communication");
        tour.click("meet-now");
        opens(&mut tour, "room-title");
        tour.shot("meet");
        tour.keys("escape");
        settle(&mut tour);
        tour.click("link-meeting");
        opens(&mut tour, "find-offer");
        settle(&mut tour);
        tour.shot("meetings");
        tour.keys("escape");
        settle(&mut tour);
        let chat = first(&mut tour, "unlink ");
        tour.click(&chat);
        settle(&mut tour);
        tour.wait_gone(&chat);
        tour.shot("unlinked");
        act(&mut tour, "archive-project");
        agree(&mut tour);
        tour.wait_gone("confirm");
    }
}

#[test]
#[ignore = "needs a workspace that runs"]
fn follows_up() {
    for (look, language) in LOOKS {
        let Some(mut tour) = begin("projects-follow", look, language) else {
            return;
        };
        atlas(&mut tour);
        press(&mut tour, "project overview", "check-now");
        settle(&mut tour);
        settle(&mut tour);
        tour.shot("checked");
        press(&mut tour, "project overview", "tasks late");
        settle(&mut tour);
        tour.shot("late");
        section(&mut tour, "approvals");
        tour.click("request Atlas: visit the first customer");
        settle(&mut tour);
        tour.shot("request");
        tour.keys("escape");
        settle(&mut tour);
        section(&mut tour, "related");
        settle(&mut tour);
        let linked = first(&mut tour, "linked ");
        tour.click(&linked);
        settle(&mut tour);
        settle(&mut tour);
        tour.shot("related");
        section(&mut tour, "reference");
        settle(&mut tour);
        tour.shot("reference");
        section(&mut tour, "automation");
        settle(&mut tour);
        tour.shot("automation");
    }
}
