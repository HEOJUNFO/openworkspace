//! What a list shows: its head, its sums, its lines and what was chosen of them.

use super::{Inbox, stages, state_chip};
use crate::{decide, model::HubItem};
use gpui::{AnyElement, App, Context, Div, FontWeight, Role, SharedString, div, prelude::*, px};
use gpui_component::{
    Disableable, Selectable, Sizable,
    button::{Button, ButtonVariants},
    checkbox::Checkbox,
};
use ows_ui::{
    Loaded, Named, Paints, When, Words,
    formatted::unformatted,
    money::money,
    parts::{
        Pressed, column, empty, failed, heading, icon_button, main_head, quiet, row, symbol,
        waiting_rows,
    },
    people::person,
};
use std::collections::BTreeSet;

impl Inbox {
    pub(super) fn draw_head(&self, cx: &mut Context<Self>) -> Div {
        let title = if self.records {
            cx.text("approvals.records")
        } else {
            cx.text(&format!("approvals.view.{}", self.view))
        };
        let count = self.filter.update(cx, |filter, cx| filter.count(cx));
        let label = if count > 0 {
            cx.text_with("approvals.filter.count", &[("count", count.into())])
        } else {
            cx.text("approvals.filter.toggle")
        };
        let choosing = self.chosen.is_some();
        let joins = self.items().iter().any(decide::joins);
        main_head(cx)
            .child(div().flex_1().min_w_0().child(heading(title)))
            .children((joins || choosing).then(|| {
                icon_button(
                    "choose-several",
                    "checklist",
                    cx.text("approvals.batch.choose"),
                )
                .selected(choosing)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.chosen = if this.chosen.is_some() {
                        None
                    } else {
                        Some(BTreeSet::new())
                    };
                    cx.notify();
                }))
                .named("choose-several")
            }))
            .child(
                icon_button("filters", "filter_list", label)
                    .selected(self.narrowing || count > 0)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.narrowing = !this.narrowing;
                        cx.notify();
                    }))
                    .named("filters"),
            )
    }

    /// How many of each there are on this page, and how long they took.
    pub(super) fn draw_sums(&self, cx: &App) -> Option<Div> {
        let items = self.items();
        if items.is_empty() {
            return None;
        }
        let now = cx.clock().now().timestamp().as_millisecond();
        let pending = items.iter().filter(|item| item.status == "pending").count();
        let overdue =
            |item: &&HubItem| item.status == "pending" && item.due_at.is_some_and(|due| due < now);
        let overdue = items.iter().filter(overdue).count();
        let took: Vec<_> = items
            .iter()
            .filter_map(|item| Some(item.completed_at? - item.created_at))
            .collect();
        let given = [
            ("count", items.len().into()),
            ("pending", pending.into()),
            ("overdue", overdue.into()),
            ("resolved", took.len().into()),
        ];
        let average = (!took.is_empty()).then(|| {
            let minutes = took.iter().sum::<i64>() / took.len() as i64 / 60_000;
            quiet(
                cx.text_with("approvals.batch.time", &[("minutes", minutes.into())]),
                cx,
            )
        });
        let records = self
            .records
            .then(|| quiet(cx.text("approvals.recordsHint"), cx));
        Some(
            column()
                .flex_none()
                .gap(px(2.))
                .px(px(16.))
                .py(px(8.))
                .child(quiet(cx.text_with("approvals.batch.counts", &given), cx))
                .children(average)
                .children(records),
        )
    }

    pub(super) fn draw_pages(&self, cx: &mut Context<Self>) -> Option<Div> {
        if self.page == 0 && !self.more {
            return None;
        }
        let turn =
            |id: &'static str, icon, label: &str, by: i64, on: bool, cx: &mut Context<Self>| {
                icon_button(id, icon, cx.text(label))
                    .disabled(!on)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.page += by;
                        this.renew(cx);
                    }))
                    .named(id)
            };
        let number = cx.text_with("approvals.page.number", &[("page", (self.page + 1).into())]);
        Some(
            row()
                .flex_none()
                .justify_center()
                .gap(px(8.))
                .py(px(6.))
                .child(turn(
                    "page-before",
                    "chevron_left",
                    "approvals.page.previous",
                    -1,
                    self.page > 0,
                    cx,
                ))
                .child(quiet(number, cx))
                .child(turn(
                    "page-after",
                    "chevron_right",
                    "approvals.page.next",
                    1,
                    self.more,
                    cx,
                )),
        )
    }

    fn draw_line(&self, item: &HubItem, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let narrow = self.open.is_some();
        let open = self.open.as_deref() == Some(&item.id);
        let line = row()
            .id(SharedString::from(format!("{} {}", item.kind, item.id)))
            .role(Role::Button)
            .aria_label(item.title.clone())
            .relative()
            .items_start()
            .flex_none()
            .gap(px(10.))
            .px(px(16.))
            .py(px(10.))
            .border_b_1()
            .border_color(paint.outline_variant)
            .when(open, |line| {
                line.bg(paint.primary_container)
                    .text_color(paint.on_primary_container)
            });
        if let Some(progress) = &item.progress_only {
            return line
                .child(symbol("lock").size(px(18.)))
                .child(
                    column()
                        .flex_1()
                        .min_w_0()
                        .gap(px(4.))
                        .child(div().truncate().child(item.title.clone()))
                        .child(stages(progress, cx))
                        .child(quiet(cx.text("approvals.progress.private"), cx)),
                )
                .named(format!("private {}", item.title))
                .into_any_element();
        }
        let ink = if open {
            paint.on_primary_container
        } else {
            paint.on_surface_variant
        };
        let mut words = vec![item.requester.name.clone()];
        words.extend(item.template_name.clone());
        words.extend(
            item.current_step_label
                .clone()
                .filter(|_| item.status == "pending"),
        );
        if item.kind != "template" {
            words.push(
                cx.text(&format!("approvals.subject.{}", item.kind))
                    .to_string(),
            );
        }
        if let Some(version) = item.file_version_number {
            words.push(
                cx.text_with("approvals.fileVersion", &[("version", version.into())])
                    .to_string(),
            );
        }
        words.extend(
            item.classification
                .as_ref()
                .map(|one| one.name.clone())
                .filter(|_| !narrow),
        );
        let now = cx.clock().now().timestamp().as_millisecond();
        let due = item.due_at.filter(|_| item.status == "pending").map(|due| {
            let text = cx.text_with(
                "approvals.due",
                &[("date", cx.clock().long(due).as_str().into())],
            );
            let late = due < now;
            div()
                .text_size(px(12.))
                .text_color(if late { paint.error } else { ink })
                .child(text)
        });
        let sum = item.amount.map(|sum| {
            div()
                .font_weight(FontWeight::MEDIUM)
                .child(money(sum, item.currency.as_deref(), cx))
        });
        let summary = item
            .summary
            .as_deref()
            .map(unformatted)
            .filter(|text| !narrow && !text.is_empty() && item.template_name.is_none());
        let joins = self.chosen.as_ref().map(|chosen| {
            let (id, on) = (item.id.clone(), chosen.contains(&item.id));
            div()
                .relative()
                .when(!decide::joins(item), |tick| tick.invisible())
                .child(Checkbox::new("choose").checked(on))
                .id("tick")
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.toggle(&id, cx);
                }))
                .named(format!("choose {}", item.title))
        });
        let decides = (item.can_decide && !narrow && self.chosen.is_none()).then(|| {
            let button = |approve: bool, cx: &mut Context<Self>| {
                let (id, word) = if approve {
                    ("approve", "approvals.action.approve")
                } else {
                    ("decline", "approvals.action.decline")
                };
                let item = item.clone();
                let name = format!("{id} {}", item.title);
                Button::new(id)
                    .outline()
                    .small()
                    .disabled(self.busy)
                    .label(cx.text(word))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        cx.stop_propagation();
                        this.ask_decision(item.clone(), approve, window, cx);
                    }))
                    .named(name)
            };
            row()
                .flex_none()
                .gap(px(6.))
                .child(button(false, cx))
                .child(button(true, cx))
        });
        let opened = item.clone();
        line.pressed(paint.focus_ring)
            .when(!open, |line| {
                line.hover(|line| line.bg(paint.surface_container))
            })
            .children(joins)
            .child(person(
                &item.requester.id,
                item.requester.name.clone(),
                None,
                32.,
                cx,
            ))
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .gap(px(3.))
                    .child(
                        row()
                            .gap(px(8.))
                            .child(
                                div()
                                    .min_w_0()
                                    .flex_1()
                                    .truncate()
                                    .font_weight(FontWeight::BOLD)
                                    .child(item.title.clone()),
                            )
                            .child(
                                div()
                                    .flex_none()
                                    .text_size(px(12.))
                                    .text_color(ink)
                                    .child(cx.short(item.updated_at)),
                            ),
                    )
                    .child(
                        div()
                            .truncate()
                            .text_size(px(12.))
                            .text_color(ink)
                            .child(words.join(" \u{b7} ")),
                    )
                    .children(summary.map(|text| {
                        div()
                            .truncate()
                            .text_size(px(12.))
                            .text_color(ink)
                            .child(text)
                    }))
                    .child(
                        row()
                            .flex_wrap()
                            .gap(px(8.))
                            .child(state_chip(&item.status, cx))
                            .children(sum)
                            .children(due),
                    ),
            )
            .children(decides)
            .on_click(cx.listener(move |this, _, window, cx| {
                if this.chosen.is_some() && decide::joins(&opened) {
                    return this.toggle(&opened.id.clone(), cx);
                }
                window.focus(&this.focus, cx);
                this.open_item(&opened, window, cx);
            }))
            .named(format!("request {}", item.title))
            .into_any_element()
    }
}

