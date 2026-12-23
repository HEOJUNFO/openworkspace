//! Approvals, walked through as a person: `OWS_TOUR=… OWS_TOUR_COOKIE=… cargo test -p ows-approvals --test tour --
//! --ignored`.

use ows_shell::testing::tour;
use ows_ui::{Language, tour::Tour};
use std::time::Duration;

const LOOKS: [(&str, Language); 2] = [
    ("slack:light", Language::Chinese),
    ("slack.emerald:dark", Language::English),
];

/// Opens the app in one language and look.
fn begin(name: &str, look: &str, language: Language) -> Option<Tour> {
    let mut tour = tour(
        name,
        look,
        language,
        (1360., 860.),
        vec![ows_approvals::entry()],
    )?;
    tour.wait("card approvals");
    tour.click("card approvals");
    tour.wait("awaiting_me");
    Some(tour)
}
fn settle(tour: &mut Tour) {
    tour.pass(Duration::from_millis(500));
}

#[test]
#[ignore = "needs a workspace that runs"]
fn lists() {
    for (look, language) in LOOKS {
        let Some(mut tour) = begin("approvals-lists", look, language) else {
            return;
        };
        settle(&mut tour);
        tour.shot("waiting");
        for view in ["sent", "decided_by_me", "copied_to_me", "all", "records"] {
            tour.click(view);
            settle(&mut tour);
            tour.shot(view);
        }
        tour.click("awaiting_me");
        tour.wait("request Visit Initech");
        tour.click("request Visit Initech");
        tour.wait("approve");
        settle(&mut tour);
        tour.shot("request");
    }
}

/// A name of its own for what a tour makes.
fn of_now(words: &str) -> String {
    let now = std::time::SystemTime::UNIX_EPOCH.elapsed().unwrap();
    format!("{words} {}", now.as_millis())
}
/// Scrolls a pane until something in it can be clicked. What is out of sight is not drawn, so it is looked for
/// downwards first and then upwards.
fn reach(tour: &mut Tour, pane: &str, name: &str) {
    let within = tour.wait(pane);
    for step in 0..60 {
        if tour.sees(name) {
            let at = tour.wait(name);
            let below = f32::from(at.bottom() - within.bottom()) + 12.;
            let above = f32::from(within.top() - at.top()) + 12.;
            match (below > 0., above > 0.) {
                (true, false) => tour.scroll(pane, below),
                (false, true) => tour.scroll(pane, -above),
                _ => return,
            }
        } else {
            tour.scroll(pane, if step < 20 { 300. } else { -300. });
        }
        tour.pass(Duration::from_millis(40));
    }
    panic!("{name} does not come into view: {:?}", tour.names());
}
fn press(tour: &mut Tour, pane: &str, name: &str) {
    reach(tour, pane, name);
    tour.click(name);
}
/// Opens a button's menu and takes one of its entries.
fn pick(tour: &mut Tour, pane: &str, name: &str, label: &str) {
    press(tour, pane, name);
    tour.wait(&format!("choose {label}"));
    tour.click(&format!("choose {label}"));
}

