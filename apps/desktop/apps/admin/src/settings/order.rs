//! Which group's exception applies to someone who is in several of them: the first in this order.

use super::edit::{Then, ask_api};
use crate::known::Known;
use gpui::{
    App, AppContext, Context, Entity, IntoElement, Render, SharedString, Window, div, prelude::*,
    px,
};
use gpui_component::Disableable;
use ows_api::admin::{
    SettingExceptionOrderGet, SettingExceptionOrderGetInput, SettingExceptionOrderSet,
    SettingExceptionOrderSetInput, setting_list::Setting,
};
use ows_ui::{
    Named, Words,
    cards::lines,
    parts::{Ask, Parts, column, icon_button, quiet, row, toast},
    pick::choice_button,
};

struct Order {
    groups: Vec<String>,
}
impl Render for Order {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let last = self.groups.len().saturating_sub(1);
        let rows: Parts = self
            .groups
            .iter()
            .enumerate()
            .map(|(at, group)| {
                let button = |id: &'static str, icon: &str, off: bool, text: &str| {
                    icon_button((id, at), icon, cx.text(text)).disabled(off)
                };
                row()
                    .relative()
                    .py(px(6.))
                    .gap(px(8.))
                    .child(quiet(format!("{}", at + 1), cx).w(px(20.)))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .child(Known::group(group, cx)),
                    )
                    .child(
                        button("up", "arrow_upward", at == 0, "admin.exceptionOrderMoveUp")
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.groups.swap(at, at - 1);
                                cx.notify();
                            })),
                    )
                    .child(
                        button(
                            "down",
                            "arrow_downward",
                            at == last,
                            "admin.exceptionOrderMoveDown",
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.groups.swap(at, at + 1);
                            cx.notify();
                        })),
                    )
                    .child(
                        button("out", "close", false, "admin.exceptionOrderRemove").on_click(
                            cx.listener(move |this, _, _, cx| {
                                this.groups.remove(at);
                                cx.notify();
                            }),
                        ),
                    )
                    .into_any_element()
            })
            .collect();
        let mut rest: Vec<(String, SharedString)> =
            vec![(String::new(), cx.text("admin.exceptionOrderAdd"))];
        let known = Known::of(cx).groups.iter();
        rest.extend(
            known
                .filter(|group| !self.groups.contains(&group.value))
                .map(|group| (group.value.clone(), group.name.clone())),
        );
        let order = cx.entity();
        column()
            .gap(px(12.))
            .child(quiet(cx.text("admin.exceptionOrderLead"), cx))
            .children(
                self.groups
                    .is_empty()
                    .then(|| quiet(cx.text("admin.exceptionOrderEmpty"), cx)),
            )
            .child(lines(rows, cx))
            .child(row().child(choice_button(
                "add-group",
                &String::new(),
                rest,
                move |group, _, cx| {
                    order.update(cx, |order, cx| {
                        if !group.is_empty() {
                            order.groups.push(group);
                        }
                        cx.notify();
                    });
                },
            )))
            .named("order")
            .relative()
    }
}

pub fn order(setting: &Setting, then: Then, window: &mut Window, cx: &mut App) {
    let (key, asked) = (setting.key.clone(), setting.key.clone());
    ask_api(
        window,
        cx,
        move |api| {
            api.call::<SettingExceptionOrderGet>(&SettingExceptionOrderGetInput { key: asked })
        },
        move |answer, window, cx| {
            let version = answer.version;
            let groups = answer.group_ids;
            let order: Entity<Order> = cx.new(|_| Order { groups });
            let shown = order.clone();
            Ask::new(cx.text("admin.exceptionOrder"), cx.text("admin.save"))
                .width(520.)
                .open(
                    move |_, _| shown.clone().into_any_element(),
                    move |window, cx| {
                        let input = SettingExceptionOrderSetInput {
                            key: key.clone(),
                            group_ids: order.read(cx).groups.clone(),
                            expected_version: Some(version),
                            expected_workspace: Known::organization(cx),
                        };
                        let then = then.clone();
                        ask_api(
                            window,
                            cx,
                            move |api| api.call::<SettingExceptionOrderSet>(&input),
                            move |_, window, cx| {
                                toast(cx.text("admin.exceptionOrderSaved"), window, cx);
                                then(window, cx);
                            },
                        );
                        true
                    },
                    window,
                    cx,
                );
        },
    );
}
