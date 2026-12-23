//! Changing a setting, and what can be asked about it: why its value applies, its history, what a change would do, and
//! which group's exception comes first.

use super::{
    Scope,
    value::{description, field, label, shown, taken},
};
use crate::known::Known;
use gpui::{App, IntoElement, ParentElement, SharedString, Styled, Window};
use ows_api::Value;
use ows_api::admin::{
    ContextExplainSetting, ContextExplainSettingInput, SettingChange, SettingChangeInput,
    SettingHistory, SettingHistoryInput, SettingPreview, SettingPreviewInput,
    setting_list::Setting,
};
use ows_client::{Api, api::Answer};
use ows_ui::{
    Words,
    cards::{Tone, facts, lines, note, tell},
    form::{self, Form, Given},
    parts::{Ask, Parts, column, quiet, toast, toast_problem},
    work,
};
use std::rc::Rc;

/// What the console calls when a change is made: the lists read again.
pub type Then = Rc<dyn Fn(&mut Window, &mut App)>;

/// The parts of an input that say where the setting is changed.
struct Target {
    deployment: Option<bool>,
    department: Option<String>,
    group: Option<String>,
}
fn target(scope: &Scope) -> Target {
    let mut target = Target {
        deployment: None,
        department: None,
        group: None,
    };
    match scope {
        Scope::Organization => {}
        Scope::Deployment => target.deployment = Some(true),
        Scope::Department(id) => target.department = Some(id.clone()),
        Scope::Group(id) => target.group = Some(id.clone()),
    }
    target
}

fn version(setting: &Setting) -> i64 {
    setting.own.as_ref().map_or(0, |own| own.version)
}
/// Whether a value or a lock is set at the scope that is shown.
pub fn is_set_here(setting: &Setting) -> bool {
    setting
        .own
        .as_ref()
        .is_some_and(|own| own.value.is_some() || own.set == Some(true) || own.lock.is_some())
}
/// Whether the setting can be locked for whoever stands below.
fn locks(setting: &Setting) -> bool {
    setting.module == "localization"
        || setting
            .scopes
            .iter()
            .any(|scope| scope == "group" || scope == "department")
}

fn lock_of(given: &Given) -> Option<String> {
    given
        .yes("lock")
        .then(|| given.text("reason"))
        .filter(|reason| !reason.is_empty())
}

/// Opens the dialog that changes a setting. It says whom the change reaches.
pub fn change(setting: &Setting, scope: &Scope, then: Then, window: &mut Window, cx: &mut App) {
    let locks = locks(setting);
    let reaches = match scope {
        Scope::Organization => cx.text_with(
            "admin.settings.reaches.organization",
            &[("name", Known::organization_name(cx).to_string().into())],
        ),
        Scope::Deployment => cx.text("admin.settings.reaches.deployment"),
        Scope::Department(id) => cx.text_with(
            "admin.settings.reaches.department",
            &[("name", Known::department(id, cx).to_string().into())],
        ),
        Scope::Group(id) => cx.text_with(
            "admin.settings.reaches.group",
            &[("name", Known::group(id, cx).to_string().into())],
        ),
    };
    let own_lock = setting.own.as_ref().and_then(|own| own.lock.clone());
    let shared = Rc::new(setting.clone());
    let (scope, organization) = (scope.clone(), Known::organization(cx));
    let form = Form::new(window, cx, |form| {
        form.note_of(description(&shared, form.app()));
        field(&shared, form);
        if locks && shared.key != "localization.allowedUiLocales" {
            form.yes("lock", "admin.lockSetting", own_lock.is_some())
                .line(
                    "reason",
                    "admin.settingLockReason",
                    own_lock.as_deref().unwrap_or_default(),
                )
                .help("admin.lockReasonHelp")
                .needed()
                .when("lock", &["true"]);
        }
        if locks && shared.r#type != "secret" {
            let (setting, scope, organization) =
                (shared.as_ref().clone(), scope.clone(), organization.clone());
            let said = shared.clone();
            form.check(
                "preview",
                "admin.previewGroupPolicy",
                move |api, given| preview(api, &setting, &scope, organization.clone(), given),
                move |answer, cx| consequences(&said, answer, cx),
            );
        }
        form.note_of(reaches);
    });
    let ask = Ask::new(label(setting, cx), cx.text("admin.save")).width(520.);
    let (sent, restarts) = (setting.clone(), setting.effect == "restart");
    form::ask(
        ask,
        form,
        move |api, given| {
            let value = taken(&sent.r#type, sent.repeat_interval.is_some(), given);
            // A secret that is left empty stays as it is.
            if sent.r#type == "secret" && value.is_none() {
                return Ok(());
            }
            let place = target(&scope);
            api.call::<SettingChange>(&SettingChangeInput {
                key: sent.key.clone(),
                deployment: place.deployment,
                department_id: place.department,
                group_id: place.group,
                value,
                lock: locks.then(|| lock_of(given)),
                expected_version: version(&sent),
                expected_workspace: organization.clone(),
            })
            .map(|_| ())
        },
        move |(), window, cx| {
            let said = if restarts {
                "admin.pending"
            } else {
                "ui.saved"
            };
            toast(cx.text(said), window, cx);
            then(window, cx);
        },
        window,
        cx,
    );
}

