//! One record of the audit: who did it, through what, and what it was about.

use crate::common::*;
use ows_api::admin::audit_list::{Audit, Operation};

/// Who did it: a person, the workspace, or a program, for whom and through which.
pub fn actor(record: &Audit, cx: &App) -> SharedString {
    let name = record.actor.name.clone().unwrap_or_default();
    if record.actor.kind.as_deref() == Some("system") {
        return cx.text("admin.audit.system");
    }
    let app = record
        .delegation
        .as_ref()
        .and_then(|delegation| delegation.name.clone());
    match app {
        Some(app) => cx.text_with(
            "admin.audit.byApp",
            &[("person", name.into()), ("app", app.into())],
        ),
        None => name.into(),
    }
}
/// Whether a person did it or a program for them. A record from before this was written down shows it by its actor.
pub fn acted_by(record: &Audit) -> &'static str {
    let operation = record.operation.as_ref();
    let said = record.acted_by.as_deref();
    let said = said.or(operation.and_then(|operation| operation.acted_by.as_deref()));
    let kind = record.actor.kind.as_deref();
    if said == Some("agent")
        || record.delegation.is_some()
        || matches!(kind, Some("agent" | "service"))
    {
        "agent"
    } else if kind == Some("system") {
        "system"
    } else {
        "person"
    }
}
pub fn acted_text(record: &Audit, cx: &App) -> SharedString {
    match acted_by(record) {
        "system" => cx.text("admin.audit.system"),
        "person" => cx.text("admin.audit.badge.person"),
        _ => {
            let kind = record.agent_kind.as_deref();
            let kind = kind.and_then(|kind| {
                cx.language()
                    .text_if(&format!("admin.audit.agentKind.{kind}"))
            });
            kind.unwrap_or_else(|| cx.text("admin.audit.badge.agent"))
        }
    }
}
pub fn outcome(record: &Audit, cx: &App) -> AnyElement {
    let tone = match record.outcome.as_str() {
        "done" => Tone::Good,
        "forbidden" | "internal" => Tone::Bad,
        _ => Tone::Look,
    };
    chip_in(
        cx.text(&format!("admin.outcome.{}", record.outcome)),
        tone,
        cx,
    )
}
pub fn channel(record: &Audit, cx: &App) -> SharedString {
    cx.text(&format!("admin.channel.{}", record.channel))
}

/// What it was about, in one line: the thing itself, or the words its kind of event has.
pub fn about(record: &Audit) -> String {
    let Some(operation) = &record.operation else {
        return String::new();
    };
    let short = summary(operation);
    if !short.is_empty() {
        return short;
    }
    let resource = operation.resource.as_ref();
    resource
        .map(|resource| resource.id.clone())
        .unwrap_or_default()
}
fn joined(parts: impl IntoIterator<Item = Option<String>>) -> String {
    let parts = parts.into_iter().flatten().filter(|part| !part.is_empty());
    parts.collect::<Vec<_>>().join(" \u{b7} ")
}
fn summary(operation: &Operation) -> String {
    let list = |list: &Option<Vec<String>>| list.as_ref().map(|list| list.join(", "));
    if let Some(mail) = &operation.mail {
        let (sender, state) = (mail.sender.clone(), mail.delivery_status.clone());
        return joined([sender, state, mail.message_id.clone()]);
    }
    if let Some(change) = &operation.group_change {
        let group = change.group_name.clone().or(change.group_id.clone());
        return joined([change.action.clone(), group, change.role.clone()]);
    }
    if let Some(search) = &operation.search {
        let count = search.result_count.map(|count| count.to_string());
        return joined([list(&search.scope), count, search.query_preview.clone()]);
    }
    if let Some(change) = &operation.profile_change {
        let target = change
            .target_user_id
            .clone()
            .or(change.department_id.clone());
        return joined([change.change_kind.clone(), target, change.source.clone()]);
    }
    if let Some(rule) = &operation.rule_execution {
        return joined([
            rule.engine.clone(),
            rule.rule_id.clone(),
            rule.action.clone(),
            rule.outcome.clone(),
        ]);
    }
    if let Some(takeout) = &operation.takeout {
        return joined([
            takeout.scope.clone(),
            takeout.stage.clone(),
            list(&takeout.apps),
        ]);
    }
    String::new()
}

