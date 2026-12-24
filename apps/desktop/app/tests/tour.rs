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

/// Opens every app of "All apps". They are many, so each of the `of` tests takes its part of them.
fn every_app(look: &str, language: Language, part: usize, of: usize) {
    let Some(mut tour) = all(look, language, (1320., 860.)) else {
        return;
    };
    tour.click("app all");
    if part == 0 {
        tour.shot("all");
    }
    let ids: Vec<_> = tour
        .names()
        .iter()
        .filter_map(|name| Some(name.strip_prefix("card ")?.to_owned()))
        .collect();
    for id in ids.into_iter().skip(part).step_by(of) {
        tour.click("app all");
        tour.click(&format!("card {id}"));
        read(&mut tour);
        tour.shot(&id);
    }
}

/// The ways from one app to another.
fn ways(look: &str, language: Language) {
    let Some(mut tour) = all(look, language, (1320., 860.)) else {
        return;
    };
    tour.click("app all");
    tour.click("card tasks");
    read(&mut tour);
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

const LIGHT: (&str, Language) = ("slack:light", Language::Chinese);
const DARK: (&str, Language) = ("slack.emerald:dark", Language::English);

macro_rules! tours {
    ($($name:ident: $act:expr;)*) => {$(
        #[test]
        #[ignore = "needs a workspace that runs"]
        fn $name() {
            $act
        }
    )*};
}
tours! {
    apps_light_1: every_app(LIGHT.0, LIGHT.1, 0, 3);
    apps_light_2: every_app(LIGHT.0, LIGHT.1, 1, 3);
    apps_light_3: every_app(LIGHT.0, LIGHT.1, 2, 3);
    apps_dark_1: every_app(DARK.0, DARK.1, 0, 3);
    apps_dark_2: every_app(DARK.0, DARK.1, 1, 3);
    apps_dark_3: every_app(DARK.0, DARK.1, 2, 3);
    ways_light: ways(LIGHT.0, LIGHT.1);
    ways_dark: ways(DARK.0, DARK.1);
}
