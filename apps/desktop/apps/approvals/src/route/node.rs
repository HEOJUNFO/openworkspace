//! One step of a route and its branches, as lines of the tree.

use super::blank_condition;
use crate::{
    designer::{Designer, Kind, step},
    edit::{self, fresh, list, renew, text},
    outline::{condition_words, target_words},
};
use gpui::{Context, Div, FontWeight, SharedString, Window, div, prelude::*, px};
use gpui_component::{
    Disableable, Selectable, Sizable,
    button::{Button, ButtonVariants},
};
use ows_ui::{
    Named, Paints, Words,
    parts::{chip, column, field, icon_button, quiet, row, symbol},
};
use serde_json::json;

impl Designer {
    pub(super) fn draw_node(
        &mut self,
        path: &str,
        at: usize,
        count: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let paint = cx.paint();
        let place = format!("{path}/{at}");
        let node = self.design.pointer(&place).cloned().unwrap_or_default();
        let id = text(&node, "/id").to_owned();
        let is_branch = text(&node, "/kind") == "branch";
        let label = match text(&node, "/label") {
            "" => cx.text("approvals.designer.branchTitle").to_string(),
            label => crate::starters::say(&self.slug, &format!("node.{id}"), label, cx),
        };
        let open = self.open.as_ref() == Some(&id);
        let words = if is_branch {
            cx.text("approvals.author.firstMatch")
        } else {
            target_words(&node["target"], &self.names(cx), cx)
        };
        let several = matches!(
            text(&node, "/target/kind"),
            "users" | "department_heads" | "group" | "role"
        );
        let mode = several.then(|| {
            let mode = if text(&node, "/mode") == "all" {
                "approvals.mode.all"
            } else {
                "approvals.mode.any_one"
            };
            chip(
                cx.text(mode),
                paint.surface_container_high,
                paint.on_surface_variant,
            )
        });
        let moved = |icon: &'static str, word: &str, to: Option<usize>, cx: &mut Context<Self>| {
            let list = path.to_owned();
            icon_button(
                SharedString::from(format!("{icon} {id}")),
                icon,
                cx.text(word),
            )
            .small()
            .disabled(to.is_none())
            .on_click(cx.listener(move |this, _, _, cx| {
                if let Some(to) = to {
                    this.change(cx, |design| edit::list_mut(design, &list).swap(at, to));
                }
            }))
        };
        let up = moved(
            "arrow_upward",
            "approvals.routing.up",
            at.checked_sub(1),
            cx,
        )
        .named(format!("up {label}"));
        let down = moved(
            "arrow_downward",
            "approvals.routing.down",
            Some(at + 1).filter(|to| *to < count),
            cx,
        )
        .named(format!("down {label}"));
        let (from, twin) = (path.to_owned(), node.clone());
        let copy = icon_button(
            SharedString::from(format!("copy {id}")),
            "content_copy",
            cx.text("approvals.author.copy"),
        )
        .small()
        .on_click(cx.listener(move |this, _, _, cx| {
            let mut twin = twin.clone();
            renew(&mut twin);
            this.insert(&from, at + 1, twin, cx);
        }))
        .named(format!("copy {label}"));
        let from = path.to_owned();
        let remove = icon_button(
            SharedString::from(format!("remove {id}")),
            "delete",
            cx.text("approvals.action.remove"),
        )
        .small()
        .on_click(cx.listener(move |this, _, _, cx| {
            this.change(cx, |design| drop(edit::list_mut(design, &from).remove(at)))
        }))
        .named(format!("remove {label}"));
        let toggle = {
            let id = id.clone();
            icon_button(
                SharedString::from(format!("open {id}")),
                "edit",
                cx.text("approvals.action.edit"),
            )
            .small()
            .selected(open)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.open = if this.open.as_ref() == Some(&id) {
                    None
                } else {
                    Some(id.clone())
                };
                cx.notify();
            }))
        };
        let head = row()
            .gap(px(10.))
            .child(symbol(if is_branch { "account_tree" } else { "person" }).size(px(18.)))
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .truncate()
                            .font_weight(FontWeight::MEDIUM)
                            .child(format!("{}. {label}", at + 1)),
                    )
                    .child(quiet(words, cx)),
            )
            .children(mode)
            .child(toggle.named(format!("edit {label}")))
            .child(up)
            .child(down)
            .child(copy)
            .child(remove);
        let name = open.then(|| {
            let line = self.line(&format!("{place}/label"), Kind::Text, "", window, cx);
            field(cx.text("approvals.detail.stepLabel"), line, cx)
        });
        let settings = (open && !is_branch).then(|| self.draw_target(&place, window, cx));
        let branches = is_branch.then(|| self.draw_branches(&place, open, window, cx));
        column()
            .gap(px(12.))
            .p(px(12.))
            .rounded(px(8.))
            .border_1()
            .border_color(if open {
                paint.primary
            } else {
                paint.outline_variant
            })
            .bg(paint.surface)
            .child(head)
            .children(name)
            .children(settings)
            .children(branches)
    }

    fn draw_branches(
        &mut self,
        place: &str,
        open: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let paint = cx.paint();
        let count = list(&self.design, &format!("{place}/branches")).len();
        let lane = || {
            column()
                .gap(px(8.))
                .pl(px(14.))
                .border_l_2()
                .border_color(paint.outline_variant)
        };
        let lanes = (0..count).map(|at| {
            let all = format!("{place}/branches");
            let when = format!("{all}/{at}/when");
            let acts = open.then(|| {
                let swap =
                    |icon: &'static str, word: &str, to: Option<usize>, cx: &mut Context<Self>| {
                        let all = all.clone();
                        icon_button(
                            SharedString::from(format!("{icon} {all} {at}")),
                            icon,
                            cx.text(word),
                        )
                        .small()
                        .disabled(to.is_none())
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Some(to) = to {
                                this.change(cx, |design| edit::list_mut(design, &all).swap(at, to));
                            }
                        }))
                    };
                let gone = all.clone();
                row()
                    .gap(px(4.))
                    .child(swap(
                        "arrow_upward",
                        "approvals.routing.up",
                        at.checked_sub(1),
                        cx,
                    ))
                    .child(swap(
                        "arrow_downward",
                        "approvals.routing.down",
                        Some(at + 1).filter(|to| *to < count),
                        cx,
                    ))
                    .child(
                        icon_button(
                            SharedString::from(format!("remove {all} {at}")),
                            "delete",
                            cx.text("approvals.action.remove"),
                        )
                        .small()
                        .disabled(count < 2)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.change(cx, |design| {
                                drop(edit::list_mut(design, &gone).remove(at))
                            });
                        })),
                    )
            });
            let condition = if open {
                self.draw_condition(&when, window, cx)
            } else {
                let words = condition_words(
                    &self.design.pointer(&when).cloned().unwrap_or_default(),
                    self.fields(),
                    cx,
                );
                div().text_color(paint.primary).child(words)
            };
            let steps = self.draw_route(&format!("{all}/{at}/steps"), window, cx);
            lane()
                .child(
                    row()
                        .items_start()
                        .gap(px(8.))
                        .child(div().flex_1().min_w_0().child(condition))
                        .children(acts),
                )
                .child(quiet(cx.text("approvals.routing.then"), cx))
                .child(steps)
        });
        let lanes: Vec<_> = lanes.collect();
        let more = open.then(|| {
            let all = format!("{place}/branches");
            row().child(
                Button::new(SharedString::from(format!("another {place}")))
                    .ghost()
                    .small()
                    .icon(symbol("add"))
                    .label(cx.text("approvals.routing.another"))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let field = this.fields().first().map(|field| text(field, "/id").to_owned()).unwrap_or_default();
                        let label = cx.text("approvals.draft.branch");
                        let one = step(cx.text("approvals.draft.step"), "any_one", json!({ "kind": "manager", "level": 1 }));
                        let branch = json!({ "id": fresh(), "label": label.as_ref(), "when": blank_condition(&field), "steps": [one] });
                        this.change(cx, |design| edit::list_mut(design, &all).push(branch));
                    }))
                    .named(format!("another {place}")),
            )
        });
        let rest = format!("{place}/defaultSteps");
        let none = list(&self.design, &rest)
            .is_empty()
            .then(|| quiet(cx.text("approvals.routing.skip"), cx));
        let rest = self.draw_route(&rest, window, cx);
        column()
            .gap(px(14.))
            .children(open.then(|| quiet(cx.text("approvals.author.help.branch"), cx)))
            .children(lanes)
            .children(more)
            .child(
                lane()
                    .child(
                        div()
                            .font_weight(FontWeight::MEDIUM)
                            .child(cx.text("approvals.routing.otherwise")),
                    )
                    .children(none)
                    .child(rest),
            )
    }
}