/// Everything a record says, for the pane beside the list.
pub fn details(record: &Audit, cx: &App) -> Vec<(SharedString, SharedString)> {
    let mut rows: Vec<(SharedString, SharedString)> = vec![];
    let mut say = |label: &str, value: Option<String>| {
        if let Some(value) = value.filter(|value| !value.is_empty()) {
            rows.push((cx.text(label), value.into()));
        }
    };
    say("admin.audit.when", Some(when(Some(record.at), cx).into()));
    say("admin.audit.who", Some(actor(record, cx).into()));
    say("admin.audit.actedBy", Some(acted_text(record, cx).into()));
    let whom = record.on_behalf_of_user_id.as_ref();
    let whom = whom.map(|id| Known::person(id, cx).to_string());
    say("admin.audit.detail.onBehalfOf", whom);
    say(
        "admin.audit.detail.externalService",
        record.external_service.clone(),
    );
    say("admin.audit.through", Some(channel(record, cx).into()));
    let outcome = cx.text(&format!("admin.outcome.{}", record.outcome));
    say("admin.audit.outcome", Some(outcome.into()));
    if let Some(delegation) = &record.delegation {
        let app = joined([delegation.name.clone(), delegation.client.clone()]);
        say("admin.audit.app", Some(app));
        say("admin.audit.grant", delegation.grant.clone());
    }
    let operation = record.operation.clone().unwrap_or_default();
    if let Some(resource) = &operation.resource {
        let resource = joined([Some(resource.r#type.clone()), Some(resource.id.clone())]);
        say("admin.audit.about", Some(resource));
    }
    let list = |list: Option<Vec<String>>| list.map(|list| list.join(", "));
    if let Some(mail) = operation.mail {
        say("admin.audit.mail.sender", mail.sender);
        say("admin.audit.mail.recipient", list(mail.recipients));
        say("admin.audit.mail.messageId", mail.message_id);
        let state = mail.delivery_status;
        let state = state.map(|state| {
            cx.text(&format!("admin.audit.deliveryStatus.{state}"))
                .to_string()
        });
        say("admin.audit.mail.deliveryStatus", state);
    }
    let change_kind = |kind: Option<String>| {
        kind.map(|kind| {
            cx.text(&format!("admin.audit.changeKind.{kind}"))
                .to_string()
        })
    };
    if let Some(change) = operation.group_change {
        let kind = joined([change_kind(change.action), change.role]);
        say("admin.audit.changeKind", Some(kind));
        let member = change
            .member_id
            .map(|id| Known::person(&id, cx).to_string());
        say("admin.audit.detail.member", member);
    }
    if let Some(search) = operation.search {
        say("admin.audit.searchScope", list(search.scope));
        let count = search.result_count.map(|count| count.to_string());
        say("admin.audit.detail.resultCount", count);
        say("admin.audit.detail.queryPreview", search.query_preview);
    }
    if let Some(change) = operation.profile_change {
        let kind = joined([change_kind(change.change_kind), change.source]);
        say("admin.audit.changeKind", Some(kind));
        say("admin.audit.detail.fields", list(change.fields));
    }
    if let Some(rule) = operation.rule_execution {
        say(
            "admin.audit.ruleId",
            Some(joined([rule.rule_name, rule.rule_id])),
        );
        let done = joined([rule.trigger, rule.action, rule.outcome]);
        say("admin.audit.detail.ruleAction", Some(done));
    }
    if let Some(takeout) = operation.takeout {
        say(
            "admin.audit.takeoutStage",
            Some(joined([takeout.stage, takeout.scope])),
        );
        say("admin.audit.detail.apps", list(takeout.apps));
    }
    say("admin.audit.task", record.task.clone());
    say("admin.audit.operation", record.operation_id.clone());
    say("admin.audit.requestId", Some(record.request_id.clone()));
    say("admin.audit.correlationId", record.correlation_id.clone());
    rows
}
