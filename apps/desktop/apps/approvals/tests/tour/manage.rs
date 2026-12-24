//! Who decides while someone is away, the categories and the numbers.

use crate::common::*;

#[test]
#[ignore = "needs a workspace that runs"]
fn hands_over_while_away() {
    for (look, language) in LOOKS {
        let Some(mut tour) = begin("approvals-away", look, language) else {
            return;
        };
        tour.click("delegations");
        tour.wait("delegate");
        settle(&mut tour);
        if tour.sees("clear-delegate") {
            tour.click("clear-delegate");
            tour.wait_gone("clear-delegate");
        }
        tour.shot("empty");
        tour.click("delegate");
        tour.write("grace");
        tour.wait("found Grace Hopper");
        tour.click("found Grace Hopper");
        tour.click("delegate-reason");
        tour.write("Two days off");
        tour.click("cover-limit");
        settle(&mut tour);
        press(&mut tour, "delegations-page", "cover Time with a customer");
        settle(&mut tour);
        tour.shot("filled");
        press(&mut tour, "delegations-page", "save-delegate");
        opens(&mut tour, "confirm");
        tour.shot("ask");
        tour.click("confirm");
        tour.wait("clear-delegate");
        settle(&mut tour);
        tour.shot("saved");
        press(&mut tour, "delegations-page", "clear-delegate");
        tour.wait_gone("clear-delegate");
        pick(
            &mut tour,
            "delegations-page",
            "agent-template",
            "Time with a customer",
        );
        press(&mut tour, "delegations-page", "agent-most");
        tour.keys("cmd-a");
        tour.write("500");
        tour.click("agent-currency");
        tour.keys("cmd-a");
        tour.write("EUR");
        settle(&mut tour);
        tour.shot("limit");
        press(&mut tour, "delegations-page", "grant");
        opens(&mut tour, "confirm");
        tour.shot("grant");
        tour.click("confirm");
        tour.wait("revoke Time with a customer");
        settle(&mut tour);
        tour.shot("granted");
        press(&mut tour, "delegations-page", "revoke Time with a customer");
        settle(&mut tour);
        if tour.sees("confirm") {
            tour.click("confirm");
        }
        tour.wait_gone("revoke Time with a customer");
    }
}

/// The delegation comes out of a leave request that was approved: `Act leave <run>`, with the run in `OWS_ACTS`. It is
/// walked before the delegation is cleared.
#[test]
#[ignore = "needs a workspace that runs"]
fn follows_a_delegation_to_its_leave() {
    for (look, language) in LOOKS {
        let Some(mut tour) = begin("approvals-leave", look, language) else {
            return;
        };
        let run = std::env::var("OWS_ACTS").expect("the run of the requests that were made");
        tour.click("delegations");
        tour.wait("leave-request");
        settle(&mut tour);
        tour.shot("away");
        tour.click("leave-request");
        tour.wait(&format!("open Act leave {run}"));
        settle(&mut tour);
        tour.shot("leave");
    }
}

#[test]
#[ignore = "needs a workspace that runs"]
fn keeps_categories() {
    for (look, language) in LOOKS {
        let Some(mut tour) = begin("approvals-categories", look, language) else {
            return;
        };
        tour.click("categories");
        tour.wait("category Travel");
        tour.shot("all");
        let name = of_now("Tour");
        tour.click("new-category");
        opens(&mut tour, "category-name");
        tour.write(&name);
        tour.click("icon key");
        tour.shot("new");
        tour.click("confirm");
        press(&mut tour, "categories-page", &format!("up {name}"));
        settle(&mut tour);
        press(&mut tour, "categories-page", &format!("edit {name}"));
        opens(&mut tour, "category-name");
        tour.shot("edit");
        tour.keys("escape");
        tour.wait_gone("category-name");
        press(&mut tour, "categories-page", &format!("switch {name}"));
        opens(&mut tour, "confirm");
        tour.shot("switch");
        tour.click("confirm");
        settle(&mut tour);
        press(&mut tour, "categories-page", &format!("merge {name}"));
        opens(&mut tour, "merge-into");
        tour.click("merge-into");
        tour.wait("choose Other");
        tour.click("choose Other");
        tour.shot("merge");
        tour.click("confirm");
        tour.wait_gone(&format!("merge {name}"));
        settle(&mut tour);
        tour.shot("merged");
    }
}

#[test]
#[ignore = "needs a workspace that runs"]
fn reads_the_numbers() {
    for (look, language) in LOOKS {
        let Some(mut tour) = begin("approvals-numbers", look, language) else {
            return;
        };
        tour.click("analytics");
        tour.wait("export");
        tour.wait("categories");
        settle(&mut tour);
        tour.shot("categories");
        for group in ["templates", "stages", "trend"] {
            press(&mut tour, "analytics-page", group);
            tour.shot(group);
        }
        tour.scroll("analytics-page", -2000.);
        tour.click("report-filters");
        settle(&mut tour);
        tour.shot("filters");
        pick(
            &mut tour,
            "analytics-page",
            "filter-template",
            "Time with a customer",
        );
        settle(&mut tour);
        let name = of_now("Tour");
        tour.click("save-report");
        opens(&mut tour, "report-name");
        tour.write(&name);
        tour.shot("save");
        tour.click("confirm");
        tour.wait("remove-report");
        settle(&mut tour);
        tour.shot("saved");
        let file = std::env::temp_dir().join(format!("{name}.csv"));
        tour.answer([file.clone()]);
        tour.click("export");
        tour.until("the file", |_| {
            std::fs::read_to_string(&file)
                .ok()
                .filter(|text| text.contains("Time with a customer"))
        });
        let _ = std::fs::remove_file(&file);
        tour.click("remove-report");
        agree(&mut tour);
        tour.wait_gone("remove-report");
        press(&mut tour, "analytics-page", "templates");
        press(&mut tour, "analytics-page", "line Time with a customer");
        let listed = (0..80).any(|_| {
            tour.pass(std::time::Duration::from_millis(100));
            tour.names().iter().any(|name| name.starts_with("request "))
        });
        assert!(listed, "the requests behind the line");
        settle(&mut tour);
        tour.shot("followed");
    }
}
