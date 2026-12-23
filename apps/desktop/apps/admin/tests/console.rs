//! The console's navigation, home, search and settings, walked through as an administrator:
//! `OWS_TOUR=… OWS_TOUR_COOKIE=… cargo test -p ows-admin --test console -- --ignored`.

mod support;

use ows_ui::Language;
use support::{DARK, LIGHT, console, go};

fn walk((look, language): (&str, Language)) {
    let Some(mut tour) = console("admin-console", look, language) else {
        return;
    };
    tour.wait("incidents");
    tour.wait("card organization.users");
    tour.shot("home");
    tour.click("all apps");
    tour.click("fold security");
    tour.shot("home-all");
    tour.click("search-console");
    tour.write("upload");
    tour.pass(std::time::Duration::from_millis(300));
    tour.shot("search");
    tour.keys("escape");
    go(&mut tour, "/p/console.apps", "turn chat");
    tour.shot("services");
    tour.click("turn chat");
    tour.wait("confirm");
    tour.shot("service-off");
    tour.click("cancel");
    go(&mut tour, "/files", "settings");
    tour.wait("setting files.maxUploadMegabytes");
    tour.shot("settings");
    tour.click("change files.maxUploadMegabytes");
    tour.wait("value");
    tour.shot("setting-change");
    tour.click("cancel");
    tour.click("more files.maxUploadMegabytes");
    tour.wait("explain");
    tour.shot("setting-menu");
    tour.click("explain");
    tour.wait("done");
    tour.shot("setting-explain");
    tour.click("done");
    go(&mut tour, "/workspace", "settings");
    tour.shot("settings-server");
}

#[test]
#[ignore = "needs a workspace that runs"]
fn light_in_chinese() {
    walk(LIGHT);
}
#[test]
#[ignore = "needs a workspace that runs"]
fn dark_in_english() {
    walk(DARK);
}
