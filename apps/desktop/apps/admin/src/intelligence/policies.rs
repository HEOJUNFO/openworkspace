//! AI models, Policies: which models are allowed, whether people bring their own keys, where data may go, and what
//! everything may cost.

use super::{
    dollars, key,
    page::{Intelligence, Read, may_choose},
    usage::METERS,
};
use crate::{common::*, settings};
use gpui_component::switch::Switch;
use ows_api::models::policy_get::{Meters, Model as Allowed};
use serde_json::json;

type Page = Board<Intelligence>;
const ALLOWED: &str = "models.policy.allowedModels";
const KEYS: &str = "models.policy.memberKeys";
/// What the page draws from the settings themselves: the budgets, the allowances and the rest of the policy.
const LIMITS: &[&str] = &[
    "models.policy.personalChoice",
    "models.policy.privateData",
    "models.budget.",
    "models.allowance.",
    "models.traces.",
];
const SOURCES: [&str; 4] = ["drive", "calendar", "mail", "chat"];

pub fn limits(window: &mut Window, cx: &mut App) -> Entity<Settings> {
    Settings::named(LIMITS, window, cx)
}

pub fn draw(board: &Page, read: &Read, cx: &mut Context<Page>) -> Parts {
    vec![
        lead("admin.models.policies.lead", cx),
        draw_spent(read, cx),
        draw_allowed(board, read, cx),
        draw_keys(read, cx),
        block(cx.text("admin.models.policies.budget"), None, vec![], cx)
            .child(quiet(cx.text("admin.models.policies.budgetLead"), cx))
            .child(quiet(cx.text("admin.models.policies.agentLimits"), cx))
            .child(board.sheet.limits.clone())
            .into_any_element(),
        quiet(cx.text("admin.models.policies.diagnosis"), cx).into_any_element(),
    ]
}
fn draw_spent(read: &Read, cx: &App) -> AnyElement {
    let budget = &read.policy.budget;
    let spent = dollars(budget.spent_micros);
    let month = cx.clock().at(budget.month as i64);
    let month = cx.clock().month_of(month.date(), true);
    let mut given = vec![("spent", spent.into()), ("month", month.into())];
    let said = match budget.limit_micros {
        Some(limit) => {
            given.push(("limit", dollars(limit).into()));
            cx.text_with("admin.models.policies.spent", &given)
        }
        None => cx.text_with("admin.models.policies.spentNoLimit", &given),
    };
    let tone = match budget.state.as_str() {
        "warning" => Tone::Look,
        "reached" => Tone::Bad,
        _ => Tone::Good,
    };
    let mut part = block(cx.text("admin.intelligence.spent"), Some(said), vec![], cx);
    if let Some(limit) = budget.limit_micros.filter(|limit| *limit > 0) {
        part = part.child(meter(budget.spent_micros as f64 / limit as f64, tone, cx));
    }
    if budget.state != "ok" {
        let warning = cx.text(&format!("admin.models.policies.state.{}", budget.state));
        part = part.child(note("warning", warning, tone, cx));
    }
    let lines = METERS.map(|line| {
        let name = cx.text(&format!("admin.models.meter.{line}"));
        (name, dollars(of_meter(&budget.meters, line)).into())
    });
    part.child(facts(lines.into(), cx)).into_any_element()
}
fn of_meter(meters: &Meters, line: &str) -> i64 {
    match line {
        "conversation" => meters.conversation,
        "onItsOwn" => meters.on_its_own,
        "meetingHost" => meters.meeting_host,
        "spaceAgent" => meters.space_agent,
        "organizationAgent" => meters.organization_agent,
        "replay" => meters.replay,
        _ => meters.service,
    }
}
/// Why a policy cannot be changed here, where the installation keeps it.
fn locked(key: &str, read: &Read, cx: &App) -> Option<SharedString> {
    let mut settings = read.policy.settings.iter();
    let locked = settings
        .find(|setting| setting.key == key)?
        .locked
        .as_ref()?;
    let reason = locked.reason.clone().unwrap_or_default();
    Some(with("admin.models.policies.locked", "reason", reason, cx))
}
fn draw_allowed(board: &Page, read: &Read, cx: &mut Context<Page>) -> AnyElement {
    let mut settings = read.policy.settings.iter();
    let setting = settings.find(|setting| setting.key == ALLOWED);
    let limited =
        setting.is_some_and(|setting| setting.value.as_ref().is_some_and(Value::is_array));
    let lock = locked(ALLOWED, read, cx);
    let may = may_choose(cx) && lock.is_none() && !board.busy;
    let models = &read.policy.models;
    let all: Vec<_> = models
        .iter()
        .map(|one| key(&one.connection, &one.model))
        .collect();
    let limit = Switch::new("limit-models")
        .checked(limited)
        .disabled(!may || models.is_empty())
        .on_click(cx.listener(move |board, on: &bool, window, cx| {
            allow(board, on.then(|| all.clone()), window, cx);
        }));
    let limit = div().child(limit).named("limit-models").into_any_element();
    let part = block(
        cx.text("admin.models.policies.models"),
        Some(cx.text("admin.models.policies.modelsLead")),
        vec![],
        cx,
    )
    .children(lock.map(|lock| note("lock", lock, Tone::Plain, cx)))
    .child(line(
        None,
        cx.text("admin.models.policies.limitModels"),
        [],
        vec![limit],
        cx,
    ));
    if models.is_empty() {
        let none = quiet(cx.text("admin.models.models.none"), cx);
        return part.child(none).into_any_element();
    }
    let rows = models
        .iter()
        .map(|model| draw_model(model, models, limited && may, cx));
    part.child(lines(rows.collect(), cx)).into_any_element()
}
fn draw_model(model: &Allowed, all: &[Allowed], may: bool, cx: &mut Context<Page>) -> AnyElement {
    let id = key(&model.connection, &model.model);
    let others = all.iter().filter(|one| one.allowed);
    let others = others.map(|one| key(&one.connection, &one.model));
    let others: Vec<_> = others.filter(|other| *other != id).collect();
    let this = id.clone();
    let switch = Switch::new(SharedString::from(format!("allow {id}")))
        .checked(model.allowed)
        .disabled(!may)
        .on_click(cx.listener(move |board, on: &bool, window, cx| {
            let mut allowed = others.clone();
            if *on {
                allowed.push(this.clone());
            }
            allow(board, Some(allowed), window, cx);
        }));
    let data = if model.private {
        "admin.models.connections.stays"
    } else {
        "admin.models.connections.leaves"
    };
    let under = format!("{} \u{b7} {}", model.connection_name, cx.text(data)).into();
    let words_of = if model.allowed {
        ("admin.models.policies.yes", Tone::Good)
    } else {
        ("admin.models.policies.no", Tone::Plain)
    };
    let back = vec![
        state(cx.text(words_of.0), words_of.1, cx).into_any_element(),
        div()
            .child(switch)
            .named(format!("allow {id}"))
            .into_any_element(),
    ];
    line(None, model.name.clone(), [under], back, cx).into_any_element()
}
/// Keeps the list of the models allowed, or gives it up, so that all are.
fn allow(
    board: &mut Page,
    models: Option<Vec<String>>,
    window: &mut Window,
    cx: &mut Context<Page>,
) {
    let Some(setting) = settings::find(ALLOWED, cx) else {
        return;
    };
    board.act("ui.saved", window, cx, move |api| match &models {
        Some(models) => settings::set(api, &setting, json!(models)),
        None => settings::unset(api, &setting),
    });
}

