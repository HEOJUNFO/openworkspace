//! Settings, drawn from what the workspace says of each: what it is called, the kind of its value, who set it, whether
//! it is locked and by whom, and when a change takes effect. The page of every module is this, and pages of their own
//! have the settings that belong to them.

mod edit;
mod member;
mod order;
pub mod value;

pub use edit::{find, set, unset};
pub use member::{member_policies, plain};
pub use value::{label, module_name};

use crate::known::Known;
use edit::{Then, is_set_here};
use gpui::{
    AnyElement, App, AppContext, Context, Entity, FontWeight, IntoElement, Render, SharedString,
    Subscription, Window, div, prelude::*, px,
};
use gpui_component::{
    Sizable,
    button::Button,
    input::{Input, InputState},
    menu::DropdownMenu,
};
use ows_api::admin::{SettingList, SettingListInput, setting_list::Setting};
use ows_ui::{
    Calls, Loaded, Named, Paints, Words,
    cards::lines,
    parts::{Parts, column, failed, icon_button, menu_item, quiet, row, symbol, waiting_rows},
    pick::choice_button,
};
use std::rc::Rc;

/// Whom a list of settings is for.
#[derive(Clone, Debug, PartialEq)]
pub enum Scope {
    Organization,
    Deployment,
    Department(String),
    Group(String),
}
impl Scope {
    fn name(&self) -> &'static str {
        match self {
            Self::Organization => "organization",
            Self::Deployment => "installation",
            Self::Department(_) => "department",
            Self::Group(_) => "group",
        }
    }
}

type Keep = Rc<dyn Fn(&Setting) -> bool>;

pub struct Settings {
    scope: Scope,
    keep: Keep,
    /// What is read here, for a department, a group or the deployment. The organization's are the console's own.
    own: Loaded<Rc<Vec<Setting>>>,
    filter: Entity<InputState>,
    category: String,
    /// Policies of a department or a group begin with what is set there.
    all: bool,
    _heard: Vec<Subscription>,
}

