//! A project from its beginning to its end, and the work that is planned in it.

use crate::common::*;

#[test]
#[ignore = "needs a workspace that runs"]
fn begins_and_ends_a_project() {
    for (look, language) in LOOKS {
        let Some(mut tour) = begin("projects-begin", look, language) else {
            return;
        };
        let title = of_now("Tour project");
        tour.wait("begin-project");
        tour.click("begin-project");
        opens(&mut tour, "project-name");
        tour.click("project-name");
        tour.write(&title);
        // Something is written: leaving asks first.
        tour.keys("escape");
        settle(&mut tour);
        tour.shot("unsaved");
        tour.click("cancel");
        settle(&mut tour);
        tour.click("project-summary");
        tour.write("A small one, made by a walk through the app.");
        tour.click("project-objective");
        tour.write("Everything works as it is said");
        reach(&mut tour, "project-form", "project-people");
        tour.click("project-people");
        tour.write("grace");
        tour.wait("found Grace Hopper");
        tour.click("found Grace Hopper");
        settle(&mut tour);
        tour.shot("form");
        tour.click("confirm");
        tour.wait("section progress");
        tour.wait_gone("confirm");
        settle(&mut tour);
        settle(&mut tour);
        tour.shot("begun");

        tour.click("edit-project");
        opens(&mut tour, "project-name");
        reach(&mut tour, "project-form", "project-criteria");
        tour.click("project-criteria");
        tour.write("Every step was looked at");
        tour.shot("edit");
        tour.click("confirm");
        tour.wait_gone("confirm");
        settle(&mut tour);

        act(&mut tour, "archive-project");
        opens(&mut tour, "archive-note");
        tour.click("archive-note");
        tour.write("Done as planned");
        tour.shot("archive");
        tour.click("confirm");
        tour.wait_gone("confirm");
        settle(&mut tour);
        settle(&mut tour);
        tour.shot("archived");
        act_then(&mut tour, "reopen-project");
        settle(&mut tour);
        if tour.sees("confirm") {
            tour.shot("reopen");
            tour.click("confirm");
        }
        tour.wait("edit-project");
        act_then(&mut tour, "archive-project");
        agree(&mut tour);
        tour.wait_gone("confirm");
        settle(&mut tour);
        act_then(&mut tour, "delete-project");
        opens(&mut tour, "confirm");
        tour.shot("delete");
        tour.click("confirm");
        tour.wait("begin-project");
        settle(&mut tour);
        tour.wait_gone(&format!("project {title}"));
    }
}

#[test]
#[ignore = "needs a workspace that runs"]
fn plans_the_work() {
    for (look, language) in LOOKS {
        let Some(mut tour) = begin("projects-work", look, language) else {
            return;
        };
        tour.wait("begin-project");
        fresh(&mut tour, "Tour work");
        section(&mut tour, "progress");
        tour.shot("empty");
        for (title, day, after) in [
            ("Write the text", "task-today", None),
            ("Print the text", "task-tomorrow", Some("Write the text")),
        ] {
            tour.click("create");
            settle(&mut tour);
            if after.is_none() {
                tour.shot("create");
            }
            tour.click("create-task");
            opens(&mut tour, "task-title");
            tour.click("task-title");
            tour.write(title);
            tour.click(day);
            if let Some(before) = after {
                tour.click("extra-before");
                settle(&mut tour);
                tour.click("find-before");
                settle(&mut tour);
                tour.click(&format!("after {before}"));
                settle(&mut tour);
            }
            tour.shot("task");
            tour.click("confirm");
            tour.wait_gone("confirm");
            tour.wait(&format!("item {title}"));
            settle(&mut tour);
        }
        tour.click("create");
        settle(&mut tour);
        tour.click("create-event");
        opens(&mut tour, "event-title");
        tour.click("event-title");
        tour.write("Look at the proof");
        tour.shot("event");
        tour.click("confirm");
        tour.wait_gone("confirm");
        tour.wait("item Look at the proof");
        settle(&mut tour);

        tour.click("plan-overview");
        settle(&mut tour);
        tour.click("new-milestone");
        opens(&mut tour, "milestone-name");
        tour.click("milestone-name");
        tour.write("Printed");
        some_day(&mut tour, "milestone-day");
        tour.click("of the milestone Print the text");
        tour.shot("milestone");
        tour.click("confirm");
        tour.wait_gone("confirm");
        tour.wait("milestone Printed");
        tour.click("milestone Printed");
        opens(&mut tour, "milestone-reached");
        tour.click("milestone-reached");
        settle(&mut tour);
        tour.shot("reached");
        tour.click("confirm");
        tour.wait_gone("confirm");
        tour.click("dependencies");
        settle(&mut tour);
        tour.shot("dependencies");
        tour.keys("escape");
        settle(&mut tour);
        tour.shot("list");
        tour.click("plan-overview");
        settle(&mut tour);

        tour.click("item Print the text");
        settle(&mut tour);
        tour.click("task-history");
        settle(&mut tour);
        settle(&mut tour);
        tour.shot("timing");
        tour.keys("escape");
        settle(&mut tour);

        tour.click("view-gantt");
        tour.wait("bar Print the text");
        settle(&mut tour);
        let bar = tour.wait("bar Print the text");
        let onto = gpui::point(bar.center().x + gpui::px(130.), bar.center().y);
        tour.drag_between(bar.center(), onto, |tour| tour.shot("drag"));
        settle(&mut tour);
        settle(&mut tour);
        tour.shot("moved");
        tour.click("view-month");
        tour.wait("in the month Look at the proof");
        settle(&mut tour);
        tour.shot("month");
        act(&mut tour, "archive-project");
        agree(&mut tour);
        tour.wait_gone("confirm");
        // The server keeps a project whose calendar has events, and says why.
        settle(&mut tour);
        act_then(&mut tour, "delete-project");
        agree(&mut tour);
        settle(&mut tour);
        settle(&mut tour);
        tour.shot("kept");
    }
}
