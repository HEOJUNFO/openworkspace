//! Groups, walked through as an owner of the workspace who makes a group, writes in it, looks after its members and
//! settings, and deals with what waits for a manager. `OWS_TOUR_OTHER_COOKIE` is someone else's, for the walks that need
//! two people; the last one is of someone who administers nothing.

use gpui_component::WindowExt;
use ows_client::{Address, Api, Client};
use ows_shell::testing::tour;
use ows_ui::{Language, Route, Workspace, tour::Tour};
use serde_json::{Value, json};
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
/// A picture once what is under way has come in. What said that something is done is taken away: it lies over the page.
fn later(tour: &mut Tour, picture: &str) {
    tour.pass(Duration::from_millis(600));
    tour.shot(picture);
    tour.update(|window, cx| window.clear_notifications(cx));
    tour.pass(Duration::from_millis(100));
}
fn agree(tour: &mut Tour) {
    tour.click("confirm");
    tour.wait_gone("confirm");
    tour.pass(Duration::from_millis(500));
}
/// Someone else of the workspace, whose cookie is in `OWS_TOUR_OTHER_COOKIE`: what a walk needs a second person for.
fn other() -> Option<Api> {
    let cookie = std::env::var("OWS_TOUR_OTHER_COOKIE").ok()?;
    let cookie = std::fs::read_to_string(cookie).expect("OWS_TOUR_OTHER_COOKIE names a file");
    let (address, _) = Tour::at()?;
    let address = Address::parse(&address).expect("OWS_TOUR is an address");
    let client = Client::default();
    Some(Api::with_cookie(
        &client,
        address.unencrypted(),
        cookie.trim(),
        "en-US",
    ))
}
fn call(api: &Api, id: &str, input: &Value) -> Value {
    api.call_value(id, input)
        .unwrap_or_else(|error| panic!("{id}: {error:?}"))
}
/// A group that is joined by asking, and in which a manager looks at what others write.
fn gated(api: &Api, name: &str) -> String {
    let settings = json!({
        "joinPolicy": "ask",
        "postPolicy": "organization",
        "archiveVisibility": "organization",
        "moderationPolicy": "all_messages",
        "discoverable": true,
    });
    let group = call(
        api,
        "organization.group.create",
        &json!({ "name": name, "settings": settings }),
    );
    group["id"]
        .as_str()
        .expect("the id of the group")
        .to_owned()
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
    let name = format!("Harbor {}", own(look.1));
    make(&mut tour, &name, false);
    tour.click("view my_groups");
    step(&mut tour, &format!("menu {name}"), "favorite", "menu");
    tour.keys("escape");
    step(
        &mut tour,
        &format!("choose {name}"),
        "choose-none",
        "chosen",
    );
}

fn conversations(look: Look) {
    let Some(mut tour) = groups("groups-talk", look) else {
        return;
    };
    let own = own(look.1);
    make(&mut tour, &format!("Release {own}"), true);
    later(&mut tour, "empty");
    let subject = &format!("Ready for review {own}");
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

/// What waits for a manager: who asks to join, and what was written by someone who may not write unseen.
fn gate(look: Look) {
    let (Some(mut tour), Some(other)) = (groups("groups-gate", look), other()) else {
        return;
    };
    let api = tour.update(|_, cx| Workspace::of(cx).api.clone());
    let id = gated(&api, &format!("Harbor {}", own(look.1)));
    let ask = json!({ "id": id, "message": "I look after the harbor plans." });
    call(&other, "organization.group.join", &ask);
    for subject in ["Berths for May", "Cheap watches"] {
        let topic = json!({ "groupId": id, "subject": subject, "body": "Please have a look." });
        call(&other, "organization.group.topic.create", &topic);
    }
    let route = Route::of(["groups", &id]);
    tour.update(|window, cx| ows_ui::open(route, window, cx));
    tour.click("tab members");
    tour.wait("approve Grace Hopper");
    later(&mut tour, "asked");
    tour.click("approve Grace Hopper");
    tour.wait("record Grace Hopper");
    later(&mut tour, "joined");
    tour.click("tab moderation");
    tour.wait("approve Grace Hopper");
    later(&mut tour, "waiting");
    step(&mut tour, "reject Grace Hopper", "confirm", "reject");
    agree(&mut tour);
    tour.click("approve Grace Hopper");
    tour.wait_gone("approve Grace Hopper");
    later(&mut tour, "none-left");
    tour.click("tab conversations");
    later(&mut tour, "conversations");
}

/// The same group for someone who is not in it, and may not join without being let in.
fn asks(look: Look) {
    let (Some(mut tour), Some(manager)) = (groups("groups-asks", look), other()) else {
        return;
    };
    let name = format!("Lighthouse {}", own(look.1));
    gated(&manager, &name);
    tour.click("view all");
    tour.wait(&format!("record {name}"));
    later(&mut tour, "all");
    tour.click(&format!("record {name}"));
    tour.wait("join");
    later(&mut tour, "group");
    tour.click("join");
    tour.wait_gone("join");
    later(&mut tour, "waits");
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
    waiting_for_a_manager gate
    of_someone_who_asks asks
);