impl Settings {
    /// The settings `keep` lets through.
    pub fn new(
        scope: Scope,
        keep: impl Fn(&Setting) -> bool + 'static,
        window: &mut Window,
        cx: &mut App,
    ) -> Entity<Self> {
        let hint = match scope {
            Scope::Organization | Scope::Deployment => "admin.filterSettings",
            _ => "admin.searchAllPolicies",
        };
        let hint = cx.text(hint);
        let filter = cx.new(|cx| InputState::new(window, cx).placeholder(hint));
        cx.new(|cx| {
            let known = Known::entity(cx);
            let heard = vec![
                cx.observe(&filter, |_, _, cx| cx.notify()),
                cx.observe(&known, |_, _, cx| cx.notify()),
                cx.follow(&[admin!("setting.")], Self::again),
            ];
            let all = matches!(scope, Scope::Organization | Scope::Deployment);
            let mut settings = Self {
                scope,
                keep: Rc::new(keep),
                own: Loaded::Waiting,
                filter,
                category: String::new(),
                all,
                _heard: heard,
            };
            settings.again(cx);
            settings
        })
    }
    /// The settings of a module, but for those that a page shows elsewhere.
    pub fn of_module(
        module: &str,
        without: &'static [&'static str],
        window: &mut Window,
        cx: &mut App,
    ) -> Entity<Self> {
        let module = module.to_owned();
        Self::new(
            Scope::Organization,
            move |setting| {
                belongs(setting, &module) && !without.iter().any(|key| fits(key, &setting.key))
            },
            window,
            cx,
        )
    }
    /// The settings named by their keys. One that ends with a dot names all that begin with it.
    pub fn named(keys: &'static [&'static str], window: &mut Window, cx: &mut App) -> Entity<Self> {
        Self::new(
            Scope::Organization,
            move |setting| keys.iter().any(|key| fits(key, &setting.key)),
            window,
            cx,
        )
    }

    pub fn find(&mut self, words: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.filter.update(cx, |filter, cx| {
            filter.set_value(words.to_owned(), window, cx)
        });
    }

    fn again(&mut self, cx: &mut Context<Self>) {
        let (scope, department_id, group_id) = match &self.scope {
            Scope::Organization => return,
            Scope::Deployment => ("deployment", None, None),
            Scope::Department(id) => ("department", Some(id.clone()), None),
            Scope::Group(id) => ("group", None, Some(id.clone())),
        };
        let input = SettingListInput {
            scope: scope.into(),
            department_id,
            group_id,
        };
        cx.call::<SettingList>(input, |this, answer, _| {
            this.own.take(answer.map(Rc::new));
        });
    }

    fn read<'a>(&'a self, cx: &'a App) -> &'a Loaded<Rc<Vec<Setting>>> {
        match self.scope {
            Scope::Organization => &Known::of(cx).settings,
            _ => &self.own,
        }
    }
    /// How many settings there are here, for a page that leaves the part out where there are none.
    pub fn count(&self, cx: &App) -> usize {
        let settings = self.read(cx).ready();
        settings.map_or(0, |settings| {
            settings
                .iter()
                .filter(|setting| (self.keep)(setting))
                .count()
        })
    }

    fn draw_setting(&self, setting: &Setting, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let effective = &setting.effective;
        let locked = effective.locked.as_ref();
        let locked_by = locked
            .and_then(|lock| lock["by"].as_str())
            .unwrap_or_default();
        let here = locked_by == self.scope.name();
        let scopes = setting.scopes.iter();
        let editable = setting.own.is_some()
            && scopes.clone().any(|scope| scope == self.scope.name())
            && (locked.is_none() || here)
            && setting
                .deployment
                .as_ref()
                .is_none_or(|limit| limit.allowed);
        let value = value::shown(
            setting,
            effective.value.as_ref(),
            effective.set == Some(true),
            cx,
        );
        let mut under = vec![source(setting, cx).to_string()];
        if let Some(lock) = locked {
            let layer = match (
                locked_by,
                lock["departmentId"].as_str(),
                lock["groupId"].as_str(),
            ) {
                ("department", Some(id), _) => Known::department(id, cx),
                ("group", _, Some(id)) => Known::group(id, cx),
                _ => edit::layer(locked_by, cx),
            };
            let reason = lock["reason"].as_str().unwrap_or_default();
            let given = [
                ("layer", layer.to_string().into()),
                ("reason", reason.into()),
            ];
            under.push(cx.text_with("admin.lockedBy", &given).to_string());
        }
        if setting.floor == Some(true) {
            under.push(cx.text("admin.safetyFloor").into());
        } else if setting.narrows == Some(true) {
            under.push(cx.text("admin.narrows").into());
        }
        if effective.pending == Some(true) {
            under.push(cx.text("admin.pending").into());
        }
        if setting.scopes.is_empty() {
            let given = [("variable", setting.variable.clone().into())];
            under.push(cx.text_with("admin.deploymentOnly", &given).into());
        }
        if setting
            .deployment
            .as_ref()
            .is_some_and(|limit| !limit.allowed)
        {
            under.push(cx.text("admin.deploymentSwitchOff").into());
        }

        let then = self.then(cx);
        let (scope, shared) = (self.scope.clone(), Rc::new(setting.clone()));
        let mut back: Parts = vec![];
        if editable {
            let (scope, shared, then) = (scope.clone(), shared.clone(), then.clone());
            back.push(
                Button::new(SharedString::from(format!("change {}", setting.key)))
                    .outline()
                    .small()
                    .label(cx.text("admin.change"))
                    .on_click(move |_, window, cx| {
                        edit::change(&shared, &scope, then.clone(), window, cx);
                    })
                    .named(format!("change {}", setting.key))
                    .into_any_element(),
            );
        }
        let kept = editable && is_set_here(setting);
        let unlocks = setting.own.as_ref().is_some_and(|own| own.lock.is_some());
        let grouped = matches!(self.scope, Scope::Group(_)) && setting.floor != Some(true);
        let explains = self.scope != Scope::Deployment;
        back.push(
            div()
                .relative()
                .named(format!("more {}", setting.key))
                .child(
                    icon_button(
                        SharedString::from(format!("more {}", setting.key)),
                        "more_vert",
                        cx.text("ui.more"),
                    )
                    .small()
                    .dropdown_menu(move |menu, _, cx| {
                        let act = |name: &'static str,
                                   icon: &'static str,
                                   label: &str,
                                   run: fn(&Setting, &Scope, Then, &mut Window, &mut App)| {
                            let (shared, scope, then) =
                                (shared.clone(), scope.clone(), then.clone());
                            menu_item(name, icon, cx.text(label)).on_click(move |_, window, cx| {
                                run(&shared, &scope, then.clone(), window, cx);
                            })
                        };
                        let mut menu = menu;
                        if explains {
                            menu = menu.item(act(
                                "explain",
                                "help",
                                "admin.aiops.explainWhy",
                                |setting, scope, _, window, cx| {
                                    edit::explain(setting, scope, window, cx);
                                },
                            ));
                        }
                        menu = menu.item(act(
                            "history",
                            "history",
                            "admin.groupHistory",
                            |setting, scope, _, window, cx| {
                                edit::history(setting, scope, window, cx);
                            },
                        ));
                        if grouped {
                            menu = menu.item(act(
                                "order",
                                "sort",
                                "admin.exceptionOrder",
                                |setting, _, then, window, cx| {
                                    order::order(setting, then, window, cx);
                                },
                            ));
                        }
                        if kept {
                            let label = if unlocks {
                                "admin.unlockAndInherit"
                            } else {
                                "admin.inherit"
                            };
                            menu = menu.item(act("inherit", "undo", label, edit::inherit));
                        }
                        menu
                    }),
                )
                .into_any_element(),
        );

        let on = effective
            .value
            .as_ref()
            .and_then(serde_json::Value::as_bool);
        row()
            .relative()
            .items_start()
            .w_full()
            .py(px(10.))
            .gap(px(16.))
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .gap(px(2.))
                    .child(
                        div()
                            .font_weight(FontWeight::MEDIUM)
                            .child(label(setting, cx)),
                    )
                    .child(quiet(value::description(setting, cx), cx))
                    .child(
                        row()
                            .items_start()
                            .gap(px(4.))
                            .children(
                                locked
                                    .is_some()
                                    .then(|| symbol("lock").size(px(13.)).mt(px(2.))),
                            )
                            .child(
                                quiet(under.join(" \u{b7} "), cx)
                                    .text_size(px(12.))
                                    .flex_1()
                                    .min_w_0(),
                            ),
                    ),
            )
            .child(
                div()
                    .relative()
                    .w(px(180.))
                    .flex_none()
                    .pt(px(1.))
                    .text_right()
                    .line_clamp(4)
                    .font_weight(FontWeight::MEDIUM)
                    .when(on == Some(false), |value| {
                        value.text_color(paint.on_surface_variant)
                    })
                    .child(value)
                    .named(format!("value {}", setting.key)),
            )
            .child(
                row()
                    .flex_none()
                    .w(px(110.))
                    .justify_end()
                    .gap(px(4.))
                    .children(back),
            )
            .named(format!("setting {}", setting.key))
            .into_any_element()
    }

    /// Reads again after a change, here and in the console.
    fn then(&self, cx: &mut Context<Self>) -> Then {
        let this = cx.weak_entity();
        Rc::new(move |_, cx| {
            let _ = this.update(cx, |this, cx| this.again(cx));
            Known::refresh(cx);
        })
    }
}

