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
        vec![ows_approvals::entry()],
    )?;
    tour.wait("card approvals");
    tour.click("card approvals");
    tour.wait("awaiting_me");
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
/// Opens a button's menu and takes one of its entries.
pub fn pick(tour: &mut Tour, pane: &str, name: &str, label: &str) {
    press(tour, pane, name);
    settle(tour);
    let wanted = format!("choose {label}");
    // A long menu scrolls: what is below its edge is not drawn yet.
    for _ in 0..6 {
        if tour.sees(&wanted) {
            break;
        }
        let shown = tour.names();
        let some = shown.iter().find(|name| name.starts_with("choose "));
        tour.scroll(&some.expect("an open menu").clone(), 120.);
        settle(tour);
    }
    tour.click(&wanted);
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
