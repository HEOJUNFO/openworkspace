//! What lies on the chart: the cards of the steps, the places between them and the names of the paths.

use super::{
    Act, Carried, Chart, MARGIN, Seen,
    layout::{CARD, Card, Label, Place},
    state_colors,
};
use crate::{
    model::tree::{self, Kind, Slot, walk},
    words,
};
use gpui::{AnyElement, App, Context, Role, SharedString, div, prelude::*, px};
use gpui_component::menu::{ContextMenuExt, DropdownMenu, PopupMenu};
use ows_ui::{
    Named, Paints, Words,
    parts::{column, icon_button, menu_item, row, symbol},
};

impl Chart {
    pub(super) fn menu(
        &self,
        pointer: &str,
        cx: &Context<Self>,
    ) -> impl Fn(PopupMenu, &App) -> PopupMenu + use<> {
        let chart = cx.entity();
        let pointer = pointer.to_owned();
        let slot = tree::slot(&pointer);
        let last = slot.index + 1 >= self.beside(&slot);
        move |menu, cx| {
            let item = |name: &'static str, icon, label: &str, act: Act| {
                let chart = chart.clone();
                menu_item(name, icon, cx.text(label)).on_click(move |_, _, cx| {
                    chart.update(cx, |_, cx| cx.emit(act.clone()));
                })
            };
            let to = |index| {
                Act::Move(
                    pointer.clone(),
                    Slot {
                        sequence: slot.sequence.clone(),
                        index,
                    },
                )
            };
            menu.item(
                item(
                    "step-up",
                    "arrow_upward",
                    "flows.panel.moveUp",
                    to(slot.index.saturating_sub(1)),
                )
                .disabled(slot.index == 0),
            )
            .item(
                item(
                    "step-down",
                    "arrow_downward",
                    "flows.panel.moveDown",
                    to(slot.index + 2),
                )
                .disabled(last),
            )
            .item(item(
                "step-copy",
                "content_copy",
                "flows.more.copyStep",
                Act::Copy(pointer.clone()),
            ))
            .separator()
            .item(item(
                "step-remove",
                "delete",
                "flows.panel.remove",
                Act::Remove(pointer.clone()),
            ))
        }
    }

    pub(super) fn card(&self, card: &Card, seen: &Seen, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let zoom = self.zoom;
        let at = |length: f32| px(length * zoom);
        let pointer = card.pointer.clone();
        let node = self.node(&pointer);
        let (icon, title) = node.map_or_else(
            || self.starter.clone(),
            |node| (words::node_icon(node), words::node_title(node, cx)),
        );
        let face = self.faces.get(&pointer).cloned().unwrap_or_default();
        let selected = self.selected.as_ref() == Some(&pointer) && self.inserting.is_none();
        let state = face.state.as_ref().map(|state| {
            let (ground, ink) = state_colors(&state.kind, &paint);
            div()
                .flex_none()
                .px(at(7.))
                .rounded(at(9.))
                .text_size(at(11.))
                .bg(ground)
                .text_color(ink)
                .child(state.label.clone())
        });
        let edge = match (&face.problem, selected) {
            (_, true) => paint.primary,
            (Some((true, _)), _) => paint.error,
            _ => paint.outline_variant,
        };
        let name = node.map_or("starter", |node| &node.name).to_owned();
        let folds = node.filter(|node| !node.inside().is_empty()).map(|node| {
            let folded = self.folded.contains(&node.pointer);
            let inside: Vec<_> = node.inside();
            let count: usize = inside.iter().map(|(_, steps)| walk(steps).len()).sum();
            (folded, count)
        });
        let carried = Carried {
            pointer: pointer.clone(),
            icon,
            title: title.clone(),
        };
        let line = match (&face.problem, folds) {
            (Some((_, problem)), _) => problem.clone(),
            (None, Some((true, count))) => {
                cx.text_with("flows.chart.folded", &[("count", count.into())])
            }
            _ => face.line.clone(),
        };
        let line_ink = match &face.problem {
            Some((true, _)) => paint.error,
            _ => paint.on_surface_variant,
        };
        let said = format!("{title}. {line}");
        let whole = row()
            .id(SharedString::from(format!("card {pointer}")))
            .role(Role::Button)
            .aria_label(said)
            .aria_selected(selected)
            .absolute()
            .left(at(card.x + MARGIN) + seen.indent)
            .top(at(card.y + MARGIN))
            .w(at(CARD.0))
            .h(at(CARD.1))
            .gap(at(12.))
            .px(at(12.))
            .rounded(at(12.))
            .border_1()
            .border_color(edge)
            .bg(paint.surface)
            .when(selected, |card| card.shadow_md())
            .hover(|card| card.border_color(paint.primary))
            .cursor_pointer()
            .on_click(cx.listener({
                let pointer = pointer.clone();
                move |this, _, window, cx| {
                    window.focus(&this.focus, cx);
                    cx.emit(Act::Select(pointer.clone()));
                }
            }))
            .child(
                row()
                    .flex_none()
                    .justify_center()
                    .size(at(36.))
                    .rounded(at(10.))
                    .bg(paint.primary_container)
                    .text_color(paint.on_primary_container)
                    .child(symbol(icon).size(at(20.))),
            )
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .child(
                        row().gap(at(6.)).child(
                            div()
                                .min_w_0()
                                .truncate()
                                .text_size(at(14.))
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .child(title),
                        ),
                    )
                    .when(!line.is_empty(), |text| {
                        text.child(
                            div()
                                .truncate()
                                .text_size(at(12.))
                                .text_color(line_ink)
                                .child(line),
                        )
                    }),
            )
            .children(state)
            .when(matches!(face.problem, Some((false, _))), |card| {
                card.child(
                    symbol("info")
                        .size(at(16.))
                        .text_color(paint.on_surface_variant),
                )
            });
        let small = zoom < 0.55;
        let whole = whole.when_some(folds.filter(|_| !small), |card, (folded, _)| {
            let label = cx.text(if folded {
                "flows.chart.unfold"
            } else {
                "flows.chart.fold"
            });
            let icon = if folded {
                "keyboard_arrow_down"
            } else {
                "keyboard_arrow_up"
            };
            card.child(
                icon_button(SharedString::from(format!("fold {pointer}")), icon, label)
                    .on_click(cx.listener({
                        let pointer = pointer.clone();
                        move |this, _, _, cx| this.fold(&pointer, cx)
                    }))
                    .named(format!("fold {name}")),
            )
        });
        if !self.editable || node.is_none() {
            return whole.named(format!("step {name}")).into_any_element();
        }
        let (menu, right) = (self.menu(&pointer, cx), self.menu(&pointer, cx));
        let group = SharedString::from(format!("over {pointer}"));
        whole
            .group(group.clone())
            .on_drag(carried, |carried, _, _, cx| cx.new(|_| carried.clone()))
            .when(!small, |card| {
                card.child(
                    div()
                        .when(!selected, |more| {
                            more.invisible().group_hover(group, |more| more.visible())
                        })
                        .child(
                            icon_button(
                                SharedString::from(format!("manage {pointer}")),
                                "more_vert",
                                cx.text("flows.chart.manage"),
                            )
                            .named(format!("manage {name}"))
                            .dropdown_menu(move |popup, _, cx| menu(popup, cx)),
                        ),
                )
            })
            .named(format!("step {name}"))
            .context_menu(move |popup, _, cx| right(popup, cx))
            .into_any_element()
    }

    pub(super) fn place(&self, place: &Place, seen: &Seen, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let zoom = self.zoom;
        let at = |length: f32| px(length * zoom);
        let slot = place.slot.clone();
        let open = self.inserting.as_ref() == Some(&slot);
        let label = cx.text(if place.last {
            "flows.add.title"
        } else {
            "flows.chart.add"
        });
        let width = if place.last { 150. } else { 26. };
        let name = format!("place {}#{}", slot.sequence, slot.index);
        let round = row()
            .id(SharedString::from(name.clone()))
            .role(Role::Button)
            .aria_label(label.clone())
            .justify_center()
            .gap(at(4.))
            .w(at(width))
            .h(at(26.))
            .rounded_full()
            .border_1()
            .border_color(if open {
                paint.primary
            } else {
                paint.outline_variant
            })
            .bg(if open { paint.primary } else { paint.surface })
            .text_color(if open {
                paint.on_primary
            } else {
                paint.on_surface_variant
            })
            .hover(|place| {
                place.border_color(paint.primary).text_color(if open {
                    paint.on_primary
                } else {
                    paint.primary
                })
            })
            .cursor_pointer()
            .on_click(cx.listener({
                let slot = slot.clone();
                move |_, _, _, cx| cx.emit(Act::Insert(slot.clone()))
            }))
            .drag_over::<Carried>(move |place, _, _, _| {
                place.bg(paint.primary).text_color(paint.on_primary)
            })
            .on_drop(cx.listener(move |_, carried: &Carried, _, cx| {
                cx.emit(Act::Move(carried.pointer.clone(), slot.clone()));
            }))
            .child(symbol("add").size(at(16.)))
            .when(place.last, |button| {
                button.child(div().text_size(at(12.)).child(label))
            })
            .named(name);
        div()
            .absolute()
            .left(at(place.x + MARGIN - width / 2.) + seen.indent)
            .top(at(place.y + MARGIN - 13.))
            .child(round)
            .into_any_element()
    }

    pub(super) fn label(
        &self,
        label: &Label,
        seen: &Seen,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let paint = cx.paint();
        let at = |length: f32| px(length * self.zoom);
        let node = self.node(&label.pointer)?;
        let (words, more) = match &node.kind {
            Kind::Branch(_, paths) => {
                let path = paths.get(label.part)?;
                let when = path.when.as_ref().map_or_else(
                    || cx.text("flows.condition.fallback").to_string(),
                    |when| words::condition(when, cx),
                );
                (SharedString::from(path.label.clone()), when)
            }
            Kind::Try(..) => {
                let id = ["flows.chart.tryBody", "flows.chart.catchBody"][label.part.min(1)];
                (cx.text(id), String::new())
            }
            _ => return None,
        };
        // Once a run chose a path, it stands out, and says so in place of its condition.
        let taken = self.faces.get(&label.pointer).map(|face| &face.taken);
        let is_taken = matches!((&node.kind, taken), (Kind::Branch(_, paths), Some(taken))
            if paths.get(label.part).is_some_and(|path| taken.contains(&path.case)));
        let more = if is_taken {
            cx.text("flows.condition.matched").into()
        } else {
            more
        };
        let (ground, ink) = if is_taken {
            (paint.primary_container, paint.on_primary_container)
        } else {
            (paint.surface_container_high, paint.on_surface)
        };
        let (pointer, name) = (label.pointer.clone(), format!("path {words}"));
        Some(
            row()
                .absolute()
                .left(at(label.x + MARGIN - label.width / 2.) + seen.indent)
                .top(at(label.y + MARGIN - 14.))
                .w(at(label.width))
                .h(at(28.))
                .justify_center()
                .child(
                    row()
                        .id(SharedString::from(format!("{pointer} {}", label.part)))
                        .max_w_full()
                        .gap(at(6.))
                        .h(at(26.))
                        .px(at(10.))
                        .rounded_full()
                        .bg(ground)
                        .text_color(ink)
                        .text_size(at(12.))
                        .cursor_pointer()
                        .on_click(cx.listener(move |_, _, _, cx| {
                            cx.emit(Act::Select(pointer.clone()));
                        }))
                        .child(
                            div()
                                .flex_none()
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .child(words),
                        )
                        .when(!more.is_empty(), |label| {
                            label.child(
                                div()
                                    .min_w_0()
                                    .truncate()
                                    .when(!is_taken, |more| {
                                        more.text_color(paint.on_surface_variant)
                                    })
                                    .child(more),
                            )
                        })
                        .named(name),
                )
                .into_any_element(),
        )
    }
}
