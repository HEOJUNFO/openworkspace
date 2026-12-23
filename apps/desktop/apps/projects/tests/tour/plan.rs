//! What a plan holds besides its tasks: milestones made on the way, connections drawn on the timeline, events made on
//! a day of the month, and the people who take part.

use crate::common::*;

/// Makes a task in the section that is open. `day` is one of the buttons that choose a day.
fn task(tour: &mut ows_ui::tour::Tour, title: &str, day: Option<&str>) {
    tour.click("create");
    settle(tour);
    tour.click("create-task");
    opens(tour, "task-title");
    tour.click("task-title");
    tour.write(title);
    if let Some(day) = day {
        tour.click(day);
    }
    settle(tour);
}

#[test]
#[ignore = "needs a workspace that runs"]
fn draws_a_plan() {
    for (look, language) in LOOKS {
        let Some(mut tour) = begin("projects-plan", look, language) else {
            return;
        };
        tour.wait("begin-project");
        fresh(&mut tour, "Tour plan");
        section(&mut tour, "progress");
        task(&mut tour, "Agree on the price", Some("task-today"));
        tour.click("extra-marks");
        settle(&mut tour);
        tour.click("new-mark");
        settle(&mut tour);
        tour.click("mark-title");
        tour.write("Signed");
        some_day(&mut tour, "mark-day");
        tour.shot("mark");
        tour.click("confirm");
        tour.wait_gone("confirm");
        tour.wait("item Agree on the price");
        task(&mut tour, "Sign the contract", Some("task-tomorrow"));
        tour.click("confirm");
        tour.wait_gone("confirm");
        tour.wait("item Sign the contract");
        task(&mut tour, "Thank everyone", None);
        tour.click("confirm");
        tour.wait_gone("confirm");
        tour.wait("item Thank everyone");
        settle(&mut tour);

        tour.click("view-gantt");
        tour.wait("bar Sign the contract");
        settle(&mut tour);
        let from = tour.wait("line from Agree on the price").center();
        let onto = tour.wait("bar Sign the contract").center();
        tour.drag_between(from, onto, |tour| tour.shot("line"));
        settle(&mut tour);
        settle(&mut tour);
        tour.shot("connected");
        tour.click("unscheduled");
        settle(&mut tour);
        tour.shot("unscheduled");
        if tour.sees("view-list") {
            tour.click("view-list");
            settle(&mut tour);
        }
        if !tour.sees("milestone Signed") {
            tour.click("plan-overview");
            settle(&mut tour);
        }
        tour.click("dependencies");
        settle(&mut tour);
        tour.shot("dependencies");
        tour.keys("escape");
        settle(&mut tour);
        tour.click("milestone Signed");
        opens(&mut tour, "remove-milestone");
        tour.click("remove-milestone");
        settle(&mut tour);
        if tour.sees("confirm") {
            tour.click("confirm");
        }
        tour.wait_gone("milestone Signed");
        settle(&mut tour);
        tour.shot("removed");

        // A double click on a day of the month begins an event there.
        tour.click("view-month");
        settle(&mut tour);
        let shown = tour.names();
        let day = shown.iter().filter(|name| name.starts_with("month day "));
        let day = day.clone().nth(17).expect("a day of the month").clone();
        tour.double_click(&day);
        opens(&mut tour, "event-title");
        tour.shot("day");
        tour.keys("escape");
        tour.wait_gone("event-title");
        act(&mut tour, "archive-project");
        agree(&mut tour);
        tour.wait_gone("confirm");
    }
}

#[test]
#[ignore = "needs a workspace that runs"]
fn changes_who_takes_part() {
    for (look, language) in LOOKS {
        let Some(mut tour) = begin("projects-people", look, language) else {
            return;
        };
        tour.wait("begin-project");
        fresh(&mut tour, "Tour people");
        section(&mut tour, "people");
        tour.click("add-person");
        opens(&mut tour, "find-person");
        tour.click("find-person");
        tour.write("grace");
        tour.wait("found Grace Hopper");
        tour.click("found Grace Hopper");
        settle(&mut tour);
        tour.click("confirm");
        tour.wait("edit Grace Hopper");
        tour.wait_gone("confirm");
        settle(&mut tour);
        tour.click("link-group");
        opens(&mut tour, "group-chosen");
        tour.shot("groups");
        tour.keys("escape");
        settle(&mut tour);
        section(&mut tour, "communication");
        tour.click("meet-now");
        opens(&mut tour, "room-title");
        tour.click("invite-all");
        settle(&mut tour);
        tour.shot("invited");
        tour.keys("escape");
        settle(&mut tour);
        section(&mut tour, "people");
        tour.click("edit Grace Hopper");
        opens(&mut tour, "remove-person");
        tour.shot("edit");
        tour.click("remove-person");
        tour.wait_gone("edit Grace Hopper");
        settle(&mut tour);
        tour.shot("removed");
        clear(&mut tour);
    }
}
