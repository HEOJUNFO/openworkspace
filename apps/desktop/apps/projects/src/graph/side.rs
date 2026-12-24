//! What is known about one connection: its ties, the evidence and when its people are booked.

use super::{Graph, SOME, Shown};
use crate::{
    bits::{assistant, plain_chip, request_chip, small},
    goal::role_text,
    map::{color, icon},
    relations::{Group, Path, overlap},
};
use gpui::{AnyElement, App, Context, Div, FontWeight, SharedString, div, prelude::*, px};
use gpui_component::{
    Sizable,
    button::{Button, ButtonVariants},
};
use ows_ui::{
    Named, Paints, When, Words, Workspace, open,
    parts::{Pressed, card, column, icon_button, quiet, row, symbol},
    people::person,
    pick::choice_button,
};
use std::collections::HashMap;

impl Graph {
    fn draw_booking(&self, group: &Group, cx: &mut Context<Self>) -> Option<Div> {
        if group.item().category != "booking" || !group.shared {
            return None;
        }
        let name = group.item().project.title.clone();
        let choices = [
            (0, "projects.graph.actual"),
            (-60, "projects.graph.earlier"),
            (60, "projects.graph.later"),
        ];
        let choices = choices
            .map(|(minutes, label)| (minutes, cx.text(label)))
            .to_vec();
        let this = cx.entity().downgrade();
        let choose = choice_button(
            "graph-shift",
            &self.minutes,
            choices,
            move |minutes: i64, _, cx| {
                let _ = this.update(cx, |this, cx| {
                    this.minutes = minutes;
                    cx.notify();
                });
            },
        );
        let said = match overlap(&group.rows, self.minutes) {
            Some((start, end)) => cx.text_with(
                "projects.graph.overlap",
                &[
                    ("start", cx.long(start).into()),
                    ("end", cx.long(end).into()),
                ],
            ),
            None => cx.text("projects.graph.separate"),
        };
        Some(
            card(cx)
                .p(px(10.))
                .gap(px(6.))
                .child(quiet(
                    cx.text_with("projects.graph.simulate", &[("name", name.into())]),
                    cx,
                ))
                .child(row().child(choose))
                .child(div().text_size(px(13.)).child(said)),
        )
    }
    fn draw_ties(&self, group: &Group, shown: &Shown, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let own = &group.item().key;
        let known = shown
            .all
            .iter()
            .map(|group| (group.item().key.as_str(), group.item()));
        let known = known.collect::<HashMap<_, _>>();
        let related = shown.ties.iter().filter_map(|tie| {
            let (other, arrow) = if tie.from == *own {
                (&tie.to, "\u{2192}")
            } else if tie.to == *own {
                (&tie.from, "\u{2190}")
            } else {
                return None;
            };
            Some((tie, *known.get(other.as_str())?, arrow))
        });
        let related = related.collect::<Vec<_>>();
        if related.is_empty() {
            return vec![];
        }
        let paint = cx.paint();
        let head = cx.text_with("projects.graph.cross", &[("count", related.len().into())]);
        let mut parts = vec![title(head).into_any_element()];
        for (tie, path, arrow) in related.iter().take(self.limit) {
            let key = path.key.clone();
            let kind = cx.text(&format!("projects.graph.{}", tie.kind));
            let evidence = tie.evidence.clone().map(|to| {
                let words = cx.text_with(
                    "projects.graph.linkEvidence",
                    &[("name", path.title.clone().into())],
                );
                let id =
                    SharedString::from(format!("evidence {} {} {}", tie.from, tie.to, tie.kind));
                icon_button(id, "open_in_new", words).on_click(move |_, window, cx| {
                    cx.stop_propagation();
                    open(to.clone(), window, cx);
                })
            });
            let quote = tie.quote.clone().filter(|quote| *quote != path.title);
            parts.push(
                row()
                    .id(SharedString::from(format!(
                        "tie {} {} {}",
                        tie.from, tie.to, tie.kind
                    )))
                    .relative()
                    .gap(px(8.))
                    .px(px(6.))
                    .py(px(4.))
                    .rounded(px(8.))
                    .pressed(paint.focus_ring)
                    .hover(|line| line.bg(paint.surface_hover))
                    .on_click(cx.listener(move |this, _, _, cx| this.choose(key.clone(), cx)))
                    .child(draw_face(path, 22., cx))
                    .child(
                        column()
                            .flex_1()
                            .min_w_0()
                            .child(small(format!("{arrow} {kind}"), false, cx))
                            .child(div().truncate().child(path.title.clone()))
                            .children(quote.map(|quote| {
                                div()
                                    .text_size(px(12.))
                                    .line_clamp(3)
                                    .text_ellipsis()
                                    .child(format!("\u{201c}{quote}\u{201d}"))
                            })),
                    )
                    .children(evidence)
                    .named(format!("tie {}", path.title))
                    .into_any_element(),
            );
        }
        if related.len() > self.limit {
            parts.push(
                Button::new("more-ties")
                    .ghost()
                    .small()
                    .label(cx.text("projects.graph.next"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.limit += SOME;
                        cx.notify();
                    }))
                    .named("more-ties")
                    .into_any_element(),
            );
        }
        parts
    }
    pub(super) fn draw_evidence(
        &self,
        group: &Group,
        shown: &Shown,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let paint = cx.paint();
        let item = group.item();
        let words = match (group.different, group.shared) {
            (true, _) => Some("projects.graph.diff"),
            (_, true) => Some("projects.graph.same"),
            _ => None,
        };
        let ask = Workspace::of(cx).has("copilot").then(|| {
            let mut words = cx
                .text_with(
                    "projects.graph.why",
                    &[("title", item.title.clone().into())],
                )
                .to_string();
            if self.days > 0 {
                let since = cx.long(self.since(cx));
                let since = cx.text_with("projects.graph.since", &[("when", since.into())]);
                words = format!("{words} {since}");
            }
            Button::new("ask-connection")
                .small()
                .icon(symbol("wand_stars").size(px(16.)))
                .label(cx.text("projects.graph.ask"))
                .on_click(move |_, window, cx| {
                    open(assistant(words.as_str()), window, cx);
                })
                .named("ask-connection")
        });
        let proofs = group
            .rows
            .iter()
            .enumerate()
            .map(|(at, row)| draw_proof(at, row, cx));
        let proofs = proofs.collect::<Vec<_>>();
        column()
            .relative()
            .w(px(330.))
            .flex_none()
            .gap(px(10.))
            .p(px(14.))
            .rounded(px(12.))
            .border_1()
            .border_color(paint.outline_variant)
            .child(
                row()
                    .gap(px(8.))
                    .child(
                        symbol(icon(item.category))
                            .size(px(16.))
                            .text_color(color(item.category)),
                    )
                    .child(quiet(
                        cx.text(&format!("projects.graph.{}", item.category)),
                        cx,
                    )),
            )
            .child(
                row()
                    .gap(px(10.))
                    .children(
                        item.person
                            .as_ref()
                            .map(|id| person(id, item.title.clone(), None, 32., cx)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(px(16.))
                            .font_weight(FontWeight::BOLD)
                            .child(item.title.clone()),
                    ),
            )
            .children(words.map(|words| row().child(plain_chip(cx.text(words), cx))))
            .children(self.draw_booking(group, cx))
            .children(self.draw_ties(group, shown, cx))
            .child(title(cx.text("projects.graph.record")))
            .children(proofs)
            .children(ask.map(|ask| row().child(ask)))
            .named("evidence")
            .into_any_element()
    }
}

