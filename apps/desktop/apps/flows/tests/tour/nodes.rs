//! Data the organization publishes for flows, in versions: a step that reads it, the strip about a newer version, a
//! flow that stops because the columns are others now, and one that stopped because it kept failing.

use crate::{Server, begin, choose, fill, go, needs, own_name, saved};
use ows_ui::Language;
use serde_json::{Value, json};
use std::{path::PathBuf, time::Duration};

/// A published node over an empty database, whose query makes up its rows; the tour's own, and gone after it.
struct Published<'a> {
    server: &'a Server,
    id: Value,
    connection: Value,
    file: PathBuf,
}
impl<'a> Published<'a> {
    fn new(server: &'a Server, name: &str) -> Self {
        // The workspace runs on this computer and opens it by its place.
        let file = std::env::temp_dir().join(format!("{name}.db"));
        std::fs::write(&file, "").expect("a place for a database");
        let connection = server.call(
            "automation.dataconnection.admin.create",
            json!({ "layer": "organization", "name": name, "kind": "sqlite", "address": file, "config": { "sqlitePath": file } }),
        );
        let query = "SELECT item, amount, :who AS reader FROM \
             (SELECT 'Pens' AS item, 12 AS amount UNION ALL SELECT 'Paper', 30) WHERE amount > :least";
        let node = server.call(
            "automation.datanode.create",
            json!({
                "connectionId": connection["id"], "name": name, "description": "What was paid", "kind": "database_query",
                "spec": { "queryTemplate": query }, "callerBindings": { "who": "caller.email" },
                "parameterSchema": [{ "name": "least", "label": "More than", "type": "number", "required": true, "description": "Payments above this" }],
            }),
        );
        let me: Value = server.0.get("/workspace-api/session").expect("a session");
        let me = &me["principal"]["user"]["id"];
        server.call(
            "automation.datanode.grant.create",
            json!({ "nodeId": node["id"], "subjectKind": "user", "subjectId": me }),
        );
        Self {
            server,
            id: node["id"].clone(),
            connection: connection["id"].clone(),
            file,
        }
    }
    /// The next version names a column otherwise.
    fn renew(&self) {
        let query = "SELECT item, price, :who AS reader FROM \
             (SELECT 'Paper' AS item, 30 AS price) WHERE price > :least";
        let node = self.server.call(
            "automation.datanode.update",
            json!({ "id": self.id, "spec": { "queryTemplate": query } }),
        );
        assert_eq!(node["currentVersion"], 2);
    }
}
/// Also when the tour stops on its way: a node is offered to everyone who builds a flow.
impl Drop for Published<'_> {
    fn drop(&mut self) {
        let gone = [
            ("automation.datanode.delete", &self.id),
            ("automation.dataconnection.admin.delete", &self.connection),
        ]
        .map(|(call, id)| self.server.0.call_value(call, &json!({ "id": id })));
        let _ = std::fs::remove_file(&self.file);
        if !std::thread::panicking() {
            for answer in gone {
                answer.expect("what the tour published is taken away");
            }
        }
    }
}

