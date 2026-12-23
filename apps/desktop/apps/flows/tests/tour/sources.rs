//! Steps that reach outside: a source the person adds while they build the step, and whether a service is still theirs
//! to use.

use crate::{Server, begin, choose, confirm, fill, go, needs, own_name, saved};
use ows_ui::Language;
use serde_json::json;
use std::time::Duration;

fn sources(look: &str, language: Language) {
    let Some(service) = needs("flows-sources", look, "OWS_TOUR_DATA") else {
        return;
    };
    let Some(mut tour) = begin("flows-sources", look, language) else {
        return;
    };
    let server = Server::new();
    let name = own_name("source");
    let steps = json!([
        { "read": { "call": "automation.datanode.read:1@default", "with": {} } },
        { "query": { "call": "automation.datasync.adhoc:1@default", "with": {} } },
    ]);
    let id = server.flow(&name, json!({}), steps);
    go(&mut tour, ["flows", "f", &id]);
    tour.wait("step read");
    tour.click("step read");
    tour.wait("add-source");
    tour.shot("none");
    tour.click("add-source");
    fill(&mut tour, "data-name", &name);
    fill(&mut tour, "data-address", &service);
    tour.shot("asks");
    confirm(&mut tour);
    // The step uses what was added, and can try it.
    tour.wait("try-connection");
    fill(&mut tour, "/do/0/read/with/http/path", "/payments");
    saved(&mut tour);
    tour.click("try-connection");
    tour.wait("reached");
    tour.shot("used");
    let known = server.call(
        "automation.dataconnection.list",
        json!({ "layer": "personal" }),
    );
    let known = known["connections"].as_array().into_iter().flatten();
    let added = known.into_iter().find(|one| one["name"] == name.as_str());
    let added = added.expect("the source is kept")["id"].clone();
    let with = &server.definition(&name).2["do"][0]["read"]["with"];
    assert_eq!(with["connectionId"], added);
    assert_eq!(
        with["http"],
        json!({ "method": "GET", "path": "/payments" })
    );
    // A query needs a database: a service is not among the kinds to choose from.
    tour.click("step query");
    tour.wait("add-source");
    tour.click("add-source");
    tour.wait("data-kind");
    tour.pass(Duration::from_millis(400));
    tour.click("data-kind");
    let service = language.text("flows.datasync.kind.http");
    assert!(!tour.sees(&format!("choose {service}")));
    tour.shot("databases");
    tour.keys("escape");
    tour.keys("escape");
    tour.wait_gone("data-kind");
    tour.click("step query");
    tour.click("remove-step");
    tour.wait_gone("step query");
    saved(&mut tour);
    let run = server.run(&id);
    let ended = server.ended(&run);
    assert_eq!(ended["state"], "done", "{ended}");
    go(&mut tour, ["flows", "r", &run]);
    tour.wait("state done");
    tour.click("step read");
    tour.shot("rows");
    server.remove(&id);
    server.call("automation.dataconnection.delete", json!({ "id": added }));
}

fn access(look: &str, language: Language) {
    let Some(service) = needs("flows-access", look, "OWS_TOUR_DATA") else {
        return;
    };
    let Some(mut tour) = begin("flows-access", look, language) else {
        return;
    };
    let server = Server::new();
    let name = own_name("access");
    let connection = server.call(
        "automation.admin.connection.create",
        json!({
            "name": name, "description": "Places and reads orders", "address": service, "proof": { "kind": "signed" },
            "operations": [{ "name": "orders.list", "method": "GET", "path": "/orders", "description": "Lists the orders" }],
            "users": { "everyone": true }, "data": { "kinds": ["input", "event", "document"] },
            "approval": { "firstUse": false },
        }),
    );
    let steps =
        json!([{ "order": { "call": "automation.connection.call:1@default", "with": {} } }]);
    let id = server.flow(&name, json!({}), steps);
    go(&mut tour, ["flows", "f", &id]);
    tour.wait("step order");
    tour.click("step order");
    choose(&mut tour, "/do/0/order/with/connection", &name);
    choose(
        &mut tour,
        "/do/0/order/with/operation",
        "orders.list: Lists the orders",
    );
    saved(&mut tour);
    tour.click("try-connection");
    tour.wait("reached");
    tour.shot("checked");
    let with = &server.definition(&name).2["do"][0]["order"]["with"];
    assert_eq!(
        *with,
        json!({ "connection": connection["id"], "operation": "orders.list" })
    );
    // An administrator takes the service away, and the same question is answered otherwise.
    let gone = json!({ "id": connection["id"] });
    server.call("automation.admin.connection.remove", gone);
    tour.click("try-connection");
    tour.wait("not-reached");
    tour.shot("refused");
    server.remove(&id);
}

walks!(sources, access);
