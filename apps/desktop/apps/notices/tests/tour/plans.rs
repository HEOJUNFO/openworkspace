//! What an agent plans to do as a whole, and what the organization's words mean: both wait for an administrator.

use super::*;

const SETTING: &str = "copilot.agentWakeMinutes";

/// The person's own agent asks for a set of acts of administration at once.
fn plan(how: How) {
    let Ok(model) = std::env::var("OWS_TOUR_MODEL") else {
        return;
    };
    let Some(mut tour) = open("notices-plan", how) else {
        return;
    };
    let tour = &mut tour;
    let (ada, mut made) = (api(tour), Made::default());
    let history = ask(&ada, "admin.setting.history", json!({ "key": SETTING }));
    let version = history[0]["version"].as_i64().unwrap_or(0);
    let change = json!({ "key": SETTING, "value": 120, "expectedVersion": version });
    let act = json!({
        "tool": "admin_setting_change", "input": change, "why": "The agents look for work less often.",
    });
    let calls = json!([{
        "name": "ask_for_plan",
        "arguments": { "title": "Slow the agents down", "runbook": "admin-agent-rules", "acts": [act] },
    }]);
    let responses = json!([{ "toolCalls": calls }, { "text": "Done." }]);
    let script = json!({ "model": "gpt-4.1", "responses": responses });
    post(&model, "/stub/script", None, &script);
    let started = json!({ "prompt": "Please slow the agents down." });
    let run = text(&ask(&ada, "copilot.run.start", started), "id");
    settle(tour, "a plan", || {
        let run = ask(&ada, "copilot.run.read", json!({ "id": run }));
        run["run"]["ask"]["id"].is_string()
    });
    let run = ask(&ada, "copilot.run.read", json!({ "id": run }));
    let id = text(&run["run"]["ask"], "id");
    forget(&ada, &mut made, &id);
    put_away(tour);
    go(tour, &format!("#/requests/{id}"));
    tour.wait("act admin.setting.change");
    tour.shot("asked");
    tour.click("approve");
    tour.wait("state approved");
    let last = || ask(&ada, "admin.setting.history", json!({ "key": SETTING }))[0].clone();
    settle(tour, "the setting changed", || last()["value"] == 120);
    tour.shot("approved");
    let now = last()["version"].clone();
    let before = history[0]["value"].clone();
    // Without a value it goes back to the default.
    let mut back = json!({ "key": SETTING, "expectedVersion": now });
    if !before.is_null() {
        back["value"] = before;
    }
    ask(&ada, "admin.setting.change", back);
}
#[test]
#[ignore = "needs a workspace that runs"]
fn plan_light_in_chinese() {
    plan(LIGHT);
}
#[test]
#[ignore = "needs a workspace that runs"]
fn plan_dark_in_english() {
    plan(DARK);
}

/// Whoever answers for a word changes what it means, and an administrator publishes it. The workspace keeps every
/// version of its words, so this walks through one that holds nothing else.
fn definition(how: How) {
    if std::env::var("OWS_TOUR_MODEL").is_err() {
        return;
    }
    let Some((grace, owner)) = other() else {
        return;
    };
    let Some(mut tour) = open("notices-definition", how) else {
        return;
    };
    let tour = &mut tour;
    let (ada, mut made) = (api(tour), Made::default());
    let settings = |ada: &Api| ask(ada, "knowledge.ontology.settings", json!({}));
    if settings(&ada)["published"] == 0 {
        let change = |mut input: Value| {
            input["expectedWorkspace"] = "default".into();
            input["expectedRevision"] = settings(&ada)["revision"].clone();
            ask(&ada, "knowledge.ontology.change", input);
        };
        change(json!({ "action": "draft", "mappings": [{
            "id": "org.Order", "kind": "type", "source": "Document", "ownerId": owner,
            "description": "Warehouse orders", "aliases": ["Order"], "states": ["Open", "Held"],
        }] }));
        change(json!({ "action": "publish" }));
    }
    let owned = ask(&grace, "knowledge.ontology.owned", json!({}));
    let word = &owned["types"][0];
    let description = own("orders of the warehouse and of the shops");
    let submit = json!({
        "expectedWorkspace": owned["workspace"], "version": owned["version"], "id": word["id"],
        "definition": {
            "description": description, "aliases": ["Order", "Purchase"], "states": word["states"],
            "watchStates": ["Held"],
        },
        "reason": "Holds need a second check.",
    });
    let id = text(&ask(&grace, "knowledge.ontology.submit", submit), "id");
    forget(&ada, &mut made, &id);
    put_away(tour);
    let before = settings(&ada)["published"].as_i64();
    go(tour, &format!("#/requests/{id}"));
    tour.wait("change description");
    tour.shot("asked");
    tour.click("approve");
    tour.wait("state approved");
    tour.shot("approved");
    let now = settings(&ada);
    assert!(now["published"].as_i64() > before);
    assert_eq!(now["mappings"][0]["description"], description);
}
#[test]
#[ignore = "needs a workspace that runs"]
fn definition_light_in_chinese() {
    definition(LIGHT);
}
#[test]
#[ignore = "needs a workspace that runs"]
fn definition_dark_in_english() {
    definition(DARK);
}
