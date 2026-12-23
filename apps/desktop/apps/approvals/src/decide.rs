//! Deciding what waits in the hub. Each kind of line is decided by the module it comes from, and names the step or the
//! version that was read, so that a decision never lands on something newer.

use crate::model::HubItem;
use gpui::{AnyElement, App, AppContext, Context, Entity, Window, div, prelude::*, px};
use gpui_component::input::{Input, InputState};
use ows_api::{Capability, Value, approvals::RequestDecide};
use ows_client::CallError;
use ows_ui::{
    Calls, Named, Paints, Words,
    parts::{Ask, column, field, quiet, row, symbol},
};
use serde_json::json;

/// What decides a line: a capability and what it is given.
pub fn decision(item: &HubItem, approve: bool, note: &str) -> (&'static str, Value) {
    let decided = if approve { "approved" } else { "declined" };
    let (id, mut input, word) = match item.kind.as_str() {
        "template" => (
            RequestDecide::ID,
            json!({ "id": item.id, "decision": decided, "stepId": item.actionable_step_id }),
            "comment",
        ),
        "file" => (
            "drive.approval.decide",
            json!({ "id": item.subject_ref_id, "decision": decided, "stepId": item.actionable_step_id,
                "expectedVersion": item.file_version_number }),
            "comment",
        ),
        "flow" => (
            "automation.decision.answer",
            json!({ "id": item.subject_ref_id, "approved": approve }),
            "note",
        ),
        _ => (
            "workspace.request.decide",
            json!({ "id": item.ap3_request_id.as_ref().unwrap_or(&item.subject_ref_id),
                "decision": if approve { "approve" } else { "decline" } }),
            "reason",
        ),
    };
    if !note.is_empty() {
        input[word] = note.into();
    }
    if let Some(input) = input.as_object_mut() {
        input.retain(|_, value| !value.is_null());
    }
    (id, input)
}

/// Whether a refusal says that the request is not what was read: someone decided first, or it moved on.
pub fn moved_on(error: &CallError) -> bool {
    matches!(error, CallError::Refused(refused) if matches!(refused.code.as_str(), "conflict" | "forbidden"))
}

/// Whether it can be decided together with others: what it asks for is written on its line, and its step is known.
pub fn joins(item: &HubItem) -> bool {
    let known =
        item.kind == "template" || (item.kind == "file" && item.file_version_number.is_some());
    item.can_decide && item.actionable_step_id.is_some() && known
}

/// Asks before a decision, with a note for whoever asked. `then` hears the note. The buttons that act wait for a click.
pub fn ask<V: 'static>(
    approve: bool,
    title: &str,
    who: &str,
    window: &mut Window,
    cx: &mut Context<V>,
    then: impl Fn(&mut V, String, &mut Window, &mut Context<V>) + 'static,
) {
    ask_with(approve, title, who, String::new(), window, cx, then);
}

/// The same, with words the note begins with.
pub fn ask_with<V: 'static>(
    approve: bool,
    title: &str,
    who: &str,
    begun: String,
    window: &mut Window,
    cx: &mut Context<V>,
    then: impl Fn(&mut V, String, &mut Window, &mut Context<V>) + 'static,
) {
    let (question, action, lead) = if approve {
        (
            "approvals.decision.approveTitle",
            "approvals.decision.confirmApprove",
            "approvals.decision.hears",
        )
    } else {
        (
            "approvals.decision.declineTitle",
            "approvals.decision.confirmDecline",
            "approvals.decision.final",
        )
    };
    let hint = cx.text("approvals.detail.decisionCommentPlaceholder");
    let note = cx.new(|cx| {
        InputState::new(window, cx)
            .placeholder(hint)
            .default_value(begun)
    });
    let lead = cx.text_with(lead, &[("name", who.into())]);
    let (shown, title, view) = (note.clone(), title.to_owned(), cx.entity());
    let mut ask = Ask::new(cx.text(question), cx.text(action)).careful();
    ask.danger = !approve;
    ask.open(
        move |_, cx| draw_question(&title, &lead, &shown, cx),
        move |window, cx| {
            let note = note.read(cx).value().trim().to_owned();
            view.update(cx, |view, cx| then(view, note, window, cx));
            true
        },
        window,
        cx,
    );
}

fn draw_question(title: &str, lead: &str, note: &Entity<InputState>, cx: &App) -> AnyElement {
    column()
        .gap(px(14.))
        .child(
            row()
                .gap(px(8.))
                .p(px(10.))
                .rounded(px(8.))
                .bg(cx.paint().surface_container)
                .child(symbol("approval").size(px(18.)))
                .child(div().min_w_0().child(title.to_owned())),
        )
        .child(quiet(lead.to_owned(), cx))
        .child(field(
            cx.text("approvals.detail.decisionComment"),
            div()
                .relative()
                .child(Input::new(note))
                .named("decision-note"),
            cx,
        ))
        .into_any_element()
}

/// Decides one line, and tells how it went.
pub fn send<V: 'static>(
    item: &HubItem,
    approve: bool,
    note: &str,
    window: &Window,
    cx: &mut Context<V>,
    then: impl FnOnce(&mut V, Result<(), CallError>, &mut Window, &mut Context<V>) + 'static,
) {
    let (id, input) = decision(item, approve, note);
    cx.work_in(
        window,
        move |api| api.call_value(id, &input).map(|_| ()),
        then,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_kind_is_decided_where_it_comes_from() {
        let item = |kind: &str| HubItem {
            id: "hub".into(),
            kind: kind.into(),
            subject_ref_id: "subject".into(),
            actionable_step_id: Some("step".into()),
            can_decide: true,
            ..Default::default()
        };
        let (id, input) = decision(&item("template"), true, "");
        assert_eq!(id, RequestDecide::ID);
        assert_eq!(
            input,
            json!({ "id": "hub", "decision": "approved", "stepId": "step" })
        );
        let (id, input) = decision(&item("flow"), false, "Not now");
        assert_eq!(id, "automation.decision.answer");
        assert_eq!(
            input,
            json!({ "id": "subject", "approved": false, "note": "Not now" })
        );
        let (id, input) = decision(&item("access"), false, "");
        assert_eq!(id, "workspace.request.decide");
        assert_eq!(input, json!({ "id": "subject", "decision": "decline" }));
        assert!(joins(&item("template")));
        assert!(
            !joins(&item("file")),
            "a file without its version is read first"
        );
        assert!(!joins(&item("flow")));
    }
}
