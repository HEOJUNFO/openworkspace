//! Groups, walked through as an owner of the workspace who makes a group, writes in it, looks after its members and
//! settings, and deals with what waits for a manager.

use ows_shell::testing::tour;
use ows_ui::{Language, tour::Tour};
use std::time::Duration;

type Look<'a> = (&'a str, Language);

/// What a walk writes is told apart by its language and by when it ran: each leaves what it made.
fn own(language: Language) -> String {
    let language = match language {
        Language::Chinese => "zh",
        _ => "en",
    };
    let since = std::time::SystemTime::UNIX_EPOCH.elapsed();
    format!(
        "{language}{}",
        since.map_or(0, |since| since.as_secs() % 100_000)
    )
}
fn groups(name: &str, (look, language): Look) -> Option<Tour> {
    let mut tour = tour(
        name,
        look,
        language,
        (1360., 860.),
        vec![ows_groups::entry()],
    )?;
    tour.wait("card groups");
    tour.click("card groups");
    tour.wait("view all");
    Some(tour)
}
fn step(tour: &mut Tour, click: &str, there: &str, picture: &str) {
    tour.click(click);
    tour.wait(there);
    later(tour, picture);
}
fn later(tour: &mut Tour, picture: &str) {
    tour.pass(Duration::from_millis(600));
    tour.shot(picture);
}
fn agree(tour: &mut Tour) {
    tour.click("confirm");
    tour.wait_gone("confirm");
    tour.pass(Duration::from_millis(500));
}
/// The group that everyone of a department is in. Its name comes from the server, in the language of the tour.
fn of_department(tour: &mut Tour) -> String {
    tour.click("view all");
    tour.wait("choose-all");
    let names = tour.names();
    let mut rest = names
        .iter()
        .filter_map(|name| name.strip_prefix("record Engineering"));
    rest.next().expect("a group of the department").to_owned()
}
/// Makes a group with Grace in it, and ends on its page.
fn make(tour: &mut Tour, name: &str, asks: bool) {
    tour.click("create");
    tour.wait("confirm");
    tour.click("name");
    tour.write(name);
    tour.click("description");
    tour.write("Where the release is talked through.");
    if asks {
        later(tour, "create");
    }
    tour.scroll("description", 700.);
    tour.click("members");
    tour.write("grace");
    tour.wait("found Grace Hopper");
    if asks {
        later(tour, "create-members");
    }
    tour.click("found Grace Hopper");
    agree(tour);
    tour.wait("compose");
}
fn write(tour: &mut Tour, subject: &str) {
    tour.click("compose");
    tour.wait("subject");
    tour.click("subject");
    tour.write(subject);
    tour.click("body");
    tour.write("The build is ready to be looked at.");
}

fn views(look: Look) {
    let Some(mut tour) = groups("groups-views", look) else {
        return;
    };
    for view in ["my_groups", "recent", "all", "favorite", "stars"] {
        tour.click(&format!("view {view}"));
        later(&mut tour, view);
        assert!(!tour.sees("retry"), "{view} was not read");
    }
    let rest = of_department(&mut tour);
    step(
        &mut tour,
        &format!("menu Engineering{rest}"),
        "favorite",
        "menu",
    );
    tour.keys("escape");
    let choose = format!("choose Engineering{rest}");
    step(&mut tour, &choose, "choose-none", "chosen");
}

fn conversations(look: Look) {
    let Some(mut tour) = groups("groups-talk", look) else {
        return;
    };
    let name = format!("Release {}", own(look.1));
    make(&mut tour, &name, true);
    later(&mut tour, "empty");
    let subject = "Ready for review";
    write(&mut tour, subject);
    later(&mut tour, "write");
    agree(&mut tour);
    tour.wait(&format!("topic {subject}"));
    tour.wait("reply");
    later(&mut tour, "topic");
    tour.click("reply");
    tour.write("Looked at it: good to go.");
    tour.click("send");
    later(&mut tour, "replied");
    tour.click(&format!("star {subject}"));
    tour.click("favorite");
    later(&mut tour, "starred");
    tour.click("view stars");
    tour.wait(&format!("record {subject}"));
    later(&mut tour, "stars");
    tour.click(&format!("record {subject}"));
    tour.wait("reply");
    // The group becomes an inbox that its members work through together.
    tour.click("tab settings");
    tour.wait("edit-policies");
    later(&mut tour, "settings");
    step(&mut tour, "edit-policies", "inbox", "policies");
    tour.click("inbox");
    agree(&mut tour);
    tour.click("tab conversations");
    tour.click(&format!("topic {subject}"));
    tour.wait("assignee");
    step(&mut tour, "status", "status resolved", "status");
    tour.click("status resolved");
    later(&mut tour, "resolved");
    step(&mut tour, "assignee", "confirm", "assignee");
    tour.click("cancel");
    tour.click("note");
    tour.wait("confirm");
    tour.keys("tab");
    later(&mut tour, "note");
}

fn members(look: Look) {
    let Some(mut tour) = groups("groups-members", look) else {
        return;
    };
    make(&mut tour, &format!("Crew {}", own(look.1)), false);
    tour.click("tab members");
    tour.wait("record Grace Hopper");
    later(&mut tour, "list");
    step(&mut tour, "add-members", "confirm", "add");
    tour.click("who");
    tour.write("marcus");
    tour.wait("found Marcus Chen · Demo");
    tour.click("found Marcus Chen · Demo");
    agree(&mut tour);
    tour.wait("record Marcus Chen · Demo");
    later(&mut tour, "added");
    step(&mut tour, "menu Marcus Chen · Demo", "to-manager", "menu");
    tour.click("to-manager");
    later(&mut tour, "manager");
    tour.click("menu Marcus Chen · Demo");
    step(&mut tour, "remove", "confirm", "remove");
    agree(&mut tour);
    tour.wait_gone("record Marcus Chen · Demo");
    tour.click("tab about");
    later(&mut tour, "about");
    tour.click("tab settings");
    tour.wait("edit-details");
    step(&mut tour, "edit-details", "confirm", "details");
    tour.click("cancel");
    step(&mut tour, "edit-mail", "confirm", "mail");
    tour.click("cancel");
    step(&mut tour, "link-space", "confirm", "space");
    tour.click("cancel");
    tour.click("tab moderation");
    later(&mut tour, "moderation");
    step(&mut tour, "leave", "confirm", "leave");
}

/// A group that belongs to a department, which its members and settings come from.
fn department(look: Look) {
    let Some(mut tour) = groups("groups-department", look) else {
        return;
    };
    let rest = of_department(&mut tour);
    tour.click(&format!("record Engineering{rest}"));
    tour.wait("tab members");
    later(&mut tour, "talk");
    tour.click("tab members");
    later(&mut tour, "members");
    tour.click("tab settings");
    later(&mut tour, "settings");
}

macro_rules! walks {
    ($($name:ident $walk:ident)*) => { $(
        mod $name {
            use ows_ui::Language;
            #[test]
            #[ignore = "needs a workspace that runs"]
            fn light_in_chinese() {
                super::$walk(("slack:light", Language::Chinese));
            }
            #[test]
            #[ignore = "needs a workspace that runs"]
            fn dark_in_english() {
                super::$walk(("slack.emerald:dark", Language::English));
            }
        }
    )* };
}
walks!(
    all_views views
    inbox conversations
    people members
    of_a_department department
);
