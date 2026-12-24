//! What few projects have, in the two that do. "Quay opening" has an earlier project with a flow, a task that is
//! talked about in three meetings and a day with more than a month shows; "Spring fair" has more than a page of
//! everything.

use crate::common::*;

#[test]
#[ignore = "needs a workspace that runs"]
fn copies_a_flow_of_an_earlier_project() {
    for (look, language) in LOOKS {
        let Some(mut tour) = begin("projects-copy-flow", look, language) else {
            return;
        };
        quay(&mut tour);
        section(&mut tour, "reference");
        tour.wait("copy Remind of the permits");
        settle(&mut tour);
        tour.shot("earlier");
        tour.click("open-linked");
        settle(&mut tour);
        tour.click("back-to-projects");
        quay(&mut tour);
        section(&mut tour, "reference");
        tour.click("prepare people");
        opens(&mut tour, "task-title");
        tour.shot("prepare");
        tour.keys("escape");
        tour.wait_gone("task-title");
        let name = of_now("Tour permits");
        tour.click("copy Remind of the permits");
        opens(&mut tour, "copy-name");
        tour.click("copy-name");
        tour.keys("cmd-a");
        tour.write(&name);
        tour.shot("copy");
        tour.click("confirm");
        tour.wait_gone("copy-name");
        settle(&mut tour);
        tour.shot("copied");
        section(&mut tour, "automation");
        let flow = format!("linked {name}");
        tour.wait(&flow);
        tour.click(&flow);
        settle(&mut tour);
        tour.shot("flow");
        tour.click(&format!("unlink {name}"));
        agree(&mut tour);
        tour.wait_gone(&flow);
    }
}

#[test]
#[ignore = "needs a workspace that runs"]
fn looks_through_a_month() {
    for (look, language) in LOOKS {
        let Some(mut tour) = begin("projects-month", look, language) else {
            return;
        };
        quay(&mut tour);
        section(&mut tour, "progress");
        tour.click("view-month");
        tour.wait("month");
        settle(&mut tour);
        // The day may stand in the next month, for it was some days ahead when it was made.
        if !tour.names().iter().any(|name| name.starts_with("more of ")) {
            tour.click("month-after");
            settle(&mut tour);
        }
        let day = first(&mut tour, "more of ");
        tour.shot("month");
        tour.click(&day);
        opens(&mut tour, "that day Order the ribbon");
        tour.shot("day");
        tour.click("that day Test the lights");
        opens(&mut tour, "task-open");
        tour.shot("task");
        tour.keys("escape");
        tour.wait_gone("task-open");
        for _ in 0..2 {
            tour.click("month-after");
            settle(&mut tour);
        }
        tour.shot("later");
        tour.click("month-today");
        settle(&mut tour);
        tour.shot("today");
    }
}

#[test]
#[ignore = "needs a workspace that runs"]
fn meets_often_about_a_task() {
    for (look, language) in LOOKS {
        let Some(mut tour) = begin("projects-meetings", look, language) else {
            return;
        };
        quay(&mut tour);
        section(&mut tour, "progress");
        tour.click("item Ask for the permits");
        opens(&mut tour, "more-meetings");
        tour.shot("next");
        tour.click("more-meetings");
        tour.wait("about Permits, second round");
        settle(&mut tour);
        tour.shot("all");
        tour.click("about Permits, second round");
        led(&mut tour, "&event=");
        tour.wait_gone("more-meetings");
    }
}

