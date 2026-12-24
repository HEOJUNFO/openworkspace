//! The settings that hold for one person, each with where it comes from and what else was said on the way.

use super::{
    edit::layer,
    value::{label, shown},
};
use crate::known::Known;
use gpui::{App, Entity, IntoElement, ParentElement, SharedString, Styled, Window, div, px};
use ows_api::admin::{SettingMember, SettingMemberInput};
use ows_ui::{
    cards::tell,
    parts::{column, quiet},
    records::{Batch, Records},
};
use serde_json::Value;

/// A setting as it holds for the person: its key, the value, the layers it went through, and the names of those.
#[derive(Clone)]
pub struct Policy {
    key: String,
    effective: Value,
    trace: Vec<Value>,
    names: Value,
}

fn value_of(key: &str, value: &Value, cx: &App) -> SharedString {
    let value = (!value.is_null()).then_some(value);
    match Known::setting(key, cx) {
        Some(setting) => shown(setting, value, value.is_some(), cx),
        None => value.map(Value::to_string).unwrap_or_default().into(),
    }
}
/// A setting's name and what a value of it says, where the value stands alone.
pub fn plain(key: &str, value: &Value, cx: &App) -> (SharedString, SharedString) {
    let setting = Known::setting(key, cx);
    let name = setting.map_or_else(|| key.to_owned().into(), |setting| label(setting, cx));
    (name, value_of(key, value, cx))
}
/// Who said it: a department or groups by their names, or the layer.
fn from(names: &Value, said: &Value, layer_field: &str, cx: &App) -> SharedString {
    let name = |id: &str| names[id].as_str().unwrap_or(id).to_owned();
    let department = said["sourceDepartment"]
        .as_str()
        .or(said["departmentId"].as_str());
    if let Some(id) = department {
        return crate::known::path_words(&name(id)).into();
    }
    let groups = said["sourceGroups"]
        .as_array()
        .or(said["groups"].as_array());
    let groups = groups.into_iter().flatten().filter_map(Value::as_str);
    let groups: Vec<_> = groups.map(name).collect();
    if !groups.is_empty() {
        return groups.join(", ").into();
    }
    layer(said[layer_field].as_str().unwrap_or_default(), cx)
}

pub fn member_policies(user: &str, window: &mut Window, cx: &mut App) -> Entity<Records<Policy>> {
    use gpui::AppContext;
    let user = user.to_owned();
    cx.new(|cx| {
        Records::<Policy>::new(
            |policy| policy.key.clone(),
            move |api, _| {
                let answer = api.call::<SettingMember>(&SettingMemberInput {
                    user_id: user.clone(),
                    assignment: None,
                })?;
                let policies = answer.settings.into_iter().map(|setting| Policy {
                    key: setting["key"].as_str().unwrap_or_default().to_owned(),
                    effective: setting["effective"].clone(),
                    trace: setting["trace"].as_array().cloned().unwrap_or_default(),
                    names: answer.names.clone(),
                });
                let mut policies: Vec<_> = policies.collect();
                // What was changed for them on the way comes first.
                policies.sort_by_key(|policy| std::cmp::Reverse(policy.trace.len() > 1));
                Ok(Batch::from(policies))
            },
            window,
            cx,
        )
        .column("admin.policy.setting", |policy, cx| {
            let setting = Known::setting(&policy.key, cx);
            setting.map_or_else(|| policy.key.clone().into(), |setting| label(setting, cx))
        })
        .found_by(|policy, _| policy.key.clone().into())
        .column("admin.policy.value", |policy, cx| {
            value_of(&policy.key, &policy.effective["value"], cx)
        })
        .wide(260.)
        .column("admin.policy.source", |policy, cx| {
            from(&policy.names, &policy.effective, "source", cx)
        })
        .wide(200.)
        .searched("admin.organization.groups.findPolicy", window, cx)
        .opens(open)
        .saves("policies.csv")
    })
}

/// How the value came about, layer by layer.
fn open(policy: &Policy, window: &mut Window, cx: &mut App) {
    let policy = policy.clone();
    let setting = Known::setting(&policy.key, cx);
    let title = setting.map_or_else(|| policy.key.clone().into(), |setting| label(setting, cx));
    tell(
        title,
        520.,
        move |_, cx| {
            let reason = policy.effective["locked"]["reason"].as_str();
            let steps = policy.trace.iter().map(|step| {
                let who = from(&policy.names, step, "layer", cx);
                let value = value_of(&policy.key, &step["value"], cx);
                div()
                    .py(px(6.))
                    .child(format!("{who} \u{b7} {value}"))
                    .children(step["lock"].as_str().map(|lock| quiet(lock.to_owned(), cx)))
            });
            column()
                .gap(px(6.))
                .child(quiet(policy.key.clone(), cx))
                .children(steps)
                .children(reason.map(|reason| quiet(reason.to_owned(), cx)))
                .into_any_element()
        },
        window,
        cx,
    );
}