fn published(look: &str, language: Language) {
    let Some(mut tour) = begin("flows-nodes", look, language) else {
        return;
    };
    let server = Server::new();
    let name = own_name("payments");
    let node = Published::new(&server, &name);
    let book = server.call(
        "office.document.create",
        json!({ "kind": "sheet", "name": name, "rows": [["Item", "Amount"]] }),
    );
    let sync = json!({ "nodeId": node.id, "nodeVersion": 1, "parameters": { "least": 20 }, "targetFileId": book["id"] });
    let steps = json!([
        { "read": { "call": "automation.datanode.read:1@default", "with": {} } },
        { "sync": { "call": "automation.datasync.sync:1@default", "with": sync } },
    ]);
    let id = server.flow(&name, json!({}), steps);
    go(&mut tour, ["flows", "connections", "nodes"]);
    tour.wait(&format!("resource {name}"));
    tour.shot("offered");
    go(&mut tour, ["flows", "f", &id]);
    tour.wait("step read");
    tour.click("step read");
    // It comes with an answer of its own, and moves what stands under it.
    tour.wait("add-source");
    choose(&mut tour, "/do/0/read/with/nodeId", &format!("{name} (v1)"));
    fill(&mut tour, "/do/0/read/with/parameters/least", "20");
    saved(&mut tour);
    tour.click("try-connection");
    tour.wait("reached");
    tour.shot("read");
    let with = |step: usize, key: &str| {
        let definition = server.definition(&name).2;
        let step = definition["do"][step].as_object().expect("a step");
        let step = step.values().next().expect("a task");
        step["with"][key].clone()
    };
    assert_eq!(with(0, "nodeVersion"), 1);
    assert_eq!(with(0, "parameters"), json!({ "least": 20 }));
    let run = server.run(&id);
    let ended = server.ended(&run);
    assert_eq!(ended["state"], "done", "{ended}");
    go(&mut tour, ["flows", "r", &run]);
    tour.wait("state done");
    tour.click("step sync");
    tour.shot("rows");

    // A flow stays with the version it was made with, until its person takes the newer one.
    node.renew();
    go(&mut tour, ["flows", "f", &id]);
    tour.wait("upgrade 1");
    tour.shot("newer");
    tour.click("upgrade 0");
    tour.wait_gone("upgrade 1");
    tour.click("upgrade 0");
    tour.wait_gone("upgrade 0");
    saved(&mut tour);
    tour.shot("upgraded");
    assert_eq!(
        (with(0, "nodeVersion"), with(1, "nodeVersion")),
        (json!(2), json!(2))
    );

    // The spreadsheet has the old columns, so the flow stops before it writes the new ones.
    let run = server.run(&id);
    assert_eq!(server.ended(&run)["state"], "failed");
    go(&mut tour, ["flows", "r", &run]);
    tour.wait("state failed");
    tour.shot("stopped");
    go(&mut tour, ["flows", "mine"]);
    fill(&mut tour, "search-flows", &name);
    tour.wait(&format!("flow {name}"));
    tour.shot("listed");
    go(&mut tour, ["flows", "f", &id]);
    let accept = "accept /do/1/sync";
    tour.wait(accept);
    tour.shot("other-columns");
    let flow = || server.call("automation.flow.get", json!({ "id": id }));
    assert_eq!(flow()["enabled"], false);
    tour.click(accept);
    tour.wait_gone(accept);
    tour.shot("accepted");
    let after = flow();
    assert_eq!(
        (&after["enabled"], &after["paused"]),
        (&json!(true), &Value::Null)
    );
    let run = server.run(&id);
    assert_eq!(server.ended(&run)["state"], "done");
    server.remove(&id);
    server.call("drive.file.trash", json!({ "id": book["id"] }));
}

const LIMIT: &str = "automation.pauseAfterFailedRuns";

/// After how many failed runs in a row the organization stops a flow. Nothing is what the product sets.
fn limit(server: &Server, runs: Option<u32>) {
    let settings = server.call("admin.setting.list", json!({ "scope": "organization" }));
    let mut settings = settings.as_array().into_iter().flatten();
    let own = settings
        .find(|setting| setting["key"] == LIMIT)
        .map(|setting| setting["own"].clone())
        .unwrap_or_default();
    let version = own["version"].as_i64().unwrap_or_default();
    let mut change = json!({ "key": LIMIT, "expectedVersion": version });
    if let Some(runs) = runs {
        change["value"] = runs.into();
    }
    // The same tour in the other look may have just changed it; it asks again.
    let _ = server.0.call_value("admin.setting.change", &change);
}

fn paused(look: &str, language: Language) {
    if needs("flows-paused", look, "OWS_TOUR_ALONE").is_none() {
        return;
    }
    let Some(mut tour) = begin("flows-paused", look, language) else {
        return;
    };
    let server = Server::new();
    let name = own_name("failing");
    let steps = json!([{ "change": { "call": "todos.item.complete:1@default", "with": { "item": "no-such-item" } } }]);
    let id = server.flow(&name, json!({}), steps);
    let flow = || server.call("automation.flow.get", json!({ "id": id }));
    // Three in a row, more than another tour of this workspace fails. Turning it on again would begin the count anew.
    let mut run = server.run(&id);
    for _ in 0..12 {
        assert_eq!(server.ended(&run)["state"], "failed");
        std::thread::sleep(Duration::from_millis(400));
        if flow()["paused"].is_object() {
            break;
        }
        limit(&server, Some(3));
        run = server.run_again(&id);
    }
    limit(&server, None);
    assert_eq!(flow()["enabled"], false);
    go(&mut tour, ["flows", "mine"]);
    fill(&mut tour, "search-flows", &name);
    tour.wait(&format!("flow {name}"));
    tour.shot("listed");
    go(&mut tour, ["flows", "f", &id]);
    tour.wait("paused");
    tour.shot("editor");
    // Turned on again it is no longer paused.
    tour.click("turn");
    tour.wait_gone("paused");
    tour.shot("on-again");
    let after = flow();
    assert_eq!(
        (&after["enabled"], &after["paused"]),
        (&json!(true), &Value::Null)
    );
    server.remove(&id);
}

walks!(published, paused);
