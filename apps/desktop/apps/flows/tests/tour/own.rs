//! The connections a person makes with their own accounts: a key, a server of theirs, and data they may read. The
//! services are the stand-ins named by `OWS_TOUR_SERVICE` and `OWS_TOUR_DATA`.

use crate::{begin, choose, fill, go, own_name};
use ows_ui::Language;
use std::{env, time::Duration};

fn accounts(look: &str, language: Language) {
    let Ok(service) = env::var("OWS_TOUR_SERVICE") else {
        return;
    };
    let Some(mut tour) = begin("flows-accounts", look, language) else {
        return;
    };
    go(&mut tour, ["flows", "connections", "catalog"]);
    tour.wait("connect Order book");
    tour.click("connect Order book");
    tour.wait("key");
    tour.shot("key");
    fill(&mut tour, "key", "a key of the tour");
    tour.click("confirm");
    tour.wait_gone("key");
    go(&mut tour, ["flows", "connections", "mine"]);
    tour.wait("disconnect Order book");
    tour.shot("with-a-key");
    tour.click("disconnect Order book");
    tour.wait("confirm");
    tour.click("confirm");
    tour.wait_gone("disconnect Order book");
    // A server the person adds, with a key of theirs.
    let name = own_name("server");
    tour.scroll("provider asana", 300.);
    tour.wait("add-server");
    tour.click("add-server");
    fill(&mut tour, "server-name", &name);
    fill(&mut tour, "server-address", &format!("{service}/mcp"));
    tour.click("more-options");
    tour.pass(Duration::from_millis(300));
    tour.shot("server");
    if tour.sees("other-way") {
        tour.click("other-way");
    }
    fill(&mut tour, "key", "key-ada");
    tour.shot("server-key");
    tour.click("confirm");
    tour.wait(&format!("connector {name}"));
    tour.shot("server-added");
    tour.click(&format!("remove {name}"));
    tour.wait("confirm");
    tour.shot("server-remove");
    tour.click("confirm");
    tour.wait_gone(&format!("connector {name}"));
}

fn data(look: &str, language: Language) {
    let Ok(service) = env::var("OWS_TOUR_DATA") else {
        return;
    };
    let Some(mut tour) = begin("flows-data", look, language) else {
        return;
    };
    let name = own_name("data");
    go(&mut tour, ["flows", "connections", "mine"]);
    tour.wait("add-server");
    tour.scroll("add-server", 2000.);
    tour.wait("add-data");
    tour.click("add-data");
    fill(&mut tour, "data-name", &name);
    choose(
        &mut tour,
        "data-kind",
        &language.text("flows.datasync.kind.postgres"),
    );
    tour.pass(Duration::from_millis(300));
    tour.shot("database");
    choose(
        &mut tour,
        "data-kind",
        &language.text("flows.datasync.kind.http"),
    );
    fill(&mut tour, "data-address", &service);
    choose(
        &mut tour,
        "data-auth",
        &language.text("flows.hub.auth.bearer"),
    );
    fill(&mut tour, "data-secret", "a token of the tour");
    tour.shot("service");
    tour.click("confirm");
    let test = format!("test {name}");
    tour.wait(&test);
    tour.click(&test);
    tour.wait("tested");
    tour.shot("tested");
    tour.click(&format!("edit {name}"));
    tour.wait("data-name");
    tour.shot("edit");
    tour.keys("escape");
    tour.wait_gone("data-secret");
    tour.click(&format!("delete {name}"));
    tour.wait("confirm");
    tour.click("confirm");
    tour.wait_gone(&test);
}

walks!(accounts, data);