fn preview(
    api: &Api,
    setting: &Setting,
    scope: &Scope,
    organization: Option<String>,
    given: &Given,
) -> Answer<ows_api::admin::SettingPreviewOutput> {
    let place = target(scope);
    api.call::<SettingPreview>(&SettingPreviewInput {
        key: setting.key.clone(),
        deployment: place.deployment,
        department_id: place.department,
        group_id: place.group,
        value: taken(&setting.r#type, setting.repeat_interval.is_some(), given),
        lock: Some(lock_of(given)),
        expected_version: version(setting),
        expected_workspace: organization,
        include_impact: Some(true),
    })
}
/// What a change would do: the value in effect after it, and how many people it reaches.
fn consequences(
    setting: &Setting,
    answer: ows_api::admin::SettingPreviewOutput,
    cx: &App,
) -> SharedString {
    let value = shown(setting, answer.value.as_ref(), false, cx);
    let mut said = cx
        .text_with("admin.previewValue", &[("value", value.to_string().into())])
        .to_string();
    if let Some(impact) = answer.impact {
        let count = |name: &str| impact[name].as_i64().unwrap_or_default();
        said.push('\n');
        said += &cx.text_with(
            "admin.policyImpact",
            &[
                ("changed", count("changed").into()),
                ("count", count("evaluated").into()),
            ],
        );
        for one in impact["sample"].as_array().into_iter().flatten() {
            said.push('\n');
            said += one["name"].as_str().unwrap_or_default();
        }
    }
    said.into()
}

/// A setting of the organization as it is now, for a page with a form of its own for it.
pub fn find(key: &str, cx: &App) -> Option<Setting> {
    let settings = Known::of(cx).settings.ready()?;
    settings.iter().find(|setting| setting.key == key).cloned()
}
/// Sets it for the whole organization.
pub fn set(api: &Api, setting: &Setting, value: Value) -> Answer<()> {
    api.call::<SettingChange>(&SettingChangeInput {
        key: setting.key.clone(),
        value: Some(value),
        expected_version: version(setting),
        ..Default::default()
    })
    .map(|_| ())
}

/// The same for a value that is given up, so that the layer above applies again.
pub fn unset(api: &Api, setting: &Setting) -> Answer<()> {
    api.call::<SettingChange>(&SettingChangeInput {
        key: setting.key.clone(),
        expected_version: version(setting),
        ..Default::default()
    })
    .map(|_| ())
}

/// Gives up what is set here: the value of the layer above applies again.
pub fn inherit(setting: &Setting, scope: &Scope, then: Then, window: &mut Window, cx: &mut App) {
    let locked = setting.own.as_ref().is_some_and(|own| own.lock.is_some());
    let place = target(scope);
    let input = SettingChangeInput {
        key: setting.key.clone(),
        deployment: place.deployment,
        department_id: place.department,
        group_id: place.group,
        value: None,
        lock: locked.then_some(None),
        expected_version: version(setting),
        expected_workspace: Known::organization(cx),
    };
    ask_api(
        window,
        cx,
        move |api| api.call::<SettingChange>(&input),
        move |_, window, cx| {
            toast(cx.text("ui.saved"), window, cx);
            then(window, cx);
        },
    );
}

/// Asks the workspace from a place that is no view, and says what went wrong.
pub fn ask_api<T: Send + 'static>(
    window: &mut Window,
    cx: &mut App,
    work: impl FnOnce(&Api) -> Answer<T> + Send + 'static,
    then: impl FnOnce(T, &mut Window, &mut App) + 'static,
) {
    let api = ows_ui::Workspace::of(cx).api.clone();
    let answer = work::aside(move || work(&api));
    window
        .spawn(cx, async move |cx| {
            let answer = answer.await;
            let _ = cx.update(|window, cx| match answer {
                Ok(Ok(answer)) => then(answer, window, cx),
                Ok(Err(error)) => toast_problem(&error, window, cx),
                Err(_) => toast(cx.text("ui.error.other"), window, cx),
            });
        })
        .detach();
}

