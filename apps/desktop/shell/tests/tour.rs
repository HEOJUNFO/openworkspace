//! The shell, looked at: `OWS_TOUR=… OWS_TOUR_COOKIE=… cargo test -p ows-shell --test tour -- --ignored`.

use ows_shell::testing::tour;
use ows_ui::Language;

fn walk(look: &str, language: Language) {
    let Some(mut tour) = tour("shell", look, language, (1180., 760.), vec![]) else {
        return;
    };
    tour.wait("online");
    tour.click("bell");
    tour.wait("notices");
    tour.shot("notices");
    tour.keys("escape");
    tour.click("find");
    tour.wait("search");
    tour.write("globex");
    tour.wait("found Globex renewal · Demo");
    tour.shot("search");
    tour.keys("escape");
    tour.click("app settings");
    tour.shot("look");
    tour.click("settings language");
    tour.shot("language");
    tour.click("settings notices");
    tour.shot("notices-settings");
    tour.click("settings account");
    tour.shot("account");
    tour.click("sign-out");
    tour.wait("confirm");
    tour.shot("sign-out");
    tour.click("cancel");
    tour.wait_gone("confirm");
}

#[test]
#[ignore = "needs a workspace that runs"]
fn light_in_chinese() {
    walk("slack:light", Language::Chinese);
}

#[test]
#[ignore = "needs a workspace that runs"]
fn dark_in_english() {
    walk("slack.plum:dark", Language::English);
}
