//! The categories requests are sorted by, for whoever keeps them: their names and icons, their order, and what happens
//! to one that is not wanted any more.

use crate::{
    about::About,
    chooser::category_symbol,
    model::{Category, CategoryChange},
};
use gpui::{
    AnyElement, AppContext, Context, Div, Entity, FontWeight, IntoElement, Render, SharedString,
    Subscription, Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, Selectable, Sizable,
    button::{Button, ButtonVariants},
    input::{Input, InputState},
    scroll::ScrollableElement,
};
use ows_api::approvals as api;
use ows_ui::{
    Calls, Loaded, Named, Paints, Words,
    parts::{
        Ask, column, confirm, failed, field, heading, icon_button, main_head, quiet, row, symbol,
        toast, toast_problem, waiting_rows,
    },
    pick::choice_button,
};

const ICONS: [&str; 10] = [
    "folder", "people", "money", "cart", "office", "shield", "travel", "project", "key", "tag",
];

pub struct Categories {
    about: Entity<About>,
    busy: bool,
    _heard: Subscription,
}

/// What is asked for while a category is made or changed.
struct Fields {
    name: Entity<InputState>,
    icon: &'static str,
}
impl Render for Fields {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let icons = ICONS.map(|icon| {
            icon_button(
                icon,
                category_symbol(icon),
                cx.text(&format!("approvals.icon.{icon}")),
            )
            .outline()
            .selected(self.icon == icon)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.icon = icon;
                cx.notify();
            }))
            .named(format!("icon {icon}"))
        });
        let name = div()
            .relative()
            .child(Input::new(&self.name))
            .named("category-name");
        column()
            .gap(px(14.))
            .child(field(cx.text("approvals.catalog.name"), name, cx))
            .child(field(
                cx.text("approvals.catalog.icon"),
                row().flex_wrap().gap(px(6.)).children(icons),
                cx,
            ))
    }
}

/// Where the requests of a merged category go.
struct Target {
    choices: Vec<(String, SharedString)>,
    chosen: String,
}
impl Render for Target {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        let button = choice_button(
            "merge-into",
            &self.chosen,
            self.choices.clone(),
            move |chosen, _, cx| {
                this.update(cx, |this, cx| {
                    this.chosen = chosen;
                    cx.notify();
                });
            },
        );
        field(cx.text("approvals.catalog.target"), row().child(button), cx)
    }
}

impl Categories {
    pub fn new(about: Entity<About>, cx: &mut Context<Self>) -> Self {
        let heard = cx.observe(&about, |_, _, cx| cx.notify());
        Self {
            about,
            busy: false,
            _heard: heard,
        }
    }

    fn change(
        &mut self,
        input: api::CategoryChangeInput,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let revision = self
            .about
            .read(cx)
            .catalog
            .ready()
            .map(|catalog| catalog.revision);
        let input = api::CategoryChangeInput {
            revision: revision.unwrap_or_default(),
            ..input
        };
        let moves = matches!(input.action.as_str(), "up" | "down");
        self.busy = true;
        cx.notify();
        cx.call_in::<CategoryChange>(window, input, move |this, answer, window, cx| {
            this.busy = false;
            match answer {
                Ok(catalog) => {
                    this.about.update(cx, |about, cx| {
                        about.catalog = Loaded::Ready(catalog);
                        cx.notify();
                    });
                    if !moves {
                        toast(cx.text("approvals.catalog.saved"), window, cx);
                    }
                }
                Err(error) => {
                    // Someone else may have changed them meanwhile.
                    toast_problem(&error, window, cx);
                    this.about.update(cx, |about, cx| about.read(cx));
                }
            }
            cx.notify();
        });
    }

