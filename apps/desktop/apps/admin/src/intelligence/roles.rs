//! AI models, Roles: which model plays which part. Every AI feature follows its role unless it was given its own.

use super::{
    asked, dollars, key_of, label,
    page::{Intelligence, Read, may_choose},
    usable,
};
use crate::common::*;
use ows_api::models::{
    ReleasePropose, ReleaseProposeInput, ReleaseReplay, ReleaseReplayInput, RolePreview,
    RolePreviewInput, RolePreviewOutput as Preview, RoleUpdate, RoleUpdateInput,
    connection_list::Connection, model_list::Model, release_propose::Changes, role_list::Role,
};
use serde_json::json;

type Page = Board<Intelligence>;
const EFFORTS: [&str; 4] = ["off", "low", "medium", "high"];

pub fn role_name(role: &str, cx: &App) -> SharedString {
    cx.text(&format!("admin.models.roles.{role}"))
}
/// Whether how hard a model thinks can be set, by its provider and its name, as the workspace decides it.
fn thinks(model: &Model, connections: &[Connection]) -> bool {
    let mut connections = connections.iter();
    let connection = connections.find(|one| one.id == model.connection);
    let Some(preset) = connection.map(|one| one.preset.as_str()) else {
        return false;
    };
    let name = model
        .model
        .rsplit('/')
        .next()
        .unwrap_or_default()
        .to_lowercase();
    let begins = |starts: &[&str]| starts.iter().any(|start| name.starts_with(start));
    let numbered = |start: &str, least: char| {
        let rest = name.strip_prefix(start);
        rest.and_then(|rest| rest.chars().next())
            .is_some_and(|next| (least..='9').contains(&next))
    };
    match preset {
        "openai" => begins(&["gpt-5"]) || numbered("o", '1'),
        "anthropic" => {
            begins(&[
                "claude-3.7",
                "claude-3-7",
                "claude-sonnet-4",
                "claude-opus-4",
            ]) || numbered("claude-", '4')
        }
        "google" => begins(&["gemini-2.5"]) || numbered("gemini-", '3'),
        _ => false,
    }
}