/// What the organization says of keys people bring, as the setting keeps it: the mode, then what is allowed, each
/// with what it is before a colon.
#[derive(Default)]
struct OwnKeys {
    mode: String,
    everyone: bool,
    providers: Vec<String>,
    audience: Vec<String>,
    sources: Vec<String>,
    models: Vec<String>,
}
fn own_keys(read: &Read) -> OwnKeys {
    let mut settings = read.policy.settings.iter();
    let value = settings
        .find(|setting| setting.key == KEYS)
        .and_then(|one| one.value.as_ref());
    let values = value
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str);
    let mut keys = OwnKeys {
        mode: "off".into(),
        ..Default::default()
    };
    for value in values {
        match value.split_once(':') {
            Some(("provider", id)) => keys.providers.push(id.into()),
            Some(("group" | "department", _)) => keys.audience.push(value.into()),
            Some(("source", id)) => keys.sources.push(id.into()),
            Some(("model", id)) => keys.models.push(id.into()),
            _ if value == "everyone" => keys.everyone = true,
            _ => keys.mode = value.into(),
        }
    }
    keys
}
fn draw_keys(read: &Read, cx: &mut Context<Page>) -> AnyElement {
    let keys = own_keys(read);
    let lock = locked(KEYS, read, cx);
    let change = (may_choose(cx) && lock.is_none())
        .then(|| also("own-keys", "admin.change", cx, change_keys));
    let mode = cx.text(&format!("admin.models.keys.{}", keys.mode));
    let mut told = vec![(cx.text("admin.models.keys.access"), mode)];
    if keys.mode != "off" {
        let audience = if keys.everyone {
            cx.text("admin.models.keys.everyone")
        } else {
            let names = audiences(cx)
                .into_iter()
                .filter(|one| keys.audience.contains(&one.value));
            names
                .map(|one| one.name)
                .collect::<Vec<_>>()
                .join(", ")
                .into()
        };
        told.push((cx.text("admin.models.keys.audience"), audience));
        let providers = read.policy.member_providers.iter().flatten();
        let providers = providers.filter(|one| keys.providers.contains(&one.id));
        let providers = providers
            .map(|one| one.name.clone())
            .collect::<Vec<_>>()
            .join(", ");
        told.push((cx.text("admin.models.keys.providers"), providers.into()));
        if keys.mode == "custom" {
            let sources = keys.sources.iter();
            let sources = sources.map(|one| cx.text(&format!("admin.models.keys.{one}")));
            let sources = sources.collect::<Vec<_>>().join(", ");
            told.push((cx.text("admin.models.keys.sources"), sources.into()));
        }
        if !keys.models.is_empty() {
            told.push((
                cx.text("admin.models.keys.specific"),
                keys.models.join(", ").into(),
            ));
        }
    }
    let lead = cx.text("admin.models.keys.hint");
    block(
        cx.text("admin.models.keys.title"),
        Some(lead),
        change.into_iter().collect(),
        cx,
    )
    .children(lock.map(|lock| note("lock", lock, Tone::Plain, cx)))
    .child(facts(told, cx))
    .into_any_element()
}
/// The groups and the departments a person may stand in, by the words the setting keeps.
fn audiences(cx: &App) -> Vec<Choice> {
    let known = Known::of(cx);
    let named = |kind: &str, all: &[Choice]| {
        let all = all
            .iter()
            .map(|one| Choice::from((format!("{kind}:{}", one.value), one.name.clone())));
        all.collect::<Vec<_>>()
    };
    let mut audiences = named("department", &known.departments);
    audiences.extend(named("group", &known.groups));
    audiences
}
fn change_keys(board: &mut Page, window: &mut Window, cx: &mut Context<Page>) {
    let Some(read) = board.read.ready() else {
        return;
    };
    let Some(setting) = settings::find(KEYS, cx) else {
        return;
    };
    let keys = own_keys(read);
    let providers = read.policy.member_providers.iter().flatten();
    let providers = providers.map(|one| Choice::from((one.id.clone(), one.name.clone())));
    let providers: Vec<_> = providers.collect();
    let modes = choices("admin.models.keys.", ["off", "text", "custom", "full"], cx);
    let sources = choices("admin.models.keys.", SOURCES, cx);
    let who = choices("admin.models.keys.", ["everyone", "selected"], cx);
    let audiences = audiences(cx);
    let now = if keys.everyone || keys.audience.is_empty() {
        "everyone"
    } else {
        "selected"
    };
    let models = keys.models.join("\n");
    let form = Form::new(window, cx, |form| {
        const ON: &[&str] = &["text", "custom", "full"];
        form.one("mode", "admin.models.keys.access", &keys.mode, modes)
            .note("admin.models.keys.notice")
            .when("mode", &["full"])
            .one("who", "admin.models.keys.audience", now, who)
            .when("mode", ON)
            .ticks(
                "audience",
                "admin.models.keys.scope",
                keys.audience,
                audiences,
            )
            .when("who", &["selected"])
            .ticks(
                "sources",
                "admin.models.keys.sources",
                keys.sources,
                sources,
            )
            .when("mode", &["custom"])
            .ticks(
                "providers",
                "admin.models.keys.providers",
                keys.providers,
                providers,
            )
            .needed()
            .when("mode", ON)
            .lines("models", "admin.models.keys.specific", &models)
            .when("mode", ON);
    });
    let ask = asking("admin.models.keys.title", "admin.models.save", cx).width(560.);
    board.ask(ask, form, "ui.saved", window, cx, move |api, given| {
        let mode = given.text("mode");
        if mode == "off" {
            return settings::set(api, &setting, json!([]));
        }
        let of = |kind: &str, values: Vec<String>| {
            let values = values.into_iter().map(|value| format!("{kind}:{value}"));
            values.collect::<Vec<_>>()
        };
        let mut value = vec![mode.clone()];
        value.extend(of("provider", given.many("providers")));
        if given.text("who") == "everyone" {
            value.push("everyone".into());
        } else {
            value.extend(given.many("audience"));
        }
        if mode == "custom" {
            value.extend(of("source", given.many("sources")));
        }
        value.extend(of("model", given.apart("models")));
        settings::set(api, &setting, json!(value))
    });
}
