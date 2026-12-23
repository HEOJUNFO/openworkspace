//! What a person can link of each kind, found by its words.

use super::{
    Item, Kind, PROJECT, Who, calendars, conversation, each, events, flow, maybe, meeting, project,
    task, text,
};
use jiff::tz::TimeZone;
use ows_api::{Value, projects::project_get::Project};
use ows_client::{Api, CallError, api::Answer};
use serde_json::json;

/// What may be linked that is of a kind and not linked yet.
pub fn offered(
    api: &Api,
    kind: Kind,
    goal: &Project,
    zone: &TimeZone,
    during: (i64, i64),
) -> Answer<Vec<Item>> {
    let mut found = match kind {
        Kind::Meeting => {
            let answer = api.call_value("meet.meeting.list", &json!({ "limit": 100 }))?;
            each(&answer, "/meetings").map(meeting).collect()
        }
        Kind::Conversation => {
            let answer = api.call_value("chat.conversation.list", &json!({}))?;
            each(&answer, "").map(conversation).collect()
        }
        Kind::Task => {
            let answer = api.call_value("todos.item.list", &json!({ "view": "all" }))?;
            each(&answer, "/items")
                .map(|one| task(&text(one, "/id"), &text(one, "/title"), one, zone))
                .collect()
        }
        Kind::Flow => {
            let answer =
                api.call_value("automation.flow.list", &json!({ "format": "document" }))?;
            each(&answer, "").map(flow).collect()
        }
        Kind::Calendar => calendars(api)?,
        Kind::Event => {
            // A link holds all of an event that repeats, so it is offered once.
            let mut once: Vec<Item> = vec![];
            for one in events(api, during, zone, None)? {
                if !once.iter().any(|known| known.id == one.id) {
                    once.push(one);
                }
            }
            once
        }
        Kind::Dependency | Kind::Reference => projects(api, kind, goal)?,
        Kind::Request => {
            let input = json!({ "view": "all", "kind": "template", "limit": 200 });
            let answer = api.call_value("approvals.hub.list", &input)?;
            each(&answer, "/items")
                .filter(|one| text(one, "/kind") == "template")
                .map(request)
                .collect()
        }
    };
    let there = |item: &Item| {
        goal.bindings
            .iter()
            .any(|one| one.resource.r#type == kind.resource().0 && one.resource.id == item.id)
    };
    found.retain(|item| !item.id.is_empty() && !there(item));
    Ok(found)
}
pub(super) fn request(one: &Value) -> Item {
    Item {
        kind: Kind::Request,
        id: text(one, "/id"),
        title: text(one, "/title"),
        status: text(one, "/status"),
        start: one.pointer("/updatedAt").and_then(Value::as_i64),
        owner: maybe(one, "/requester/id").map(|id| Who {
            id,
            name: text(one, "/requester/name"),
            picture: None,
        }),
        ..Item::default()
    }
}
pub(super) fn projects(api: &Api, kind: Kind, goal: &Project) -> Answer<Vec<Item>> {
    let mut input = json!({ "limit": 200 });
    if kind == Kind::Reference {
        input["state"] = "archived".into();
    }
    let mut answer = api.call_value(&format!("{PROJECT}.list"), &input)?;
    let all: Vec<Project> = serde_json::from_value(answer["goals"].take())
        .map_err(|error| CallError::Unreadable(error.to_string()))?;
    // Two projects cannot wait for each other.
    let waits = |other: &Project| {
        other
            .bindings
            .iter()
            .any(|one| Kind::of(one) == Some(Kind::Dependency) && one.resource.id == goal.id)
    };
    Ok(all
        .into_iter()
        .filter(|other| other.id != goal.id && (kind == Kind::Reference || !waits(other)))
        .map(|other| project(kind, other))
        .collect())
}
