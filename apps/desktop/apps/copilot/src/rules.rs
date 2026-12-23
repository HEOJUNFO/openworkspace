//! What the agent may do: each rule with what holds, who set it, and what is left for the person to choose. And the
//! flows whose approvals the agent gives for them.

use gpui::{
    AnyElement, App, Context, IntoElement, ParentElement, SharedString, Styled, Window, prelude::*,
    px,
};
use gpui_component::{Disableable, switch::Switch};
use ows_api::{
    automation::{DecisionList, DecisionListInput},
    copilot::{
        ApprovalsGet, ApprovalsGetInput, ApprovalsGetOutput, ApprovalsSet, ApprovalsSetInput,
        PolicyGet, PolicyGetInput, PolicyUpdate, PolicyUpdateInput, policy_get::Policy,
    },
};
use ows_client::{Api, api::Answer};
use ows_ui::{
    Named, Route, Words,
    board::{Board, Body, Reading, Sheet, press, reading},
    cards::{block, lines},
    open,
    parts::{column, quiet, row, symbol},
    pick::choice_button,
};
use serde_json::{Value, json};
use std::collections::BTreeMap;

pub const BACKGROUND: &str = "agentProactive";
pub const MEMORY: &str = "agentMemory";
/// Stands for every flow.
const EVERY: &str = "*";

/// The rule's name, without the module's.
pub fn name(rule: &Policy) -> &str {
    rule.key.trim_start_matches("copilot.")
}

/// The names of the groups, for a rule a group has set.
pub type Groups = BTreeMap<String, String>;

pub fn rules(api: &Api) -> Answer<Vec<Policy>> {
    api.call::<PolicyGet>(&PolicyGetInput::default())
}
/// The groups the person may see. Without them a rule tells the group's id.
pub fn groups(api: &Api) -> Groups {
    let groups = api.call_value("organization.group.list", &json!({}));
    let groups = groups.unwrap_or_default();
    let text = |value: &Value| value.as_str().map(str::to_owned);
    let named = |group: &Value| Some((text(&group["id"])?, text(&group["name"])?));
    groups
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(named)
        .collect()
}

/// A value of a rule as the capability takes it: `true` and `false` are not words there.
fn plain(value: &Value) -> String {
    value
        .as_str()
        .map_or_else(|| value.to_string(), str::to_owned)
}
fn said(value: &Value, cx: &App) -> SharedString {
    let value = plain(value);
    match value.as_str() {
        "never" | "free" => cx.text(&format!("copilot.adminControls.ruling.{value}")),
        value => cx.text(&format!("copilot.rules.value.{value}")),
    }
}

/// A rule with its choice.
pub fn rule<S: Sheet>(rule: &Policy, groups: &Groups, cx: &mut Context<Board<S>>) -> AnyElement {
    let name = name(rule).to_owned();
    let title = cx.text(&format!("copilot.rule.{name}"));
    let value = said(&rule.value, cx);
    let level = if rule.level == "group" {
        let names = rule.groups.iter().flatten();
        let names = names.map(|id| groups.get(id).unwrap_or(id).as_str());
        let names = names.collect::<Vec<_>>().join(", ");
        cx.text_with("copilot.rules.level.group", &[("groups", names.into())])
    } else {
        cx.text(&format!("copilot.rules.level.{}", rule.level))
    };
    let given = [
        ("value", value.to_string().into()),
        ("level", level.to_string().into()),
    ];
    let mut under = vec![cx.text_with("copilot.rules.inEffect", &given)];
    if let Some(own) = rule.own.as_ref().filter(|_| rule.overridden == Some(true)) {
        let own = [("value", said(own, cx).to_string().into())];
        under.push(cx.text_with("copilot.rules.overridden", &own));
    }
    // What cannot be chosen is told with its reason, once for all such values.
    let refused = rule.choices.iter().filter(|choice| !choice.available);
    under.extend(refused.map(|choice| {
        let given = [
            ("value", said(&choice.value, cx).to_string().into()),
            ("reason", choice.reason.clone().unwrap_or_default().into()),
        ];
        cx.text_with("copilot.rules.notOffered", &given)
    }));
    let choice = match &rule.locked {
        Some(locked) => {
            let reason = [("reason", (&locked.reason).into())];
            row()
                .gap(px(6.))
                .child(symbol("lock").size(px(16.)))
                .child(quiet(cx.text_with("copilot.rules.locked", &reason), cx))
                .into_any_element()
        }
        None => {
            let above = [("value", value.to_string().into())];
            let above = cx.text_with("copilot.rules.useAbove", &above);
            let offered = rule.choices.iter().filter(|choice| choice.available);
            let offered = offered.map(|choice| (choice.value.clone(), said(&choice.value, cx)));
            let choices = std::iter::once((Value::Null, above)).chain(offered);
            let own = rule.own.clone().unwrap_or(Value::Null);
            let (key, version) = (rule.key.clone(), rule.version);
            let board = cx.entity();
            choice_button("rule", &own, choices.collect(), move |value, window, cx| {
                let input = PolicyUpdateInput {
                    key: key.clone(),
                    value,
                    expected_version: version,
                };
                board.update(cx, |board, cx| {
                    board.act("", window, cx, move |api| api.call::<PolicyUpdate>(&input));
                });
            })
            .into_any_element()
        }
    };
    row()
        .id(SharedString::from(name.clone()))
        .relative()
        .w_full()
        .gap(px(16.))
        .py(px(10.))
        .child(
            column()
                .flex_1()
                .min_w_0()
                .gap(px(2.))
                .child(title)
                .children(under.into_iter().map(|line| quiet(line, cx))),
        )
        .child(row().flex_none().max_w(px(300.)).child(choice))
        .named(format!("rule {name}"))
        .into_any_element()
}

