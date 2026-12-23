//! The panels of the many kinds of steps, one after the other.

use crate::{Server, begin, go, own_name};
use ows_ui::Language;
use serde_json::{Value, json};
use std::time::Duration;

/// A step of each kind whose panel is drawn in a way of its own, and some of the usual ones.
fn steps() -> Value {
    json!([
        { "sendMessage": { "call": "chat.flowmessage.send:1@default", "with": { "recipients": [], "text": "Hello, the numbers are in." } } },
        { "sendMail": { "call": "mail.message.send:1@default", "with": { "to": ["grace@example.com"], "subject": "The numbers", "text": "Dear Grace,\n\nplease look." } } },
        { "addEvent": { "call": "calendar.event.create:1@default", "with": { "title": "Review" } } },
        { "writeRows": { "call": "office.sheet.write:1@default", "with": { "id": "", "cell": "A1", "rows": [["Name", "Sum"], ["Ada", 12]] } } },
        { "askApproval": { "call": "automation.decision.ask:1@default", "with": { "message": "May this go out?" } } },
        { "askModel": { "call": "automation.ai.ask:1@default", "with": { "prompt": "What is this about?" } } },
        { "extract": { "call": "automation.ai.extract:1@default", "with": { "text": "Invoice 12 over 300 euros", "fields": { "sum": { "type": "number", "description": "What is to be paid" } } } } },
        { "classify": { "call": "automation.ai.classify:1@default", "with": { "text": "A complaint", "categories": ["complaint", "question"] } } },
        { "askAgent": { "call": "copilot.agent.step:1@default", "with": {} } },
        { "waitUntil": { "call": "automation.time.until:1@default", "with": {} } },
        { "read": { "call": "automation.datanode.read:1@default", "with": {} } },
        { "sync": { "call": "automation.datasync.sync:1@default", "with": {} } },
        { "appendRow": { "call": "office.range.append:1@default", "with": { "id": "" } } },
        { "callService": { "call": "automation.connection.call:1@default", "with": {} } },
        { "findRow": { "call": "automation.table.find:1@default", "with": { "file": "", "where": [{ "header": "Name", "operator": "equals", "value": "Ada" }] } } },
        { "pause": { "wait": { "hours": 2 } } },
    ])
}

fn panels(look: &str, language: Language) {
    let Some(mut tour) = begin("flows-steps", look, language) else {
        return;
    };
    let server = Server::new();
    let id = server.flow(&own_name("panels"), json!({}), steps());
    go(&mut tour, ["flows", "f", &id]);
    tour.wait("step starter");
    tour.wait("fit");
    for one in steps().as_array().into_iter().flatten() {
        let name = one.as_object().and_then(|one| one.keys().next()).cloned();
        let name = name.expect("a name");
        for _ in 0..20 {
            if tour.sees(&format!("step {name}")) {
                break;
            }
            tour.scroll("canvas", 160.);
        }
        tour.click(&format!("step {name}"));
        tour.pass(Duration::from_millis(900));
        tour.shot(&name);
    }
    server.remove(&id);
}

walks!(panels);
