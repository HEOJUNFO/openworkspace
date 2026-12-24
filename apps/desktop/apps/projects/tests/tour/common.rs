//! What every walk needs: opening the app, scrolling to a control, and answering a dialog.

use ows_client::{Address, Api, Client};
use ows_shell::testing::tour;
use ows_ui::{Language, tour::Tour};
use serde_json::{Value, json};
use std::time::Duration;

pub const LOOKS: [(&str, Language); 2] = [
    ("slack:light", Language::Chinese),
    ("slack.emerald:dark", Language::English),
];

/// Opens the app in one language and look.
pub fn begin(name: &str, look: &str, language: Language) -> Option<Tour> {
    let mut tour = tour(
        name,
        look,
        language,
        (1360., 860.),
        vec![ows_projects::entry()],
    )?;
    tour.wait("card projects");
    tour.click("card projects");
    tour.wait("scope all");
    Some(tour)
}
pub fn settle(tour: &mut Tour) {
    tour.pass(Duration::from_millis(500));
}

/// A name of its own for what a tour makes.
pub fn of_now(words: &str) -> String {
    let now = std::time::SystemTime::UNIX_EPOCH.elapsed().unwrap();
    format!("{words} {}", now.as_millis())
}
/// Scrolls a pane until something in it can be clicked, clear of the messages in the corner. What is out of sight is
/// not drawn, so it is looked for downwards first and then upwards.
pub fn reach(tour: &mut Tour, pane: &str, name: &str) {
    let within = tour.wait(pane);
    let mut before = None;
    for step in 0..60 {
        if tour.sees(name) {
            let at = tour.wait(name);
            let below = f32::from(at.bottom() - within.bottom()) + 84.;
            let above = f32::from(within.top() - at.top()) + 12.;
            // At an end of the pane nothing moves any more: that is as far as it goes.
            if (below <= 0. && above <= 0.) || before == Some(at) {
                return;
            }
            tour.scroll(pane, if below > 0. { below } else { -above });
            before = Some(at);
        } else {
            tour.scroll(pane, if step < 20 { 300. } else { -300. });
        }
        tour.pass(Duration::from_millis(40));
    }
    panic!("{name} does not come into view: {:?}", tour.names());
}
pub fn press(tour: &mut Tour, pane: &str, name: &str) {
    reach(tour, pane, name);
    tour.click(name);
}
/// Waits until a dialog stands still: it slides in.
pub fn opens(tour: &mut Tour, name: &str) {
    tour.wait(name);
    settle(tour);
}
/// Presses the button of a dialog that does what it says.
pub fn agree(tour: &mut Tour) {
    opens(tour, "confirm");
    tour.click("confirm");
}
/// Opens a project out of the list.
pub fn project(tour: &mut Tour, title: &str) {
    let name = format!("project {title}");
    tour.wait(&name);
    tour.click(&name);
    tour.wait("section progress");
    settle(tour);
}
/// Opens the project the walks are made in.
pub fn atlas(tour: &mut Tour) {
    project(tour, "Atlas launch");
}
/// Opens the project that has what few projects have: an earlier one with a flow, a task that is talked about in three
/// meetings, a day with more than a month shows, and a chat with news a model may sum up.
pub fn quay(tour: &mut Tour) {
    let news = json!({ "signals": [
        { "index": 1, "kind": "risk", "text": "The permit may come late: the harbor office asks about the crane." },
        { "index": 0, "kind": "progress", "text": "The signs are ready a day early." },
    ] });
    answers("harbor office", [json!({ "text": news.to_string() })]);
    project(tour, "Quay opening");
}
pub fn section(tour: &mut Tour, name: &str) {
    let wanted = format!("section {name}");
    if !tour.sees(&wanted) {
        tour.click("more-sections");
        settle(tour);
    }
    tour.click(&wanted);
    tour.wait(&format!("project {name}"));
    settle(tour);
    settle(tour);
}