pub(super) fn title(words: SharedString) -> Div {
    div().font_weight(FontWeight::MEDIUM).child(words)
}
pub(super) fn draw_face(item: &Path, size: f32, cx: &App) -> AnyElement {
    match &item.person {
        Some(id) => person(id, item.title.clone(), None, size, cx).into_any_element(),
        None => row()
            .flex_none()
            .size(px(size))
            .justify_center()
            .rounded_full()
            .bg(color(item.category))
            .text_color(gpui::white())
            .child(symbol(icon(item.category)).size(px(size * 0.6)))
            .into_any_element(),
    }
}
/// What one project's record says of the thing.
fn draw_proof(at: usize, row_of: &Path, cx: &App) -> AnyElement {
    let version = (row_of.category == "file").then(|| match &row_of.version {
        Some(version) => cx.text_with(
            "projects.graph.pin",
            &[("revision", version.clone().into())],
        ),
        None => cx.text("projects.graph.latest"),
    });
    let time = row_of.start.map(|start| match row_of.end {
        Some(end) => cx.clock().span(start, end),
        None => cx.long(start).to_string(),
    });
    let source = row_of.to.clone().map(|to| {
        Button::new(("open-source", at))
            .ghost()
            .small()
            .icon(symbol("open_in_new").size(px(14.)))
            .label(cx.text("projects.graph.open"))
            .on_click(move |_, window, cx| open(to.clone(), window, cx))
            .named(format!("open source {at}"))
    });
    let added = cx.text_with(
        "projects.graph.date",
        &[("when", cx.long(row_of.added).into())],
    );
    column()
        .gap(px(4.))
        .child(
            row()
                .gap(px(6.))
                .child(symbol("folder_open").size(px(14.)))
                .child(
                    div()
                        .min_w_0()
                        .truncate()
                        .child(row_of.project.title.clone()),
                ),
        )
        .children(
            row_of
                .role
                .as_ref()
                .map(|role| small(role_text(role, cx), false, cx)),
        )
        .children(
            row_of
                .status
                .as_ref()
                .map(|status| row().child(request_chip(status, cx))),
        )
        .children(version.map(|version| small(version, false, cx)))
        .children(row_of.note.clone().map(|note| {
            div()
                .text_size(px(13.))
                .line_clamp(6)
                .text_ellipsis()
                .child(note)
        }))
        .children(time.map(|time| small(time, false, cx)))
        .child(small(added, false, cx))
        .children(source.map(|source| row().child(source)))
        .into_any_element()
}
