//! The whole client, looked at: every app of the rail in one window, and the ways from one to another.
//! `OWS_TOUR=… OWS_TOUR_COOKIE=… cargo test -p ows-desktop --test tour -- --ignored`.

#[path = "../src/apps.rs"]
mod apps;

use ows_shell::testing::tour;
use ows_ui::{Language, tour::Tour};
use std::time::Duration;

fn all(look: &str, language: Language, size: (f32, f32)) -> Option<Tour> {
    let mut tour = tour("client", look, language, size, apps::all())?;
    tour.wait("online");
    Some(tour)
}

/// What an app reads when it opens is there.
fn read(tour: &mut Tour) {
    tour.pass(Duration::from_millis(400));
    tour.wait_gone("waiting");
    tour.pass(Duration::from_millis(200));
}

fn every_app(look: &str, language: Language) {
    let Some(mut tour) = all(look, language, (1320., 860.)) else {
        return;
    };
    tour.click("app all");
    tour.shot("all");
    let ids: Vec<_> = tour
        .names()
        .iter()
        .filter_map(|name| Some(name.strip_prefix("card ")?.to_owned()))
        .collect();
    for id in ids {
        tour.click("app all");
        tour.click(&format!("card {id}"));
        read(&mut tour);
        tour.shot(&id);
    }
    tour.click("back");
    read(&mut tour);
    tour.shot("back");
    tour.click("forward");
    read(&mut tour);

    // A search result and a notice lead into the app that has the thing.
    for word in ["Globex renewal", "Team handbook", "Grace"] {
        tour.click("find");
        tour.wait("search");
        tour.write(word);
        let found = first(&mut tour, "found ", word);
        tour.click(&found);
        tour.wait_gone("search");
        read(&mut tour);
        tour.shot(&format!("found-{}", word.to_lowercase().replace(' ', "-")));
    }
    tour.click("bell");
    tour.wait("notices");
    let notice = first(&mut tour, "notice ", "");
    tour.click(&notice);
    tour.wait_gone("notices");
    read(&mut tour);
    tour.shot("noticed");
}

/// The first thing on the screen whose name begins like this and holds the word, once there is one.
fn first(tour: &mut Tour, begin: &str, word: &str) -> String {
    let mut names = Vec::new();
    for _ in 0..100 {
        names = tour.names();
        if let Some(name) = names
            .iter()
            .find(|name| name.starts_with(begin) && name.contains(word))
        {
            return name.clone();
        }
        tour.pass(Duration::from_millis(80));
    }
    panic!("no {begin}… is on the screen; there are {names:?}");
}

#[test]
#[ignore = "needs a workspace that runs"]
fn every_app_light() {
    every_app("slack:light", Language::Chinese);
}

#[test]
#[ignore = "needs a workspace that runs"]
fn every_app_dark() {
    every_app("slack.emerald:dark", Language::English);
}
