//! What the audit is searched by: the form of all its filters, and the address that carries them.

use crate::common::*;
use ows_api::admin::AuditListInput;

const FAMILIES: [&str; 6] = ["email", "groups", "search", "profile", "rules", "takeout"];
/// What a record is about, as the beginning of its action's name.
const KINDS: [(&str, &str, &str); 27] = [
    ("drive", "", "files"),
    ("drive", "file.download", "downloads"),
    ("drive", "access.", "sharing"),
    ("drive", "admin.", "administration"),
    ("office", "", "office"),
    ("media", "", "images"),
    ("chat", "", "chat"),
    ("chat", "agent.", "spaceAgents"),
    ("meet", "", "meet"),
    ("meet", "agent.", "meetingAgents"),
    ("calendar", "", "calendar"),
    ("contacts", "", "contacts"),
    ("mail", "", "mail"),
    ("knowledge", "", "search"),
    ("sites", "", "sites"),
    ("automation", "", "automation"),
    ("copilot", "", "copilot"),
    ("identity", "", "signIn"),
    ("identity", "saml.", "samlSignIn"),
    ("identity", "delegation.", "appointments"),
    ("identity", "activity.", "agentUndo"),
    ("organization", "", "organization"),
    ("organization", "group.", "groups"),
    ("admin", "", "adminConsole"),
    ("admin", "export.", "dataExport"),
    ("admin", "retention.", "retention"),
    ("admin", "alert.", "securityAlerts"),
];
const OUTCOMES: [&str; 7] = [
    "done",
    "forbidden",
    "invalid_input",
    "not_found",
    "conflict",
    "unavailable",
    "internal",
];
const DELIVERIES: [&str; 11] = [
    "queued",
    "sent",
    "delivered",
    "retrying",
    "bounced",
    "rejected",
    "quarantined",
    "spam",
    "blocked",
    "received",
    "imported",
];
const STAGES: [&str; 8] = [
    "requested",
    "started",
    "completed",
    "downloaded",
    "failed",
    "expired",
    "cancelled",
    "deleted",
];
const APPS: [&str; 11] = [
    "all", "drive", "mail", "chat", "calendar", "contacts", "todos", "sites", "meet", "notebook",
    "entity",
];
const GROUP_CHANGES: [&str; 13] = [
    "create",
    "update",
    "delete",
    "member_add",
    "member_remove",
    "role_change",
    "nesting_add",
    "nesting_remove",
    "join_request",
    "join_decision",
    "moderation",
    "settings_change",
    "department_sync",
];
const PROFILE_CHANGES: [&str; 9] = [
    "profile_fields",
    "departments",
    "manager",
    "directory_visibility",
    "scim_sync",
    "csv_import",
    "member_role",
    "department_structure",
    "directory_export",
];

pub fn families(cx: &App) -> Vec<(String, SharedString)> {
    let families = choices("admin.audit.family.", FAMILIES, cx);
    all_and("admin.audit.family.all", families, cx)
}
fn any<const N: usize>(all: &str, prefix: &str, values: [&str; N], cx: &App) -> Vec<Choice> {
    let mut any = vec![Choice::from(("", cx.text(all)))];
    any.extend(choices(prefix, values, cx));
    any
}
fn kinds(cx: &App) -> Vec<Choice> {
    let mut kinds = vec![Choice::from(("", cx.text("admin.audit.anyKind")))];
    kinds.extend(KINDS.map(|(module, rest, name)| {
        let name = cx.text(&format!("admin.audit.kind.{name}"));
        Choice::from((format!("{module}.{rest}"), name))
    }));
    kinds
}