/// Chooses a day in the month that a field shows below itself: the third week of a month always has every day.
pub fn some_day(tour: &mut Tour, name: &str) {
    tour.click(name);
    settle(tour);
    let field = tour.wait(name);
    // Low in the window the calendar opens upwards.
    let down = if field.top() > gpui::px(600.) {
        -86.
    } else {
        170.
    };
    tour.click_at(gpui::point(
        field.left() + gpui::px(94.),
        field.top() + gpui::px(down),
    ));
    settle(tour);
}
/// Begins a project and waits until it is open.
pub fn fresh(tour: &mut Tour, words: &str) -> String {
    let title = of_now(words);
    tour.click("begin-project");
    opens(tour, "project-name");
    tour.click("project-name");
    tour.write(&title);
    tour.click("confirm");
    tour.wait("section progress");
    tour.wait_gone("confirm");
    settle(tour);
    title
}
/// Chooses an entry of the menu with the actions of a project.
pub fn act(tour: &mut Tour, name: &str) {
    tour.click("project-more");
    settle(tour);
    tour.click(name);
}
/// Chooses an entry that is offered once the server has the project in another state.
pub fn act_then(tour: &mut Tour, name: &str) {
    for _ in 0..12 {
        settle(tour);
        tour.click("project-more");
        settle(tour);
        if tour.sees(name) {
            break;
        }
        tour.keys("escape");
    }
    tour.click(name);
}
/// Archives and deletes the open project, so that a walk leaves nothing behind.
pub fn clear(tour: &mut Tour) {
    act(tour, "archive-project");
    agree(tour);
    tour.wait_gone("confirm");
    act_then(tour, "delete-project");
    agree(tour);
    tour.wait("begin-project");
}
/// The first thing on the screen whose name begins so, for what is named after the data.
pub fn first(tour: &mut Tour, begins: &str) -> String {
    for _ in 0..20 {
        settle(tour);
        let shown = tour.names();
        if let Some(found) = shown.into_iter().find(|name| name.starts_with(begins)) {
            return found;
        }
    }
    panic!("nothing begins with {begins}: {:?}", tour.names());
}
/// Whether the workspace has a model to ask.
pub fn has_model() -> bool {
    let (address, cookie) = Tour::at().expect("a workspace that runs");
    let address = Address::parse(&address).expect("OWS_TOUR is an address");
    let api = Api::with_cookie(&Client::default(), address.unencrypted(), &cookie, "en-US");
    let session = api.get::<Value>("/workspace-api/session");
    session.expect("the workspace answers")["modelsConfigured"] == true
}
/// Tells the stand-in for a model, `tests/support/model-stub.mjs` at `OWS_TOUR_MODEL`, what to answer the questions
/// that say `mark`, in this order. False where there is none.
pub fn answers(mark: &str, responses: impl IntoIterator<Item = Value>) -> bool {
    let Ok(model) = std::env::var("OWS_TOUR_MODEL") else {
        return false;
    };
    let responses = responses.into_iter().map(|mut response| {
        response["promptIncludes"] = mark.into();
        response
    });
    let script = json!({ "model": "gpt-4.1", "responses": responses.collect::<Vec<_>>() });
    let address = Address::parse(&model).expect("OWS_TOUR_MODEL is an address");
    let stub = Api::with_cookie(&Client::default(), address.unencrypted(), "", "en-US");
    stub.post::<Value>("/stub/script", &script)
        .expect("the stand-in takes a script");
    true
}
/// A provider that asks for two seconds. The workspace waits and asks again, which leaves time to look at the wait.
pub fn busy() -> Value {
    json!({ "status": 429, "retryAfter": 2 })
}
/// Where the last button led. No other app is in these walks, so its place goes to the browser, which only says so.
pub fn led(tour: &mut Tour, to: &str) {
    settle(tour);
    let opened = tour.opened();
    let last = opened.last().expect("a button that leads somewhere");
    assert!(last.contains(to), "{to} is not in {last}");
}
