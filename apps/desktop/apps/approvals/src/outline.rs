//! A route in words: who decides at each step, and under which condition another way is taken.

use crate::{
    edit::{list, text},
    tools::Names,
};
use gpui::{App, Div, FontWeight, SharedString, div, prelude::*, px};
use ows_api::Value;
use ows_ui::{
    Paints, Words,
    parts::{column, quiet},
};

/// A condition as a person says it.
pub fn condition_words(one: &Value, fields: &[Value], cx: &App) -> SharedString {
    let kind = text(one, "/kind");
    let inside = |all: Vec<SharedString>| {
        format!(
            "{} ({})",
            cx.text(&format!("approvals.routing.{kind}")),
            all.join(" \u{b7} ")
        )
    };
    match kind {
        "not" => inside(vec![condition_words(&one["condition"], fields, cx)]).into(),
        "and" | "or" => inside(
            list(one, "/conditions")
                .iter()
                .map(|one| condition_words(one, fields, cx))
                .collect(),
        )
        .into(),
        _ => {
            let id = text(one, "/field");
            let label = fields
                .iter()
                .find(|field| text(field, "/id") == id)
                .map_or(id, |field| text(field, "/label"));
            let how = cx.text(&format!("approvals.routing.{}", text(one, "/op")));
            let value = match &one["value"] {
                Value::Null => String::new(),
                Value::String(text) => text.clone(),
                Value::Array(all) => all
                    .iter()
                    .filter_map(Value::as_str)
                    .collect::<Vec<_>>()
                    .join(", "),
                other => other.to_string(),
            };
            cx.text_with(
                "approvals.author.match",
                &[
                    ("field", label.into()),
                    ("op", how.as_ref().into()),
                    ("value", value.as_str().into()),
                ],
            )
        }
    }
}

/// Who a step goes to.
pub fn target_words(target: &Value, names: &Names, cx: &App) -> SharedString {
    let kind = text(target, "/kind");
    let what = cx.text(&format!("approvals.target.{kind}"));
    let named = |all: &[crate::model::Named], id: &str| {
        all.iter()
            .find(|one| one.id == id)
            .map(|one| one.name.clone())
    };
    let department = |id: &str| {
        names
            .departments
            .iter()
            .find(|(known, _)| known == id)
            .map(|(_, name)| name.to_string())
    };
    let missing = || cx.text("approvals.routing.fieldMissing").to_string();
    let detail = match kind {
        "users" => {
            let about = names.about.read(cx);
            let people = list(target, "/userIds")
                .iter()
                .filter_map(|id| about.person(id.as_str()?).cloned());
            Some(people.collect::<Vec<_>>().join(", ")).filter(|words| !words.is_empty())
        }
        "department_heads" => {
            let all = list(target, "/departmentIds")
                .iter()
                .filter_map(Value::as_str);
            Some(
                all.map(|id| department(id).unwrap_or_else(missing))
                    .collect::<Vec<_>>()
                    .join(", "),
            )
            .filter(|words| !words.is_empty())
        }
        "department_head" => Some(match text(target, "/departmentId") {
            "" => cx.text("approvals.author.requesterDept").to_string(),
            id => department(id).unwrap_or_else(missing),
        }),
        "role" => named(&names.roles, text(target, "/roleId")),
        "group" => named(&names.groups, text(target, "/groupId")),
        "manager" => {
            let level = target["level"].as_i64().unwrap_or(1);
            Some(
                cx.text_with("approvals.author.level", &[("level", level.into())])
                    .to_string(),
            )
        }
        "manager_chain" => Some(stop_words(&target["stopRule"], names, cx)),
        _ => None,
    };
    match detail {
        Some(detail) => format!("{what} \u{b7} {detail}").into(),
        None => what,
    }
}
fn stop_words(rule: &Value, names: &Names, cx: &App) -> String {
    let kind = text(rule, "/kind");
    let detail = match kind {
        "levels" => rule["maxLevels"].to_string(),
        "until_department_level" => rule["targetDepth"].to_string(),
        "until_approval_limit" => text(rule, "/currency").to_owned(),
        _ => match text(rule, "/title") {
            "" => names
                .roles
                .iter()
                .find(|role| role.id == text(rule, "/roleId"))
                .map(|role| role.name.clone())
                .unwrap_or_default(),
            title => title.to_owned(),
        },
    };
    let words = cx.text(&format!("approvals.stopRule.{kind}"));
    if detail.is_empty() {
        words.to_string()
    } else {
        format!("{words} ({detail})")
    }
}

/// The whole route, set in where a condition leads another way.
pub fn draw(nodes: &[Value], fields: &[Value], names: &Names, cx: &App) -> Div {
    let paint = cx.paint();
    let strong = |words: SharedString| div().font_weight(FontWeight::MEDIUM).child(words);
    let lane = || {
        column()
            .gap(px(6.))
            .ml(px(8.))
            .pl(px(12.))
            .border_l_2()
            .border_color(paint.outline_variant)
    };
    let steps = nodes.iter().enumerate().map(|(at, node)| {
        let label = match text(node, "/label") {
            "" => cx.text("approvals.designer.branchTitle"),
            label => label.to_owned().into(),
        };
        let head = strong(format!("{}. {label}", at + 1).into());
        if text(node, "/kind") == "branch" {
            let branches = list(node, "/branches").iter().map(|branch| {
                lane()
                    .child(div().text_color(paint.primary).child(condition_words(
                        &branch["when"],
                        fields,
                        cx,
                    )))
                    .child(draw(list(branch, "/steps"), fields, names, cx))
            });
            let rest = list(node, "/defaultSteps");
            let none = rest
                .is_empty()
                .then(|| quiet(cx.text("approvals.routing.skip"), cx));
            let rest = lane()
                .child(strong(cx.text("approvals.routing.otherwise")))
                .children(none)
                .child(draw(rest, fields, names, cx));
            return column()
                .gap(px(6.))
                .child(head)
                .children(branches)
                .child(rest);
        }
        let several = matches!(
            text(node, "/target/kind"),
            "users" | "department_heads" | "group" | "role"
        );
        let mode = several.then(|| {
            cx.text(if text(node, "/mode") == "all" {
                "approvals.mode.all"
            } else {
                "approvals.mode.any_one"
            })
        });
        let words = target_words(&node["target"], names, cx);
        let words = mode.map_or_else(
            || words.clone(),
            |mode| format!("{words} \u{b7} {mode}").into(),
        );
        column().gap(px(2.)).child(head).child(quiet(words, cx))
    });
    column().gap(px(10.)).children(steps)
}