/// All filters at once. `family` decides which of them there are, for each has its own.
pub fn form(now: &AuditListInput, family: &str, window: &mut Window, cx: &mut App) -> Entity<Form> {
    let day = |ms: Option<f64>, cx: &App| ms.map(|ms| cx.clock().at(ms as i64).date().to_string());
    let (from, to) = (day(now.from, cx), day(now.to, cx));
    let person = now.actor.clone().unwrap_or_default();
    let text = |value: &Option<String>| value.clone().unwrap_or_default();
    Form::new(window, cx, |form| {
        form.day("from", "admin.audit.from", from.as_deref()).day(
            "to",
            "admin.audit.to",
            to.as_deref(),
        );
        match family {
            "email" => {
                let states = any(
                    "admin.audit.anyStatus",
                    "admin.audit.deliveryStatus.",
                    DELIVERIES,
                    form.app(),
                );
                form.line("sender", "admin.audit.mail.sender", &text(&now.sender))
                    .line(
                        "recipient",
                        "admin.audit.mail.recipient",
                        &text(&now.recipient),
                    )
                    .line(
                        "message",
                        "admin.audit.mail.messageId",
                        &text(&now.message_id),
                    )
                    .one(
                        "delivery",
                        "admin.audit.mail.deliveryStatus",
                        &text(&now.delivery_status),
                        states,
                    );
            }
            "groups" | "profile" => {
                let (all, prefix) = ("admin.audit.anyChangeKind", "admin.audit.changeKind.");
                let changes = if family == "groups" {
                    any(all, prefix, GROUP_CHANGES, form.app())
                } else {
                    any(all, prefix, PROFILE_CHANGES, form.app())
                };
                form.one(
                    "change",
                    "admin.audit.changeKind",
                    &text(&now.change_kind),
                    changes,
                );
            }
            "search" => {
                let apps = any(
                    "admin.audit.anyScope",
                    "admin.audit.searchScope.",
                    APPS,
                    form.app(),
                );
                form.one(
                    "searched",
                    "admin.audit.searchScope",
                    &text(&now.search_scope),
                    apps,
                );
            }
            "rules" => {
                form.line("rule", "admin.audit.ruleId", &text(&now.rule_id))
                    .help("admin.audit.ruleIdHint");
            }
            "takeout" => {
                let stages = any(
                    "admin.audit.anyStage",
                    "admin.audit.takeoutStage.",
                    STAGES,
                    form.app(),
                );
                let scopes = any(
                    "admin.audit.anyScope",
                    "admin.audit.takeoutScope.",
                    ["organization", "personal"],
                    form.app(),
                );
                form.one(
                    "stage",
                    "admin.audit.takeoutStage",
                    &text(&now.export_stage),
                    stages,
                )
                .one(
                    "scope",
                    "admin.audit.takeoutScope",
                    &text(&now.export_scope),
                    scopes,
                );
            }
            _ => {
                let kinds = kinds(form.app());
                form.one("kind", "admin.audit.kind", &text(&now.kind), kinds);
            }
        }
        let who = any(
            "admin.audit.actedBy.all",
            "admin.audit.actedBy.",
            ["person", "agent"],
            form.app(),
        );
        let outcomes = any(
            "admin.audit.anyOutcome",
            "admin.outcome.",
            OUTCOMES,
            form.app(),
        );
        let people = Known::colleagues("", form.app());
        form.one(
            "outcome",
            "admin.audit.outcome",
            &text(&now.outcome),
            outcomes,
        )
        .open("by", "admin.audit.actedBy", &text(&now.acted_by), who)
        .pick("actor", "admin.audit.person", &person, people)
        .line(
            "capability",
            "admin.audit.capability",
            &text(&now.capability),
        )
        .help("admin.audit.capabilityHint")
        .line("resource", "admin.audit.file", &text(&now.resource))
        .help("admin.audit.fileHint")
        .line("task", "admin.audit.task", &text(&now.task))
        .line("operation", "admin.audit.operation", &text(&now.operation))
        .line("grant", "admin.audit.grant", &text(&now.grant));
    })
}
/// The filters a form holds. A day counts whole where the person is: up to the last millisecond before the next.
pub fn given(given: &Given, family: &str, zone: &jiff::tz::TimeZone) -> AuditListInput {
    let day = |name: &str, after: i64| {
        let date: jiff::civil::Date = given.some(name)?.parse().ok()?;
        let date = date.checked_add(jiff::Span::new().days(after)).ok()?;
        let begins = date
            .to_zoned_datetime(zone.clone())
            .ok()?
            .timestamp()
            .as_millisecond();
        Some((begins - after) as f64)
    };
    AuditListInput {
        family: Some(family.to_owned()).filter(|family| !family.is_empty()),
        from: day("from", 0),
        to: day("to", 1),
        sender: given.some("sender"),
        recipient: given.some("recipient"),
        message_id: given.some("message"),
        delivery_status: given.some("delivery"),
        change_kind: given.some("change"),
        search_scope: given.some("searched"),
        rule_id: given.some("rule"),
        export_stage: given.some("stage"),
        export_scope: given.some("scope"),
        kind: given.some("kind"),
        outcome: given.some("outcome"),
        acted_by: given.some("by"),
        actor: given.some("actor"),
        capability: given.some("capability"),
        resource: given.some("resource"),
        task: given.some("task"),
        operation: given.some("operation"),
        grant: given.some("grant"),
        ..Default::default()
    }
}

