//! The shell, looked at: `OWS_TOUR=… OWS_TOUR_COOKIE=… cargo test -p ows-shell --test tour -- --ignored`.

use ows_shell::{
    testing::tour,
    updates::{State, Updates},
};
use ows_ui::Language;

fn walk(look: &str, language: Language) {
    let Some(mut tour) = tour("shell", look, language, (1180., 760.), vec![]) else {
        return;
    };
    tour.wait("online");
    tour.click("bell");
    tour.wait("notices");
    tour.shot("notices");
    // It leaves for the page, which this shell has no app for: the list closes, and the address is the browser's.
    tour.click("notices-page");
    tour.wait_gone("notices");
    let gone = tour.opened();
    assert!(
        gone.iter().any(|at| at.ends_with("/notifications")),
        "{gone:?}"
    );
    tour.click("find");
    tour.wait("search");
    tour.write("globex");
    tour.wait("found Globex renewal · Demo");
    tour.shot("search");
    tour.keys("escape");
    tour.click("me");
    tour.wait("account-quiet");
    tour.shot("account-menu");
    tour.click("account-quiet");
    tour.wait("quiet");
    tour.shot("quiet");
    tour.keys("escape");
    tour.wait_gone("quiet");
    // The keys reach it too.
    tour.click("me");
    tour.wait("account-settings");
    tour.keys("up");
    tour.keys("enter");
    tour.wait("settings account");
    tour.shot("look");
    tour.click("settings language");
    tour.shot("language");
    tour.click("settings notices");
    tour.shot("notices-settings");
    tour.click("settings computer");
    tour.shot("computer");
    for (name, state) in [
        ("update-never", State::Never),
        (
            "update-fetching",
            State::Fetching {
                version: "0.3.0".into(),
                part: 42,
            },
        ),
        ("update-failed", State::Failed("shell.update.altered")),
        (
            "update-ready",
            State::Ready {
                version: "0.3.0".into(),
                package: "nowhere".into(),
            },
        ),
    ] {
        tour.update(move |_, cx| Updates::pretend(state, cx));
        tour.shot(name);
    }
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