/// Whether a key is meant by a name of keys: itself, or a beginning that ends with a dot.
fn fits(name: &str, key: &str) -> bool {
    name == key || name.ends_with('.') && key.starts_with(name)
}
/// The parts of Drive are two modules, that stand on one page.
fn belongs(setting: &Setting, module: &str) -> bool {
    setting.module == module || module == "files" && setting.module == "drive"
}

/// Who set the value in effect.
fn source(setting: &Setting, cx: &App) -> SharedString {
    let effective = &setting.effective;
    match (
        effective.source.as_str(),
        &effective.source_department,
        &effective.source_groups,
    ) {
        ("department", Some(id), _) => cx.text_with(
            "admin.sourceDepartment",
            &[("name", Known::department(id, cx).to_string().into())],
        ),
        ("group", _, Some(groups)) if !groups.is_empty() => {
            let names: Vec<_> = groups
                .iter()
                .map(|id| Known::group(id, cx).to_string())
                .collect();
            let name = names.join(", ");
            match effective.source_group_rank {
                Some(rank) => cx.text_with(
                    "admin.sourceGroupRanked",
                    &[("name", name.into()), ("rank", rank.into())],
                ),
                None => cx.text_with("admin.sourceGroupNamed", &[("name", name.into())]),
            }
        }
        (source, ..) => cx.text(&format!("admin.source.{source}")),
    }
}

/// The parts of a long list of settings, as the page divides them.
fn category(setting: &Setting) -> &'static str {
    let key = setting.key.as_str();
    let one_of = |starts: &[&str]| {
        let rest = key.split_once('.').map_or("", |(_, rest)| rest);
        starts.iter().any(|start| rest.starts_with(start))
    };
    match setting.module.as_str() {
        "workspace" => {
            if one_of(&["database", "data", "s3", "storage", "searchEngine"]) {
                "storage"
            } else if one_of(&[
                "auth",
                "oidc",
                "trusted",
                "embedOrigins",
                "secretKey",
                "mcpAdministration",
            ]) {
                "signIn"
            } else if one_of(&[
                "events",
                "bus",
                "worker",
                "chat",
                "live",
                "gateway",
                "journal",
                "log",
                "metrics",
                "drain",
                "requestLife",
            ]) {
                "runtime"
            } else if one_of(&[
                "mail",
                "nativeMail",
                "ocr",
                "covers",
                "renderPage",
                "modelProxies",
                "feedback",
                "webhooks",
            ]) {
                "services"
            } else {
                "general"
            }
        }
        "files" | "drive" => {
            if key.to_lowercase().contains("shareddrive") {
                "drives"
            } else if one_of(&["max", "newPart"]) {
                "upload"
            } else {
                "creation"
            }
        }
        "office" => {
            if one_of(&["branding.", "template."]) {
                "brand"
            } else if one_of(&["generation."]) {
                "generation"
            } else {
                "review"
            }
        }
        "copilot" => {
            if one_of(&["agentHost", "agentHear", "call", "meeting"]) {
                "meetings"
            } else if one_of(&["agentSpace", "agentOrganizationAgentSpace"]) {
                "spaces"
            } else if one_of(&["agent", "pendingChanges"]) {
                "agent"
            } else {
                "general"
            }
        }
        _ => "",
    }
}
const CATEGORIES: [&str; 15] = [
    "general",
    "storage",
    "signIn",
    "runtime",
    "services",
    "creation",
    "upload",
    "drives",
    "brand",
    "generation",
    "review",
    "agent",
    "meetings",
    "spaces",
    "",
];

