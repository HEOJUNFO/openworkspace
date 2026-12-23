//! The person's own page of signing in and security, walked through with an account that has a password.

mod support;

use ows_shell::testing::tour;
use ows_ui::{Language, Route};
use support::Walk;

fn security((look, language): (&str, Language)) {
    let entries = vec![ows_admin::security()];
    let Some(mut tour) = tour("own-security", look, language, (1360., 860.), entries) else {
        return;
    };
    let route = Route::parse("#/security", "").expect("an address");
    tour.update(|window, cx| ows_ui::open(route, window, cx));
    tour.wait("password");
    tour.later("page");
    tour.step("password", "confirm", "password");
    tour.click("cancel");
    if tour.sees("no-password") {
        tour.step("no-password", "confirm", "no-password");
        tour.click("cancel");
    }
    tour.scroll("password", 600.);
    tour.later("rest");
    tour.click("passkey");
    let opened = tour.opened();
    assert!(
        opened.iter().any(|address| address.contains("#/security")),
        "{opened:?}"
    );
}
walks!(own, security);
