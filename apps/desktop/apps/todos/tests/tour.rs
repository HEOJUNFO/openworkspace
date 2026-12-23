//! The to-dos, walked through as a person: `OWS_TOUR=… OWS_TOUR_COOKIE=… cargo test -p ows-todos --test tour -- --ignored`.

use ows_shell::testing::tour;
use ows_ui::Language;

fn walk(look: &str, language: Language, mark: &str) {
    let entries = vec![ows_todos::entry()];
    let Some(mut tour) = tour("todos", look, language, (1280., 800.), entries) else {
        return;
    };
    tour.wait("card tasks");
    tour.click("card tasks");
    tour.wait("view all");
    // A list of its own, so that the tour finds what it made.
    let now = std::time::SystemTime::UNIX_EPOCH.elapsed().unwrap();
    let list = format!("Tour {mark} {}", now.as_secs());
    tour.click("new-list");
    tour.wait("confirm");
    tour.write(&list);
    tour.shot("new-list");
    tour.keys("enter");
    tour.wait(&format!("list {list}"));
    tour.click(&format!("list {list}"));
    tour.wait("empty");
    tour.shot("empty");
    for title in ["Book the venue", "Send the invitations"] {
        tour.click("add");
        tour.write(title);
        tour.keys("enter");
        tour.wait(&format!("item {title}"));
    }
    tour.click("star Book the venue");
    tour.wait("starred Book the venue");
    tour.click("item Book the venue");
    tour.wait("detail");
    tour.click("add-step");
    tour.write("Ask for prices");
    tour.keys("enter");
    tour.wait("step-tick Ask for prices");
    tour.click("notes");
    tour.write("Forty people, near the station");
    tour.click("title");
    tour.click("due");
    tour.pass(std::time::Duration::from_millis(300));
    tour.shot("due");
    tour.keys("escape");
    tour.click("people");
    tour.write("el");
    tour.wait("found Elena Vance \u{b7} Demo");
    tour.shot("people");
    tour.click("found Elena Vance \u{b7} Demo");
    tour.wait("chosen Elena Vance \u{b7} Demo");
    tour.shot("detail");
    // Finishing asks about the open step.
    tour.click("finish");
    tour.wait("only-this");
    tour.shot("steps");
    tour.click("confirm");
    tour.wait("done");
    tour.click("done");
    tour.wait("tick Book the venue");
    tour.shot("completed");
    tour.click("tick Book the venue");
    tour.wait_gone("done");
    tour.click("close-detail");
    for view in ["today", "starred", "all"] {
        tour.click(&format!("view {view}"));
        tour.shot(view);
    }
    tour.click(&format!("list {list}"));
    tour.click("list-menu");
    tour.wait("delete-list");
    tour.shot("list-menu");
    tour.click("delete-list");
    tour.wait("confirm");
    tour.shot("delete-list");
    tour.click("confirm");
    tour.wait_gone(&format!("list {list}"));
}

#[test]
#[ignore = "needs a workspace that runs"]
fn light_in_chinese() {
    walk("slack:light", Language::Chinese, "one");
}

#[test]
#[ignore = "needs a workspace that runs"]
fn dark_in_english() {
    walk("slack.emerald:dark", Language::English, "two");
}