#[test]
#[ignore = "needs a workspace that runs"]
fn turns_pages() {
    for (look, language) in LOOKS {
        let Some(mut tour) = begin("projects-pages", look, language) else {
            return;
        };
        project(&mut tour, "Spring fair");
        section(&mut tour, "progress");
        tour.wait("item Stand 01");
        press(&mut tour, "project progress", "page-after");
        settle(&mut tour);
        reach(&mut tour, "project progress", "item Stand 56");
        tour.shot("second");
        press(&mut tour, "project progress", "page-before");
        settle(&mut tour);
        press(&mut tour, "project progress", "sources");
        settle(&mut tour);
        press(&mut tour, "project progress", "sources-next");
        settle(&mut tour);
        tour.shot("sources");
        press(&mut tour, "project progress", "refresh");
        settle(&mut tour);

        tour.click("view-gantt");
        tour.wait("timeline");
        settle(&mut tour);
        for _ in 0..3 {
            tour.click("zoom-in");
        }
        tour.click("timeline-today");
        settle(&mut tour);
        let far = first(&mut tour, "seek ");
        tour.shot("far");
        tour.click(&far);
        settle(&mut tour);
        settle(&mut tour);
        tour.shot("found");
        tour.click(&far.replacen("seek", "timed", 1));
        opens(&mut tour, "task-open");
        tour.keys("escape");
        tour.wait_gone("task-open");

        // A tangle is told in sums first.
        section(&mut tour, "graph");
        let sum = first(&mut tour, "sum ");
        settle(&mut tour);
        tour.shot("sums");
        press(&mut tour, "project graph", &sum);
        settle(&mut tour);
        tour.shot("sum");
        press(&mut tour, "project graph", "graph-list");
        settle(&mut tour);
        press(&mut tour, "project graph", "graph-after");
        settle(&mut tour);
        tour.shot("connections");
        press(&mut tour, "project graph", "graph-before");
        settle(&mut tour);
        press(&mut tour, "project graph", "find-connection");
        tour.write("Grace");
        settle(&mut tour);
        press(&mut tour, "project graph", "connection Grace Hopper");
        tour.wait("evidence");
        settle(&mut tour);
        press(&mut tour, "evidence", "more-ties");
        settle(&mut tour);
        tour.shot("ties");
        let tie = first(&mut tour, "tie Stand ");
        press(&mut tour, "evidence", &tie);
        settle(&mut tour);
        reach(&mut tour, "evidence", "open source 0");
        tour.shot("tie");
        press(&mut tour, "evidence", "open source 0");
        settle(&mut tour);
        tour.shot("source");
    }
}

#[test]
#[ignore = "needs a workspace that runs"]
fn begins_from_an_earlier_project() {
    for (look, language) in LOOKS {
        let Some(mut tour) = begin("projects-learn", look, language) else {
            return;
        };
        let title = of_now("Tour learn");
        tour.wait("begin-project");
        tour.click("begin-project");
        opens(&mut tour, "project-name");
        tour.click("project-name");
        tour.write(&title);
        reach(&mut tour, "project-form", "deadline");
        some_day(&mut tour, "deadline");
        press(&mut tour, "project-form", "learn from Pier opening");
        settle(&mut tour);
        tour.shot("form");
        tour.click("confirm");
        tour.wait("section progress");
        tour.wait_gone("confirm");
        settle(&mut tour);
        section(&mut tour, "reference");
        tour.wait("copy Remind of the permits");
        settle(&mut tour);
        tour.shot("begun");
        clear(&mut tour);
    }
}

#[test]
#[ignore = "needs a workspace that runs"]
fn places_a_task_with_everything() {
    for (look, language) in LOOKS {
        let Some(mut tour) = begin("projects-place", look, language) else {
            return;
        };
        atlas(&mut tour);
        section(&mut tour, "progress");
        tour.click("create");
        settle(&mut tour);
        tour.click("create-task");
        opens(&mut tour, "task-title");
        tour.click("task-title");
        tour.write("Nothing is made of this");
        some_day(&mut tour, "task start day");
        some_day(&mut tour, "task end day");
        tour.click("task end time");
        settle(&mut tour);
        tour.shot("time");
        // The list begins near the time that is set, so what stands below the button is a little later.
        let button = tour.wait("task end time").center();
        tour.click_at(gpui::point(
            button.x + gpui::px(15.),
            button.y + gpui::px(68.),
        ));
        settle(&mut tour);
        tour.shot("span");
        some_day(&mut tour, "task-due");
        if tour.sees("task-occupied") {
            tour.click("task-occupied");
        }
        tour.click("extra-plan");
        tour.click("extra-marks");
        settle(&mut tour);
        if tour.sees("copy-days") {
            tour.click("copy-days");
        }
        let mark = first(&mut tour, "mark Page is live");
        tour.click(&mark);
        settle(&mut tour);
        tour.shot("everything");
        tour.keys("escape");
        settle(&mut tour);
    }
}

