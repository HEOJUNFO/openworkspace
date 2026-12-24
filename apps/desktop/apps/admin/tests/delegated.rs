//! Admin as someone sees it who was given one department to look after, and nothing else:
//! with the cookie of that person in `OWS_TOUR_COOKIE`.

mod support;

use ows_ui::Language;
use support::{Walk, console};

fn part((look, language): (&str, Language)) {
    let Some(mut tour) = console("delegated", look, language) else {
        return;
    };
    tour.later("home");
    // What was not given is not there either for someone who knows its address.
    for page in ["models.ai", "identity.sso", "console.brand"] {
        tour.go(&format!("/p/{page}"), "lost");
        tour.go("", "title");
    }
    tour.go("/p/console.brand", "lost");
    tour.shot("not-given");
    tour.go("/p/organization.users", "search");
    tour.later("people");
    tour.go("/p/organization.units", "search-console");
    tour.later("units");
    tour.go("/p/console.roles", "search-console");
    tour.later("roles");
}
walks!(department, part);
