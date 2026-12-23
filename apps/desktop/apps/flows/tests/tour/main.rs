//! Flows, walked through as a person: `OWS_TOUR=… OWS_TOUR_COOKIE=… cargo test -p ows-flows --test tour -- --ignored`.

mod edit;

use ows_shell::testing::tour;
use ows_ui::{Language, tour::Tour};
use std::time::Duration;

fn begin(name: &str, look: &str, language: Language) -> Option<Tour> {
    let entries = vec![ows_flows::entry()];
    let mut tour = tour(name, look, language, (1360., 860.), entries)?;
    tour.wait("card flows");
    tour.click("card flows");
    Some(tour)
}

/// The home, the lists and the library, without changing anything.
fn look_around(look: &str, language: Language) {
    let Some(mut tour) = begin("flows-around", look, language) else {
        return;
    };
    tour.wait("scratch");
    tour.pass(Duration::from_millis(500));
    tour.shot("discover");
    for place in ["mine", "activity", "traces", "catalog"] {
        tour.click(&format!("place {place}"));
        tour.pass(Duration::from_millis(900));
        tour.shot(place);
    }
    for tab in ["mine", "shared", "catalog", "nodes"] {
        tour.click(&format!("place connections/{tab}"));
        tour.pass(Duration::from_millis(700));
        tour.shot(&format!("connections-{tab}"));
    }
}

#[test]
#[ignore = "needs a workspace that runs"]
fn around_light_in_chinese() {
    look_around("slack:light", Language::Chinese);
}
#[test]
#[ignore = "needs a workspace that runs"]
fn around_dark_in_english() {
    look_around("slack.emerald:dark", Language::English);
}