#[test]
#[ignore = "needs a workspace that runs"]
fn writes_a_request() {
    for (look, language) in LOOKS {
        let Some(mut tour) = begin("approvals-new", look, language) else {
            return;
        };
        tour.click("new-request");
        tour.wait("find-template");
        settle(&mut tour);
        tour.shot("chooser");
        tour.click("find-template");
        tour.write("event req");
        tour.wait("template Event request");
        tour.shot("found");
        tour.keys("enter");
        tour.wait("paper");
        settle(&mut tour);
        // A draft of an earlier walk is thrown away.
        if tour.sees("discard") {
            tour.click("discard");
            tour.wait("confirm");
            tour.click("confirm");
            tour.wait_gone("discard");
            settle(&mut tour);
        }
        tour.shot("paper");
        // Going on with gaps shows them.
        press(&mut tour, "paper", "section-after");
        settle(&mut tour);
        tour.shot("gaps");
        press(&mut tour, "paper", "request-title");
        let title = of_now("Tour: summer meeting");
        tour.write(&title);
        press(&mut tour, "paper", "field Event");
        tour.write("Summer meeting");
        press(&mut tour, "paper", "field Reason");
        tour.write("Everyone meets once a year.");
        // The third week of a month always has every day.
        press(&mut tour, "paper", "field Day");
        settle(&mut tour);
        tour.shot("day");
        let field = tour.wait("field Day");
        tour.click_at(gpui::point(
            field.left() + gpui::px(94.),
            field.top() + gpui::px(170.),
        ));
        settle(&mut tour);
        press(&mut tour, "paper", "field Start");
        tour.write("9:30");
        press(&mut tour, "paper", "field Budget");
        tour.write("3200.50");
        press(&mut tour, "paper", "field Guests");
        tour.write("40");
        pick(&mut tour, "paper", "field Do people travel?", "Yes");
        settle(&mut tour);
        tour.shot("filled");
        press(&mut tour, "paper", "section-after");
        settle(&mut tour);
        press(&mut tour, "paper", "How they travel: Train");
        press(&mut tour, "paper", "What they need: Hotel");
        press(&mut tour, "paper", "What they need: Taxi");
        settle(&mut tour);
        tour.shot("travel");
        press(&mut tour, "paper", "section-after");
        press(&mut tour, "paper", "field Host");
        tour.write("grace");
        tour.wait("found Grace Hopper");
        tour.shot("host");
        tour.click("found Grace Hopper");
        pick(&mut tour, "paper", "field Department", "/Engineering");
        press(&mut tour, "paper", "field Offers");
        settle(&mut tour);
        tour.shot("offers");
        tour.keys("escape");
        tour.wait_gone("confirm");
        press(&mut tour, "paper", "cell What 1");
        tour.write("Room");
        press(&mut tour, "paper", "cell Quantity 1");
        tour.write("2");
        press(&mut tour, "paper", "cell Unit price 1");
        tour.write("900");
        press(&mut tour, "paper", "add-row Costs");
        press(&mut tour, "paper", "cell What 2");
        tour.write("Lunch");
        press(&mut tour, "paper", "cell Quantity 2");
        tour.write("40");
        press(&mut tour, "paper", "cell Unit price 2");
        tour.write("18");
        settle(&mut tour);
        tour.shot("rows");
        press(&mut tour, "paper", "How sure are you?: 4");
        press(&mut tour, "paper", "field How important is it?");
        press(&mut tour, "paper", "Rooms: Morning Large");
        press(&mut tour, "paper", "Rooms: Afternoon Small");
        press(&mut tour, "paper", "Equipment: Morning Screen");
        press(&mut tour, "paper", "Equipment: Morning Sound");
        press(&mut tour, "paper", "field Contact");
        tour.write("venue@example.com");
        press(&mut tour, "paper", "field The venue knows about it");
        settle(&mut tour);
        tour.shot("rest");
        press(&mut tour, "paper", "copy-to");
        tour.write("elena");
        tour.wait("found Elena Vance \u{b7} Demo");
        tour.click("found Elena Vance \u{b7} Demo");
        settle(&mut tour);
        tour.shot("end");
        tour.click("send");
        tour.wait(&format!("request {title}"));
        tour.wait("request-menu");
        settle(&mut tour);
        tour.shot("sent");
    }
}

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
        tour.wait("confirm");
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
        press(&mut tour, "delegations-page", "grant");
        tour.wait("confirm");
        tour.shot("grant");
        tour.click("confirm");
        tour.wait("revoke Time with a customer");
        settle(&mut tour);
        tour.shot("granted");
        press(&mut tour, "delegations-page", "revoke Time with a customer");
        tour.wait_gone("revoke Time with a customer");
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
        tour.wait("category-name");
        tour.write(&name);
        tour.click("icon key");
        tour.shot("new");
        tour.click("confirm");
        press(&mut tour, "categories-page", &format!("up {name}"));
        settle(&mut tour);
        press(&mut tour, "categories-page", &format!("edit {name}"));
        tour.wait("category-name");
        tour.shot("edit");
        tour.keys("escape");
        tour.wait_gone("category-name");
        press(&mut tour, "categories-page", &format!("switch {name}"));
        tour.wait("confirm");
        tour.shot("switch");
        tour.click("confirm");
        settle(&mut tour);
        press(&mut tour, "categories-page", &format!("merge {name}"));
        tour.wait("merge-into");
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
        tour.wait("report-name");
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
        tour.wait("confirm");
        tour.click("confirm");
        tour.wait_gone("remove-report");
        press(&mut tour, "analytics-page", "templates");
        press(&mut tour, "analytics-page", "line Time with a customer");
        tour.wait("request Visit Initech");
        settle(&mut tour);
        tour.shot("followed");
    }
}
