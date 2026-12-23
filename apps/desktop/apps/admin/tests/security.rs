//! Security: who reaches what.

mod support;

use ows_ui::Language;
use support::{Walk, console};

fn access((look, language): (&str, Language)) {
    let Some(mut tour) = console("admin-access", look, language) else {
        return;
    };
    tour.go("/p/organization.accessReview", "choose");
    tour.shot("nothing");
    tour.step("choose", "confirm", "choose");
    tour.click("cancel");
    tour.go("/p/organization.accessReview/person/local-user", "save-csv");
    tour.shot("person");
    tour.click("policies");
    tour.wait("search");
    tour.later("policies");
    tour.click("tab subject");
    tour.wait("choose");
    tour.step("choose", "confirm", "choose-subject");
    tour.click("cancel");
    tour.go(
        "/p/organization.accessReview/administrators/owner",
        "choose",
    );
    tour.later("subject");
    tour.click("tab resource");
    tour.step("choose", "confirm", "choose-resource");
}
walks!(reviews, access);