    fn write(&mut self, known: Option<&Category>, window: &mut Window, cx: &mut Context<Self>) {
        let icon = known
            .and_then(|known| ICONS.iter().find(|icon| **icon == known.icon))
            .unwrap_or(&"tag");
        let name = known.map(|known| known.name.clone()).unwrap_or_default();
        let fields = cx.new(|cx| Fields {
            name: cx.new(|cx| InputState::new(window, cx).default_value(name)),
            icon,
        });
        fields
            .read(cx)
            .name
            .clone()
            .update(cx, |name, cx| name.focus(window, cx));
        let (view, id) = (cx.entity(), known.map(|known| known.id.clone()));
        let title = if known.is_some() {
            "approvals.catalog.edit"
        } else {
            "approvals.catalog.create"
        };
        let drawn = fields.clone();
        Ask::new(cx.text(title), cx.text("approvals.action.save"))
            .width(460.)
            .open(
                move |_, _| drawn.clone().into_any_element(),
                move |window, cx| {
                    let fields = fields.read(cx);
                    let (name, icon) =
                        (fields.name.read(cx).value().trim().to_owned(), fields.icon);
                    if name.is_empty() {
                        return false;
                    }
                    let action = if id.is_some() { "edit" } else { "create" };
                    let input = api::CategoryChangeInput {
                        id: id.clone(),
                        name: Some(name),
                        icon: Some(icon.into()),
                        action: action.into(),
                        ..Default::default()
                    };
                    view.update(cx, |this, cx| this.change(input, window, cx));
                    true
                },
                window,
                cx,
            );
    }
    fn merge(&mut self, category: &Category, window: &mut Window, cx: &mut Context<Self>) {
        let all = self.about.read(cx).categories();
        let others = all
            .iter()
            .filter(|one| one.enabled && one.id != category.id);
        let mut choices = vec![(String::new(), cx.text("approvals.catalog.choose"))];
        choices.extend(others.map(|one| (one.id.clone(), SharedString::from(&one.name))));
        let target = cx.new(|_| Target {
            choices,
            chosen: String::new(),
        });
        let count = category.template_count.unwrap_or_default();
        let lead = cx.text_with(
            "approvals.catalog.mergeHint",
            &[
                ("name", category.name.as_str().into()),
                ("count", count.into()),
            ],
        );
        let (view, id, drawn) = (cx.entity(), category.id.clone(), target.clone());
        let mut ask = Ask::new(
            cx.text("approvals.catalog.merge"),
            cx.text("approvals.catalog.merge"),
        )
        .width(460.);
        ask.danger = true;
        ask.open(
            move |_, cx| {
                column()
                    .gap(px(14.))
                    .child(div().child(lead.clone()))
                    .child(drawn.clone())
                    .text_color(cx.paint().on_surface)
                    .into_any_element()
            },
            move |window, cx| {
                let chosen = target.read(cx).chosen.clone();
                if chosen.is_empty() {
                    return false;
                }
                let input = api::CategoryChangeInput {
                    id: Some(id.clone()),
                    target: Some(chosen),
                    action: "merge".into(),
                    ..Default::default()
                };
                view.update(cx, |this, cx| this.change(input, window, cx));
                true
            },
            window,
            cx,
        );
    }
    fn switch(&mut self, category: &Category, window: &mut Window, cx: &mut Context<Self>) {
        let (action, title, lead) = if category.enabled {
            (
                "disable",
                "approvals.catalog.disable",
                "approvals.catalog.confirmDisable",
            )
        } else {
            (
                "enable",
                "approvals.catalog.enable",
                "approvals.catalog.confirmEnable",
            )
        };
        let (view, id) = (cx.entity(), category.id.clone());
        confirm(
            cx.text(title),
            cx.text_with(lead, &[("name", category.name.as_str().into())]),
            cx.text(title),
            category.enabled,
            move |window, cx| {
                let input = api::CategoryChangeInput {
                    id: Some(id.clone()),
                    action: action.into(),
                    ..Default::default()
                };
                view.update(cx, |this, cx| this.change(input, window, cx));
            },
            window,
            cx,
        );
    }