pub fn draw(board: &Page, read: &Read, cx: &mut Context<Page>) -> Parts {
    let may = may_choose(cx);
    let shown = read.roles.iter().filter(|role| !role.hidden);
    let rows = shown
        .map(|role| draw_role(board, role, read, may, cx))
        .collect();
    vec![
        lead("admin.models.roles.lead", cx),
        block(cx.text("admin.models.tab.roles"), None, vec![], cx)
            .child(lines(rows, cx))
            .into_any_element(),
    ]
}
fn draw_role(
    board: &Page,
    role: &Role,
    read: &Read,
    may: bool,
    cx: &mut Context<Page>,
) -> AnyElement {
    let mut under = vec![cx.text(&format!("admin.models.roles.{}.about", role.role))];
    if role.role == "chat" && role.main_supports_vision == Some(true) {
        under.push(cx.text("admin.models.roles.handlesImagesIn"));
    }
    let mut chosen = match &role.model {
        Some(model) => vec![SharedString::from(label(&read.models, model))],
        None => vec![],
    };
    if let Some(effort) = &role.reasoning_effort {
        let effort = cx.text(&format!("admin.models.reasoningEffort.{effort}"));
        chosen.push(with(
            "admin.models.roles.reasoningEffortBadge",
            "effort",
            effort,
            cx,
        ));
    }
    if role.source == "deployment_default" {
        chosen.push(cx.text("admin.models.roles.fromDefault"));
    }
    if let Some(fallback) = &role.fallback {
        let fallback = label(&read.models, fallback);
        chosen.push(with("admin.intelligence.fallback", "model", fallback, cx));
    }
    if !chosen.is_empty() {
        under.push(chosen.join(" \u{b7} ").into());
    }
    let following = role.following_feature_count.max(0) as usize;
    let mut follows = counted("admin.models.roles.followingCount", following, cx).to_string();
    let names = role.following_features.iter().map(|one| one.name.as_str());
    let names = names.collect::<Vec<_>>().join(", ");
    if !names.is_empty() {
        follows = format!("{follows}: {names}");
    }
    under.push(follows.into());
    let calls = counted(
        "admin.models.features.callsValue",
        role.calls30d.max(0) as usize,
        cx,
    );
    let spent = dollars(role.spend30d_micros);
    let spend = cx.text("admin.models.roles.spend30d");
    under.push(format!("{spend}: {spent} \u{b7} {calls}").into());
    for own in &role.overrides {
        let name = match &own.feature_name {
            Some(feature) => format!("{feature} \u{2014} {}", own.label),
            None => own.label.clone(),
        };
        let model = label(&read.models, &own.model);
        let why = own.override_reason.clone().map(SharedString::from);
        let why = why.unwrap_or_else(|| cx.text("admin.models.roles.overrideNoReason"));
        let owns = cx.text("admin.models.features.overridesRole");
        under.push(format!("{owns}: {name} \u{b7} {model} \u{b7} {why}").into());
    }
    let mut back = Vec::new();
    if role.model.is_none() {
        let unset = cx.text("admin.models.roles.unset");
        back.push(state(unset, Tone::Look, cx).into_any_element());
    }
    if may {
        let one = role.clone();
        let name = format!("change {}", role.role);
        let label = "admin.models.roles.change";
        back.push(tool(
            name,
            "edit",
            label,
            board,
            cx,
            move |board, window, cx| {
                change(board, &one, window, cx);
            },
        ));
    }
    let front = front(icon_of(&role.role), cx);
    line(Some(front), role_name(&role.role, cx), under, back, cx).into_any_element()
}
fn icon_of(role: &str) -> &'static str {
    match role {
        "fast" => "bolt",
        "vision" => "visibility",
        "embedding" => "search",
        "speech" => "volume_up",
        "transcription" => "mic",
        "translation" => "translate",
        "image" => "image",
        _ => "smart_toy",
    }
}
/// What changing a role does to the features that follow it, and to what they cost.
fn impact(preview: &Preview, cx: &App) -> SharedString {
    let count = preview
        .affected_feature_count
        .max(preview.affected_use_count);
    let features = preview.affected_features.iter().map(|one| one.name.clone());
    let mut names: Vec<_> = features.collect();
    if names.is_empty() {
        names.extend(preview.affected_uses.iter().map(|one| one.label.clone()));
    }
    let mut said = if count > 0 {
        let given = [("count", count.into()), ("names", names.join(", ").into())];
        cx.text_with("admin.models.roles.impactAffected", &given)
            .to_string()
    } else {
        cx.text("admin.models.roles.impactNone").to_string()
    };
    if preview.unaffected_override_count > 0 {
        let count = preview.unaffected_override_count as usize;
        said = format!(
            "{said} {}",
            counted("admin.models.roles.impactOverrides", count, cx)
        );
    }
    let now = dollars(preview.current_cost30d_micros);
    if preview.affected_use_count == 0 && preview.current_cost30d_micros == 0 {
        return said.into();
    }
    let prices = preview
        .projected_cost30d_micros
        .zip(preview.estimated_delta_micros);
    let cost = match prices.filter(|_| preview.price_available) {
        Some((then, delta)) => {
            let sign = if delta > 0 { "+" } else { "" };
            let given = [
                ("current", now.into()),
                ("projected", dollars(then).into()),
                ("delta", format!("{sign}{}", dollars(delta)).into()),
            ];
            cx.text_with("admin.models.roles.impactCost", &given)
        }
        None => with("admin.models.roles.impactNoPrice", "current", now, cx),
    };
    format!("{said} {cost}").into()
}
fn change(board: &mut Page, role: &Role, window: &mut Window, cx: &mut Context<Page>) {
    let Some(read) = board.read.ready().cloned() else {
        return;
    };
    let fitting = usable(&read.models, &read.connections, &role.role, &[]);
    let and_none = |none: &str| {
        let mut all = vec![Choice::from((String::new(), cx.text(none)))];
        all.extend(fitting.iter().cloned());
        all
    };
    let primary = and_none("admin.models.roles.unset");
    let fallback = and_none("admin.models.roles.noFallback");
    let thinking: Vec<String> = read
        .models
        .iter()
        .filter(|model| thinks(model, &read.connections))
        .map(|model| super::key(&model.connection, &model.model))
        .filter(|key| fitting.iter().any(|choice| choice.value == *key))
        .collect();
    let default = cx.text("admin.models.reasoningEffort.default");
    let mut efforts = vec![Choice::from((String::new(), default))];
    efforts.extend(choices("admin.models.reasoningEffort.", EFFORTS, cx));
    // A trial on recorded cases before it applies belongs to the releases, which are a suite of their own.
    let session = Known::of(cx).session.ready().cloned();
    let suites = session
        .map(|session| session.enabled_suites)
        .unwrap_or_default();
    let trial = suites.iter().any(|suite| suite == "ai.operations")
        && Known::may("models.release.promote", cx);
    let how = vec![
        Choice::from(("save", cx.text("admin.models.roles.saveImmediately"))),
        Choice::from(("trial", cx.text("admin.models.roles.replayFirst"))),
    ];
    let now = role.clone();
    let keyed = |model: &Option<_>| model.as_ref().map(key_of).unwrap_or_default();
    let (model, second) = (keyed(&now.model), keyed(&now.fallback));
    let effort = now.reasoning_effort.clone().unwrap_or_default();
    let asking_of = role.role.clone();
    let form = Form::new(window, cx, |form| {
        form.note("admin.models.roles.editLead")
            .pick("model", "admin.models.roles.selectModel", &model, primary)
            .pick(
                "fallback",
                "admin.models.roles.selectFallback",
                &second,
                fallback,
            );
        if !thinking.is_empty() {
            form.one(
                "effort",
                "admin.models.roles.selectReasoningEffort",
                &effort,
                efforts,
            )
            .help("admin.intelligence.effortHelp");
        }
        form.check(
            "impact",
            "admin.models.roles.impactTitle",
            move |api, given| {
                api.call::<RolePreview>(&RolePreviewInput {
                    role: asking_of.clone(),
                    model: Some(asked(&given.text("model"))),
                    fallback: Some(asked(&given.text("fallback"))),
                })
            },
            |preview, cx| impact(&preview, cx),
        );
        if trial {
            form.one("how", "admin.intelligence.apply", "save", how);
        }
    });
    let name = role_name(&role.role, cx);
    let title = with("admin.models.roles.editTitle", "role", name.clone(), cx);
    let ask = Ask::new(title, cx.text("admin.save")).width(580.);
    let release = with("admin.models.roles.replayReleaseName", "role", name, cx).to_string();
    let work = move |api: &Api, given: &Given| {
        let (model, fallback) = (asked(&given.text("model")), asked(&given.text("fallback")));
        let can_think = thinking.contains(&given.text("model"));
        let effort = given.some("effort").filter(|_| can_think);
        if given.text("how") != "trial" {
            let changed = can_think && effort != now.reasoning_effort;
            api.call::<RoleUpdate>(&RoleUpdateInput {
                role: now.role.clone(),
                expected_version: Some(now.version),
                model: Some(model),
                fallback: Some(fallback),
                reasoning_effort: changed.then(|| json!(effort)),
            })?;
            return Ok(None);
        }
        let mut changes = json!({ "model": model });
        if let Some(fallback) = fallback {
            changes["fallback"] = json!(fallback);
        }
        if let Some(effort) = effort {
            changes["reasoningEffort"] = json!(effort);
        }
        let proposed = api.call::<ReleasePropose>(&ReleaseProposeInput {
            name: release.clone(),
            changes: Some(Changes {
                roles: Some(json!({ now.role.clone(): changes })),
                ..Default::default()
            }),
            ..Default::default()
        })?;
        let id = proposed.release["id"]
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let trial = api.call::<ReleaseReplay>(&ReleaseReplayInput {
            release_id: id,
            ..Default::default()
        })?;
        Ok(trial.replay)
    };
    board.ask_then(ask, form, window, cx, work, |_, trial, window, cx| {
        let Some(trial) = trial else {
            return toast(cx.text("ui.saved"), window, cx);
        };
        toast(super::releases::outcome(&trial, cx), window, cx);
        go("models.releases", window, cx);
    });
}
