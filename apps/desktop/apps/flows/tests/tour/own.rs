//! The connections a person makes with their own accounts: a key, a server of theirs, and data they may read. The
//! services are the stand-ins named by `OWS_TOUR_SERVICE` and `OWS_TOUR_DATA`.

use crate::{Server, begin, choose, confirm, fill, go, needs, own_name};
use ows_ui::Language;
use serde_json::json;
use std::time::Duration;

fn accounts(look: &str, language: Language) {
    let Some(service) = needs("flows-accounts", look, "OWS_TOUR_SERVICE") else {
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
    confirm(&mut tour);
    tour.wait_gone("key");
    go(&mut tour, ["flows", "connections", "mine"]);
    tour.wait("disconnect Order book");
    tour.shot("with-a-key");
    tour.click("disconnect Order book");
    confirm(&mut tour);
    tour.wait_gone("disconnect Order book");
    // A server the person adds, with a key of theirs.
    let name = own_name("server");
    tour.scroll("provider asana", 300.);
    tour.wait("add-server");
    tour.click("add-server");
    fill(&mut tour, "server-name", &name);
    fill(&mut tour, "server-address", &format!("{service}/mcp"));
    tour.shot("server");
    choose(
        &mut tour,
        "sign-in",
        &language.text("flows.connectors.signInKind.key"),
    );
    fill(&mut tour, "key", "key-ada");
    tour.shot("server-key");
    confirm(&mut tour);
    tour.wait(&format!("connector {name}"));
    tour.shot("server-added");
    tour.click(&format!("remove {name}"));
    tour.wait("confirm");
    tour.pass(Duration::from_millis(400));
    tour.shot("server-remove");
    confirm(&mut tour);
    tour.wait_gone(&format!("connector {name}"));
    // A service many people use is known already: what is left to give is a token.
    tour.wait("provider github");
    tour.click("provider github");
    tour.wait("key");
    tour.pass(Duration::from_millis(400));
    tour.shot("known-server");
    tour.keys("escape");
    tour.wait_gone("key");
}

fn data(look: &str, language: Language) {
    let Some(service) = needs("flows-data", look, "OWS_TOUR_DATA") else {
        return;
    };
    let Some(mut tour) = begin("flows-data", look, language) else {
        return;
    };
    let (server, name) = (Server::new(), own_name("data"));
    go(&mut tour, ["flows", "connections", "mine"]);
    tour.wait("add-server");
    // Other tours of this person connect accounts meanwhile, which moves what stands below them.
    for _ in 0..5 {
        if tour.sees("add-data") {
            break;
        }
        tour.scroll("provider stripe", 600.);
        tour.pass(Duration::from_millis(500));
    }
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
    confirm(&mut tour);
    let test = format!("test {name}");
    tour.wait(&test);
    tour.click(&test);
    tour.wait("tested");
    tour.shot("tested");
    // Another name and another token are saved; the token is never shown again.
    let connection = |name: &str| {
        let all = server.call(
            "automation.dataconnection.list",
            json!({ "layer": "personal" }),
        );
        let all = all["connections"].as_array().cloned().unwrap_or_default();
        all.into_iter().find(|one| one["name"] == name)
    };
    let before = connection(&name).expect("the connection is kept");
    let renamed = format!("{name} renamed");
    tour.click(&format!("edit {name}"));
    fill(&mut tour, "data-name", &renamed);
    fill(&mut tour, "data-secret", "another token");
    tour.shot("edit");
    confirm(&mut tour);
    tour.wait(&format!("data {renamed}"));
    tour.shot("edited");
    let after = connection(&renamed).expect("the new name is kept");
    assert!(connection(&name).is_none());
    assert_eq!(
        (&after["id"], &after["secretSet"]),
        (&before["id"], &json!(true))
    );
    assert!(
        after["version"].as_i64() > before["version"].as_i64(),
        "{after}"
    );
    tour.click(&format!("test {renamed}"));
    tour.wait("tested");
    tour.shot("tested-again");
    tour.click(&format!("delete {renamed}"));
    confirm(&mut tour);
    tour.wait_gone(&format!("test {renamed}"));
    assert!(connection(&renamed).is_none());
}

walks!(accounts, data);
