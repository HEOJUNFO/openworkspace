//! A flow as the workspace has it. Its definition is kept as it was written: a field this client does not know, from a
//! program or a newer page, goes back with the rest.

use gpui::{Context, Subscription, Window};
use ows_api::{
    Capability,
    automation::{self, flow_get::Flow as View},
};
use ows_ui::{CallError, Calls, News, Route, Workspace, open};
use serde_json::{Value, json};
use std::{marker::PhantomData, ops::Deref};

/// A capability with its plain values, for those that carry definitions.
pub struct Plain<C>(PhantomData<C>);
impl<C: Capability> Capability for Plain<C> {
    const ID: &'static str = C::ID;
    type Input = Value;
    type Output = Value;
}

#[derive(Clone, Debug)]
pub struct Flow {
    view: View,
    pub definition: Value,
}
impl Deref for Flow {
    type Target = View;
    fn deref(&self) -> &View {
        &self.view
    }
}
impl Flow {
    pub fn read(mut answer: Value) -> Option<Self> {
        let definition = answer.as_object_mut()?.shift_remove("definition")?;
        let view = serde_json::from_value(answer).ok()?;
        Some(Self { view, definition })
    }
    pub fn list(answer: Value) -> Vec<Self> {
        let Value::Array(flows) = answer else {
            return vec![];
        };
        flows.into_iter().filter_map(Self::read).collect()
    }
    pub fn set_name(&mut self, name: String) {
        self.view.name = name;
    }
    /// The draft now uses the newer version of what stands at `pointer`.
    pub fn upgraded(&mut self, pointer: &str) {
        if let Some(newer) = &mut self.view.node_upgrades {
            newer.retain(|one| !pointer.starts_with(&format!("{}/", one.pointer)));
        }
    }
    /// Whether the person may start it by hand.
    pub fn by_hand(&self) -> bool {
        self.definition.get("schedule").is_none()
            && !crate::model::schedule::is_webhook(&self.definition)
    }
    pub fn state(&self) -> &'static str {
        match (self.enabled, self.active_revision) {
            (true, _) => "on",
            (false, None) => "draft",
            _ => "off",
        }
    }
    pub fn state_words(&self) -> &'static str {
        match self.state() {
            "on" => "flows.editor.on",
            "off" => "flows.editor.off",
            _ => "flows.versions.draft",
        }
    }
    /// Whether it asks for its person: paused, failing, or failed when it last ran.
    pub fn needs_attention(&self) -> bool {
        self.paused.is_some()
            || self.failing.is_some()
            || self
                .last_run
                .as_ref()
                .is_some_and(|run| run.state == "failed")
    }
    /// Whether it runs as the organization's own account once someone reviewed it, which an administrator does.
    pub fn is_reviewed(&self) -> bool {
        self.service.is_some() || needs_review(&self.definition)
    }
}

pub fn needs_review(definition: &Value) -> bool {
    use crate::model::tree;
    definition.pointer("/document/metadata/meetingReportDelivery") == Some(&Value::Bool(true))
        || tree::walk(&tree::read(definition))
            .iter()
            .any(|node| node.capability() == Some("automation.announcement.review"))
}

/// A flow from nothing: a person runs it, and it has no steps yet.
pub fn empty(title: &str) -> Value {
    json!({
        "document": { "dsl": "1.0.0", "namespace": "default", "name": "flow", "version": "1.0.0", "title": title },
        "do": [],
    })
}

/// Whether a run has ended.
pub fn ended(state: &str) -> bool {
    matches!(state, "done" | "failed" | "cancelled" | "suppressed")
}

/// Reads again when a flow is made, saved, renamed or thrown away, whoever does it. A flow is a file, so it is Drive
/// that tells. `only` is the one flow that is shown.
pub fn follow<V: 'static>(
    only: Option<String>,
    again: impl Fn(&mut V, &mut Context<V>) + 'static,
    cx: &mut Context<V>,
) -> Subscription {
    let hub = Workspace::hub(cx);
    cx.subscribe(&hub, move |this, _, news, cx| {
        let News::Event(event) = news else {
            return;
        };
        let file = event.kind.strip_prefix("files.file.");
        let concerns = file.is_some_and(|what| match &only {
            Some(id) => event.subject.as_ref() == Some(id),
            None => what == "deleted" || event.data["kind"] == "flow",
        });
        if concerns {
            again(this, cx);
        }
    })
}

/// Saves a new flow, which is off, and opens it.
pub fn create<V: 'static>(
    definition: &Value,
    name: &str,
    window: &mut Window,
    cx: &mut Context<V>,
    failed: impl FnOnce(&mut V, CallError, &mut Window, &mut Context<V>) + 'static,
) {
    let input = json!({ "definition": definition, "name": name });
    cx.call_in::<Plain<automation::FlowCreate>>(window, input, |this, answer, window, cx| {
        match answer {
            Ok(flow) => {
                let id = flow["id"].as_str().unwrap_or_default();
                open(Route::of(["flows", "f", id]), window, cx);
            }
            Err(error) => failed(this, error, window, cx),
        }
    });
}