/// Who set a value, or locked it, in words. The layers are the server's own.
pub fn layer(name: &str, cx: &App) -> SharedString {
    cx.text(&format!("admin.layer.{name}"))
}

/// Says why a setting has the value it has: every layer, from the one that decides.
pub fn explain(setting: &Setting, scope: &Scope, window: &mut Window, cx: &mut App) {
    let place = target(scope);
    let input = ContextExplainSettingInput {
        key: setting.key.clone(),
        department_id: place.department,
        group_id: place.group,
        ..Default::default()
    };
    let setting = Rc::new(setting.clone());
    ask_api(
        window,
        cx,
        move |api| api.call::<ContextExplainSetting>(&input),
        move |answer, window, cx| {
            let answer = Rc::new(answer);
            let title = cx.text("admin.aiops.explainHeading");
            tell(
                title,
                560.,
                move |_, cx| {
                    let source = layer(&answer.effective_source, cx);
                    let locked = answer.locked.then(|| {
                        let by = answer
                            .lock_layer
                            .as_ref()
                            .unwrap_or(&answer.effective_source);
                        let none = cx.text("admin.aiops.noReason").to_string();
                        let reason = answer.lock_reason.clone().unwrap_or(none);
                        let given = [
                            ("layer", layer(by, cx).to_string().into()),
                            ("reason", reason.into()),
                        ];
                        let said = cx.text_with("admin.aiops.explainLocked", &given);
                        note("lock", said, Tone::Look, cx)
                    });
                    let layers = answer
                        .layers
                        .iter()
                        .map(|one| {
                            let set = one.set == Some(true);
                            let value = shown(&setting, one.value.as_ref(), set, cx);
                            (layer(&one.layer, cx), value)
                        })
                        .collect();
                    column()
                        .gap(gpui::px(12.))
                        .child(cx.text_with(
                            "admin.aiops.explainSource",
                            &[("source", source.to_string().into())],
                        ))
                        .children(locked)
                        .child(quiet(answer.reason.clone(), cx))
                        .child(facts(layers, cx))
                        .into_any_element()
                },
                window,
                cx,
            );
        },
    );
}

/// The changes made here, the last one first.
pub fn history(setting: &Setting, scope: &Scope, window: &mut Window, cx: &mut App) {
    let place = target(scope);
    let input = SettingHistoryInput {
        key: setting.key.clone(),
        deployment: place.deployment,
        department_id: place.department,
        group_id: place.group,
    };
    let setting = Rc::new(setting.clone());
    ask_api(
        window,
        cx,
        move |api| api.call::<SettingHistory>(&input),
        move |changes, window, cx| {
            let changes = Rc::new(changes);
            tell(
                cx.text("admin.groupHistory"),
                520.,
                move |_, cx| {
                    if changes.is_empty() {
                        return quiet(cx.text("admin.noGroupHistory"), cx).into_any_element();
                    }
                    let clock = &ows_ui::Workspace::of(cx).clock;
                    let rows: Parts = changes
                        .iter()
                        .map(|change| {
                            let value = match &change.value {
                                None if change.set != Some(true) => cx.text("admin.inherit"),
                                value => shown(&setting, value.as_ref(), true, cx),
                            };
                            let version = cx.text_with(
                                "admin.settingVersion",
                                &[("version", change.version.into())],
                            );
                            let when = change.changed_at.map(|at| clock.long(at as i64));
                            let under = [
                                version.to_string(),
                                when.unwrap_or_default(),
                                change.lock.clone().unwrap_or_default(),
                            ];
                            let under: Vec<_> =
                                under.into_iter().filter(|word| !word.is_empty()).collect();
                            ows_ui::cards::line(
                                None,
                                value,
                                [under.join(" \u{b7} ").into()],
                                vec![],
                                cx,
                            )
                            .into_any_element()
                        })
                        .collect();
                    lines(rows, cx).into_any_element()
                },
                window,
                cx,
            );
        },
    );
}