pub struct Permissions;

pub struct Allowed {
    rules: Vec<Policy>,
    groups: Groups,
    approvals: Option<ApprovalsGetOutput>,
    /// The flows that asked the person, and those the agent answers for, by their ids.
    flows: BTreeMap<String, String>,
}

fn approvals(api: &Api) -> (Option<ApprovalsGetOutput>, BTreeMap<String, String>) {
    let kept = api.call::<ApprovalsGet>(&ApprovalsGetInput::default()).ok();
    let mut flows = BTreeMap::new();
    for state in ["pending", "approved", "declined"] {
        let input = DecisionListInput {
            state: Some(state.into()),
            limit: Some(50),
        };
        for asked in api.call::<DecisionList>(&input).unwrap_or_default() {
            let name = asked.name.unwrap_or_else(|| asked.flow.clone());
            flows.entry(asked.flow).or_insert(name);
        }
    }
    for flow in kept.iter().flat_map(|kept| &kept.flows) {
        if flow != EVERY {
            flows.entry(flow.clone()).or_insert_with(|| flow.clone());
        }
    }
    (kept, flows)
}

impl Sheet for Permissions {
    type Read = Allowed;
    const FOLLOWS: &'static [&'static str] = &["copilot.policy.", "copilot.agent."];

    fn read(&self, _: &Route, _: &App) -> Reading<Allowed> {
        reading(|api| {
            let (approvals, flows) = approvals(api);
            Ok(Allowed {
                rules: rules(api)?,
                groups: groups(api),
                approvals,
                flows,
            })
        })
    }
    fn title(&self, _: Option<&Allowed>, cx: &App) -> SharedString {
        cx.text("copilot.work.myAgents")
    }

    fn draw(
        board: &Board<Self>,
        read: &Allowed,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let mut parts = vec![];
        if let Some(kept) = &read.approvals {
            parts.push(answers(board, kept, &read.flows, cx));
        }
        // The other two have pages of their own, where what they switch on is seen.
        let apart = |rule: &&Policy| ![BACKGROUND, MEMORY].contains(&name(rule));
        let rules = read.rules.iter().filter(apart);
        let rules = rules.map(|one| rule(one, &read.groups, cx));
        let rules = lines(rules.collect(), cx);
        let agents = press("my-agents", "copilot.own.agents", cx)
            .on_click(|_, window, cx| open(Route::of(["agents"]), window, cx));
        parts.push(
            block(
                cx.text("copilot.rules.title"),
                Some(cx.text("copilot.rules.intro")),
                vec![agents.into_any_element()],
                cx,
            )
            .child(rules)
            .into_any_element(),
        );
        Body::Parts(parts)
    }
}

/// Which flows' approvals the agent gives.
fn answers(
    board: &Board<Permissions>,
    kept: &ApprovalsGetOutput,
    flows: &BTreeMap<String, String>,
    cx: &mut Context<Board<Permissions>>,
) -> AnyElement {
    let every = kept.flows.iter().any(|flow| flow == EVERY);
    let version = kept.version;
    let switch = |flow: &str, label: SharedString, on: bool| {
        let (flow, others) = (flow.to_owned(), kept.flows.clone());
        let name = format!("answers {flow}");
        let switch = Switch::new(SharedString::from(name.clone()))
            .checked(on)
            .disabled(board.busy)
            .accessibility_label(label.clone())
            .on_click(cx.listener(move |board, on: &bool, window, cx| {
                let others = others
                    .iter()
                    .filter(|other| **other != flow && flow != EVERY);
                let mut flows: Vec<_> = others.cloned().collect();
                if *on {
                    flows.push(flow.clone());
                }
                let input = ApprovalsSetInput {
                    flows,
                    expected_version: version,
                };
                board.act("", window, cx, move |api| api.call::<ApprovalsSet>(&input));
            }));
        row()
            .w_full()
            .gap(px(16.))
            .py(px(8.))
            .child(gpui::div().flex_1().min_w_0().truncate().child(label))
            .child(gpui::div().relative().child(switch).named(name))
            .into_any_element()
    };
    let label = cx.text("copilot.work.approvalsEvery");
    let mut rows = vec![switch(EVERY, label, every)];
    if !every {
        let on = |flow: &String| kept.flows.contains(flow);
        rows.extend(
            flows
                .iter()
                .map(|(flow, name)| switch(flow, name.clone().into(), on(flow))),
        );
    }
    let none =
        (!every && flows.is_empty()).then(|| quiet(cx.text("copilot.work.approvalsNone"), cx));
    block(
        cx.text("copilot.work.approvals"),
        Some(cx.text("copilot.work.approvalsLead")),
        vec![],
        cx,
    )
    .child(lines(rows, cx))
    .children(none)
    .into_any_element()
}