impl Inbox {
    pub(super) fn draw_list(&self, cx: &mut Context<Self>) -> AnyElement {
        match &self.items {
            Loaded::Waiting => waiting_rows(8).into_any_element(),
            Loaded::Failed(error) => {
                let again = cx.listener(|this, _, _, cx| this.renew(cx));
                failed(error, again, cx).into_any_element()
            }
            Loaded::Ready(items) if items.is_empty() => {
                let lead = cx.text("approvals.empty.body");
                empty("approval", cx.text("approvals.empty.title"), Some(lead), cx)
                    .into_any_element()
            }
            Loaded::Ready(items) => {
                let lines: Vec<_> = items.iter().map(|item| self.draw_line(item, cx)).collect();
                let list = column()
                    .id("requests")
                    .size_full()
                    .track_scroll(&self.scroll)
                    .overflow_y_scroll()
                    .children(lines);
                div()
                    .relative()
                    .size_full()
                    .child(list)
                    .named("requests")
                    .into_any_element()
            }
        }
    }

    pub(super) fn draw_chosen(&self, cx: &mut Context<Self>) -> Option<Div> {
        let count = self.chosen.as_ref()?.len();
        let approve = cx.text_with("approvals.batch.approve", &[("count", count.into())]);
        Some(
            row()
                .flex_none()
                .gap(px(8.))
                .px(px(16.))
                .py(px(10.))
                .border_t_1()
                .border_color(cx.paint().outline_variant)
                .child(
                    Button::new("approve-chosen")
                        .outline()
                        .label(approve)
                        .loading(self.busy)
                        .disabled(count == 0 || self.busy)
                        .on_click(cx.listener(|this, _, window, cx| this.ask_batch(window, cx)))
                        .named("approve-chosen"),
                )
                .child(
                    Button::new("stop-choosing")
                        .ghost()
                        .label(cx.text("approvals.action.cancel"))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.chosen = None;
                            cx.notify();
                        }))
                        .named("stop-choosing"),
                ),
        )
    }
}