    fn draw_category(&self, at: usize, all: &[Category], cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let category = all[at].clone();
        let name = category.name.clone();
        let named = |id: &str| cx.text_with(id, &[("name", name.as_str().into())]);
        let merged = all
            .iter()
            .find(|one| Some(&one.id) == category.merged_into.as_ref());
        let count = category.template_count.unwrap_or_default();
        let state = match merged {
            Some(target) => cx.text_with(
                "approvals.catalog.merged",
                &[("name", target.name.as_str().into())],
            ),
            None if category.enabled => {
                cx.text_with("approvals.catalog.usage", &[("count", count.into())])
            }
            None => cx.text("approvals.catalog.inactive"),
        };
        let (up, down, edit) = (
            named("approvals.catalog.up"),
            named("approvals.catalog.down"),
            named("approvals.catalog.editName"),
        );
        let active = all.iter().filter(|one| one.enabled).count();
        let acts =
            merged.is_none().then(|| {
                let step = |icon: &'static str,
                            label: SharedString,
                            action: &'static str,
                            off: bool,
                            cx: &mut Context<Self>| {
                    let id = category.id.clone();
                    icon_button(
                        SharedString::from(format!("{action} {id}")),
                        icon,
                        label.clone(),
                    )
                    .disabled(self.busy || off)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        let input = api::CategoryChangeInput {
                            id: Some(id.clone()),
                            action: action.into(),
                            ..Default::default()
                        };
                        this.change(input, window, cx);
                    }))
                    .named(format!("{action} {name}"))
                };
                let (first, last) = (at == 0, at + 1 == all.len());
                let (change, merge, switch) =
                    (category.clone(), category.clone(), category.clone());
                let word = if category.enabled {
                    "approvals.catalog.disable"
                } else {
                    "approvals.catalog.enable"
                };
                row()
                    .gap(px(4.))
                    .child(step("arrow_upward", up, "up", first, cx))
                    .child(step("arrow_downward", down, "down", last, cx))
                    .child(
                        icon_button(
                            SharedString::from(format!("edit {}", category.id)),
                            "edit",
                            edit,
                        )
                        .disabled(self.busy)
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.write(Some(&change), window, cx)
                        }))
                        .named(format!("edit {name}")),
                    )
                    .child(
                        Button::new(SharedString::from(format!("merge {}", category.id)))
                            .ghost()
                            .small()
                            .label(cx.text("approvals.catalog.merge"))
                            .disabled(self.busy || (active < 2 && category.enabled) || active == 0)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.merge(&merge, window, cx)
                            }))
                            .named(format!("merge {name}")),
                    )
                    .child(
                        Button::new(SharedString::from(format!("switch {}", category.id)))
                            .ghost()
                            .small()
                            .label(cx.text(word))
                            // One that templates use stays, and so does the last one.
                            .disabled(self.busy || (category.enabled && (count > 0 || active == 1)))
                            .when(category.enabled && count > 0, |button| {
                                button.tooltip(cx.text_with(
                                    "approvals.catalog.inUse",
                                    &[("count", count.into())],
                                ))
                            })
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.switch(&switch, window, cx)
                            }))
                            .named(format!("switch {name}")),
                    )
            });
        let ground = if category.enabled {
            paint.primary_container
        } else {
            paint.surface_container_high
        };
        let ink = if category.enabled {
            paint.on_primary_container
        } else {
            paint.on_surface_variant
        };
        row()
            .gap(px(12.))
            .py(px(10.))
            .border_b_1()
            .border_color(paint.outline_variant)
            .child(
                row()
                    .flex_none()
                    .justify_center()
                    .size(px(36.))
                    .rounded(px(8.))
                    .bg(ground)
                    .text_color(ink)
                    .child(symbol(category_symbol(&category.icon)).size(px(20.))),
            )
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .truncate()
                            .font_weight(FontWeight::MEDIUM)
                            .child(category.name.clone()),
                    )
                    .child(quiet(state, cx)),
            )
            .children(acts)
            .relative()
            .named(format!("category {}", category.name))
    }
}

impl Render for Categories {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body: AnyElement = match &self.about.read(cx).catalog {
            Loaded::Waiting => waiting_rows(6).into_any_element(),
            Loaded::Failed(error) => {
                let again =
                    cx.listener(|this, _, _, cx| this.about.update(cx, |about, cx| about.read(cx)));
                failed(error, again, cx).into_any_element()
            }
            Loaded::Ready(catalog) => {
                let all = catalog.categories.clone();
                let lines: Vec<_> = (0..all.len())
                    .map(|at| self.draw_category(at, &all, cx))
                    .collect();
                column().children(lines).into_any_element()
            }
        };
        let create = Button::new("new-category")
            .primary()
            .icon(symbol("add"))
            .label(cx.text("approvals.catalog.create"))
            .disabled(self.busy)
            .on_click(cx.listener(|this, _, window, cx| this.write(None, window, cx)))
            .named("new-category");
        let page = column()
            .max_w(px(820.))
            .mx_auto()
            .gap(px(12.))
            .p(px(20.))
            .pb(px(88.))
            .child(quiet(cx.text("approvals.catalog.lead"), cx))
            .child(body)
            .child(quiet(cx.text("approvals.catalog.history"), cx));
        column()
            .size_full()
            .child(
                main_head(cx)
                    .child(
                        div()
                            .flex_1()
                            .child(heading(cx.text("approvals.categories"))),
                    )
                    .child(create),
            )
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(div().size_full().overflow_y_scrollbar().child(page))
                    .named("categories-page"),
            )
    }
}
