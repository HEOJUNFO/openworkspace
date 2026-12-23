//! Looking back: the periods, the numbers of each app and what they are made of, and the history itself.

use super::*;

#[test]
#[ignore = "needs a workspace to walk through"]
fn overview_light_in_chinese() {
    walk(LIGHT);
}
#[test]
#[ignore = "needs a workspace to walk through"]
fn overview_dark_in_english() {
    walk(DARK);
}
fn walk(look: (&str, Language)) {
    let Some(mut tour) = open("workbench-overview", look) else {
        return;
    };
    let tour = &mut tour;
    for card in ["metrics", "pending", "files", "states", "week"] {
        assert!(tour.sees(card), "{card} is missing");
    }
    tour.shot("overview");
    tour.scroll("overview", 500.);
    for card in ["projects", "processes", "inbox"] {
        tour.wait(card);
    }
    tour.shot("below");
    tour.scroll("overview", 900.);
    for card in ["history", "secretary", "groups"] {
        tour.wait(card);
    }
    tour.shot("end");
    tour.scroll("overview", -3000.);

    tour.click("period today");
    tour.wait("refresh");
    tour.shot("today");
    tour.click("more-dates");
    tour.wait("period lastWeek");
    tour.shot("periods");
    tour.click("period seven");
    tour.wait("refresh");
    tour.click("more-dates");
    tour.click("period custom");
    tour.wait("confirm");
    tour.shot("dates");
    tour.click("confirm");
    tour.wait_gone("confirm");
    tour.wait("refresh");

    tour.click("metric drive");
    tour.wait("tab 2");
    tour.shot("files");
    tour.click("tab 1");
    tour.pass(Duration::from_millis(200));
    tour.shot("files-made");
    tour.click("tab 0");
    tour.keys("escape");
    tour.wait_gone("panel");

    tour.click("slice tasks 0");
    tour.wait("panel");
    tour.shot("open-tasks");
    tour.click("open-app");
    assert!(led(tour).contains("#/calendar/tasks"));
    tour.click("panel-close");
    tour.wait_gone("panel");
    tour.click("metric mail");
    tour.wait("panel");
    tour.shot("no-mail");
    tour.keys("escape");
    tour.wait_gone("panel");
}

#[test]
#[ignore = "needs a workspace to walk through"]
fn history_light_in_chinese() {
    look_back(LIGHT);
}
#[test]
#[ignore = "needs a workspace to walk through"]
fn history_dark_in_english() {
    look_back(DARK);
}
fn look_back(look: (&str, Language)) {
    let Some(mut tour) = open("workbench-history", look) else {
        return;
    };
    let tour = &mut tour;
    // Something of a project happened, so its card leads to the history of that project alone.
    let activity = tour
        .names()
        .into_iter()
        .find(|name| name.starts_with("activity "));
    if let Some(activity) = activity {
        tour.click(&activity);
        tour.wait("project-off");
        tour.shot("of-project");
        tour.click("project-off");
        tour.wait_gone("project-off");
    }
    tour.scroll("overview", 1400.);
    tour.shot("all");
    tour.click("feed drive");
    tour.pass(Duration::from_millis(400));
    tour.shot("of-files");
    let sort = tour
        .names()
        .into_iter()
        .find(|name| name.starts_with("sort "));
    let sort = sort.expect("a sort of files");
    tour.click(&sort);
    tour.pass(Duration::from_millis(200));
    tour.shot("of-sort");
    tour.click(&sort);
    let today = tour.update(|_, cx| ows_ui::When::clock(cx).now().date());
    tour.click(&format!("pile {today}"));
    tour.wait("whole");
    tour.shot("of-day");
    tour.click("whole");
    tour.wait_gone("whole");
    tour.click("counted");
    tour.pass(Duration::from_millis(200));
    tour.shot("counted");
    tour.click("feed approvals");
    tour.pass(Duration::from_millis(200));
    tour.shot("approvals");
    tour.click("feed all");

    tour.click("reports");
    tour.wait("report next");
    tour.shot("reports");
    tour.click("report pending");
    let led = led(tour);
    assert!(led.contains("#/copilot?prompt="), "{led}");

    tour.scroll("overview", -3000.);
    tour.click("more-dates");
    tour.click("period ninety");
    tour.wait("refresh");
    tour.scroll("overview", 1400.);
    tour.wait("by-month");
    tour.shot("months");
    let month = today.first_of_month();
    tour.click(&format!("pile {month}"));
    tour.wait("by-day");
    tour.shot("month");
}

#[test]
#[ignore = "needs a workspace to walk through"]
fn search_light_in_chinese() {
    search(LIGHT);
}
#[test]
#[ignore = "needs a workspace to walk through"]
fn search_dark_in_english() {
    search(DARK);
}
fn search(look: (&str, Language)) {
    let Some(mut tour) = open("workbench-search", look) else {
        return;
    };
    let tour = &mut tour;
    tour.click("search");
    tour.write("Globex");
    tour.wait("found Globex renewal · Demo");
    tour.wait("passage 0");
    tour.shot("found");
    tour.click("found Globex renewal · Demo");
    let led = led(tour);
    assert!(led.contains("#/"), "{led}");
    tour.click("search");
    tour.keys("escape");
    tour.wait("metrics");
    tour.click("search");
    tour.write("zzqxj");
    tour.pass(Duration::from_millis(600));
    tour.shot("nothing");
}