#[test]
#[ignore = "needs a workspace that runs"]
fn reads_what_was_known_on_a_day() {
    for (look, language) in LOOKS {
        let Some(mut tour) = begin("projects-known", look, language) else {
            return;
        };
        atlas(&mut tour);
        section(&mut tour, "progress");
        press(&mut tour, "project progress", "event-history");
        settle(&mut tour);
        settle(&mut tour);
        reach(&mut tour, "project progress", "history-day");
        some_day(&mut tour, "history-day");
        tour.wait("all-changes");
        reach(&mut tour, "project progress", "all-changes");
        settle(&mut tour);
        tour.shot("day");
        press(&mut tour, "project progress", "all-changes");
        tour.wait_gone("all-changes");
        settle(&mut tour);
        tour.shot("all");
        section(&mut tour, "overview");
        press(&mut tour, "project overview", "more-facts");
        settle(&mut tour);
        tour.shot("facts");
        press(&mut tour, "project overview", "other-findings");
        settle(&mut tour);
        tour.shot("findings");
        press(&mut tour, "project overview", "next-up");
        settle(&mut tour);
        tour.click("back-to-projects");
        tour.wait("begin-project");
    }
}

#[test]
#[ignore = "needs a workspace that runs"]
fn invites_some() {
    for (look, language) in LOOKS {
        let Some(mut tour) = begin("projects-invite", look, language) else {
            return;
        };
        atlas(&mut tour);
        section(&mut tour, "progress");
        tour.click("create");
        settle(&mut tour);
        tour.click("create-event");
        opens(&mut tour, "event-title");
        tour.click("event-title");
        tour.write("Nothing is made of this");
        let person = first(&mut tour, "invite Grace");
        tour.click(&person);
        tour.click("event-meets");
        settle(&mut tour);
        tour.shot("event");
        tour.keys("escape");
        settle(&mut tour);
        if tour.sees("confirm") {
            tour.click("confirm");
            settle(&mut tour);
        }
        section(&mut tour, "people");
        tour.click("make-group");
        opens(&mut tour, "group-name");
        if !tour.sees("group-address") {
            tour.click("group-mail");
        }
        tour.wait("group-address");
        tour.click("group-notify");
        settle(&mut tour);
        tour.shot("group");
        tour.keys("escape");
    }
}

#[test]
#[ignore = "needs a workspace that runs"]
fn shows_what_it_kept() {
    for (look, language) in LOOKS {
        let Some(mut tour) = begin("projects-kept", look, language) else {
            return;
        };
        quay(&mut tour);
        press(&mut tour, "project overview", "linked Harbor rules.txt");
        opens(&mut tour, "confirm");
        settle(&mut tour);
        tour.shot("words");
        tour.click("confirm");
        tour.wait_gone("confirm");
        // What has no preview here opens in the browser, at the same place of the project.
        press(&mut tour, "project overview", "linked Crane measures.zip");
        opens(&mut tour, "kept-in-browser");
        tour.shot("nothing");
        tour.click("kept-in-browser");
        led(&mut tour, "material=");
        tour.keys("escape");
        tour.wait_gone("kept-in-browser");
        section(&mut tour, "communication");
        let quote = first(&mut tour, "origin The harbor office");
        settle(&mut tour);
        tour.shot("quote");
        tour.click(&quote);
        led(&mut tour, "#/chat/c/");
    }
}