/// The filters a place names, as a link to the audit from another page does.
pub fn of(at: &Route) -> AuditListInput {
    let get = |name: &str| {
        at.get(name)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
    };
    let moment = |name: &str| get(name).and_then(|value| value.parse().ok());
    AuditListInput {
        family: get("family"),
        from: moment("from"),
        to: moment("to"),
        sender: get("sender"),
        recipient: get("recipient"),
        message_id: get("messageId"),
        delivery_status: get("deliveryStatus"),
        change_kind: get("changeKind"),
        search_scope: get("searchScope"),
        rule_id: get("ruleId"),
        export_stage: get("exportStage"),
        export_scope: get("exportScope"),
        kind: get("kind"),
        outcome: get("outcome"),
        acted_by: get("actedBy"),
        actor: get("actor"),
        capability: get("capability"),
        resource: get("resource"),
        task: get("task"),
        operation: get("operation"),
        grant: get("grant"),
        query: get("query"),
        ..Default::default()
    }
}

/// What takes a filter away.
type Off = fn(&mut AuditListInput);

/// Each filter that is on, in words, with what takes it away.
pub fn chips(now: &AuditListInput, cx: &App) -> Vec<(SharedString, Off)> {
    let mut chips: Vec<(SharedString, Off)> = vec![];
    let mut named = |label: &str, value: Option<SharedString>, off: Off| {
        if let Some(value) = value {
            chips.push((format!("{}: {value}", cx.text(label)).into(), off));
        }
    };
    let plain = |value: &Option<String>| value.clone().map(SharedString::from);
    let worded = |prefix: &str, value: &Option<String>| {
        value
            .as_ref()
            .map(|value| cx.text(&format!("{prefix}{value}")))
    };
    let date = |ms: Option<f64>| ms.map(|ms| day(Some(ms), cx));
    named("admin.audit.from", date(now.from), |now| now.from = None);
    named("admin.audit.to", date(now.to), |now| now.to = None);
    let kind = now.kind.as_ref().map(|kind| {
        let known = KINDS
            .iter()
            .find(|(module, rest, _)| format!("{module}.{rest}") == *kind);
        known.map_or_else(
            || kind.clone().into(),
            |(.., name)| cx.text(&format!("admin.audit.kind.{name}")),
        )
    });
    named("admin.audit.kind", kind, |now| now.kind = None);
    let outcome = worded("admin.outcome.", &now.outcome);
    named("admin.audit.outcome", outcome, |now| now.outcome = None);
    let by = worded("admin.audit.actedBy.", &now.acted_by);
    named("admin.audit.actedBy", by, |now| now.acted_by = None);
    let actor = now.actor.as_ref().map(|id| Known::person(id, cx));
    named("admin.audit.person", actor, |now| now.actor = None);
    named("admin.audit.capability", plain(&now.capability), |now| {
        now.capability = None
    });
    named("admin.audit.file", plain(&now.resource), |now| {
        now.resource = None
    });
    named("admin.audit.task", plain(&now.task), |now| now.task = None);
    named("admin.audit.operation", plain(&now.operation), |now| {
        now.operation = None
    });
    named("admin.audit.grant", plain(&now.grant), |now| {
        now.grant = None
    });
    named("admin.audit.mail.sender", plain(&now.sender), |now| {
        now.sender = None
    });
    named("admin.audit.mail.recipient", plain(&now.recipient), |now| {
        now.recipient = None
    });
    named(
        "admin.audit.mail.messageId",
        plain(&now.message_id),
        |now| now.message_id = None,
    );
    let delivery = worded("admin.audit.deliveryStatus.", &now.delivery_status);
    named("admin.audit.mail.deliveryStatus", delivery, |now| {
        now.delivery_status = None
    });
    let change = worded("admin.audit.changeKind.", &now.change_kind);
    named("admin.audit.changeKind", change, |now| {
        now.change_kind = None
    });
    let searched = worded("admin.audit.searchScope.", &now.search_scope);
    named("admin.audit.searchScope", searched, |now| {
        now.search_scope = None
    });
    named("admin.audit.ruleId", plain(&now.rule_id), |now| {
        now.rule_id = None
    });
    let stage = worded("admin.audit.takeoutStage.", &now.export_stage);
    named("admin.audit.takeoutStage", stage, |now| {
        now.export_stage = None
    });
    let scope = worded("admin.audit.takeoutScope.", &now.export_scope);
    named("admin.audit.takeoutScope", scope, |now| {
        now.export_scope = None
    });
    chips
}