impl Render for Settings {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let settings = match self.read(cx) {
            Loaded::Ready(settings) => settings.clone(),
            Loaded::Waiting => return waiting_rows(4).into_any_element(),
            Loaded::Failed(error) => {
                let retry = cx.listener(|this, _, _, cx| {
                    this.own = Loaded::Waiting;
                    this.again(cx);
                    Known::refresh(cx);
                });
                return failed(error, retry, cx).into_any_element();
            }
        };
        let keep = self.keep.clone();
        let mine: Vec<&Setting> = settings.iter().filter(|setting| keep(setting)).collect();
        // A handful is shown whole; of many, a department or a group begins with what is set there.
        let few = mine.len() <= 4;
        let words = self.filter.read(cx).value().trim().to_lowercase();
        let policy = matches!(self.scope, Scope::Department(_) | Scope::Group(_));
        let there: Vec<_> = CATEGORIES
            .into_iter()
            .filter(|name| {
                !name.is_empty() && mine.iter().any(|setting| category(setting) == *name)
            })
            .collect();
        let shown: Vec<&Setting> = mine
            .iter()
            .copied()
            .filter(|setting| {
                if !words.is_empty() {
                    let text = format!(
                        "{} {} {} {}",
                        label(setting, cx),
                        value::description(setting, cx),
                        setting.key,
                        module_name(setting, cx)
                    );
                    return text.to_lowercase().contains(&words);
                }
                (self.all || few || is_set_here(setting))
                    && (self.category.is_empty() || category(setting) == self.category)
            })
            .collect();

        let mut tools: Parts = vec![];
        if !few {
            tools.push(
                div()
                    .relative()
                    .w(px(280.))
                    .child(
                        Input::new(&self.filter)
                            .cleanable(true)
                            .prefix(symbol("search").size(px(16.))),
                    )
                    .named("filter-settings")
                    .into_any_element(),
            );
        }
        if policy && !few {
            let this = cx.entity();
            let here = if matches!(self.scope, Scope::Group(_)) {
                "admin.groupOverrides"
            } else {
                "admin.departmentOverrides"
            };
            let choices = vec![(false, cx.text(here)), (true, cx.text("admin.allPolicies"))];
            let choice = choice_button("policies", &self.all, choices, move |all, _, cx| {
                this.update(cx, |this, cx| {
                    this.all = all;
                    cx.notify();
                });
            });
            tools.push(choice.into_any_element());
        }
        if there.len() > 1 {
            let this = cx.entity();
            let mut choices = vec![(String::new(), cx.text("admin.category.all"))];
            choices.extend(there.iter().map(|name| {
                (
                    (*name).to_owned(),
                    cx.text(&format!("admin.category.{name}")),
                )
            }));
            let choice = choice_button("category", &self.category, choices, move |name, _, cx| {
                this.update(cx, |this, cx| {
                    this.category = name;
                    cx.notify();
                });
            });
            tools.push(choice.into_any_element());
        }
        let count = shown.len();
        let empty = (count == 0).then(|| {
            let text = match (&self.scope, words.is_empty() && !self.all) {
                (Scope::Group(_), true) => "admin.noGroupOverrides",
                (Scope::Department(_), true) => "admin.noDepartmentOverrides",
                _ => "admin.noSettings",
            };
            quiet(cx.text(text), cx).py(px(14.))
        });
        let rows: Parts = shown
            .into_iter()
            .map(|setting| self.draw_setting(setting, cx))
            .collect();
        column()
            .relative()
            .w_full()
            .gap(px(6.))
            .children((!tools.is_empty()).then(|| {
                let count = cx.text_with("admin.settingCount", &[("count", count.into())]);
                row()
                    .flex_wrap()
                    .gap(px(8.))
                    .children(tools)
                    .child(div().flex_1())
                    .child(quiet(count, cx))
            }))
            .children(empty)
            .child(lines(rows, cx))
            .named("settings")
            .into_any_element()
    }
}
