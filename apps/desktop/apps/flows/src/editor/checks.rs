//! What the checks found, each with the way to mend it and to the step it is about.

use super::{
    Editor,
    fields::{hint, link},
};
use crate::model::tree::{STARTER, walk};
use gpui::{Context, Div, div, prelude::*, px};
use ows_ui::{
    Named, Paints, Words,
    parts::{chip, column, quiet, row, waiting_rows},
};

impl Editor {
    pub(super) fn checks_panel(&mut self, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let title = cx.text("flows.editor.checks");
        let panel = column()
            .w_full()
            .gap(px(14.))
            .p(px(16.))
            .child(super::step::heading("task_alt", title, cx));
        let Some(findings) = self.findings.clone() else {
            return panel
                .child(quiet(cx.text("flows.editor.checking"), cx))
                .child(waiting_rows(3));
        };
        if findings.is_empty() {
            return panel.child(div().child(cx.text("flows.checks.none")));
        }
        let mut cards = vec![];
        for (at, finding) in findings.iter().enumerate() {
            let (label, ground, ink) = match finding.error {
                true => (
                    "flows.checks.error",
                    paint.error_container,
                    paint.on_error_container,
                ),
                false => (
                    "flows.checks.warning",
                    paint.warning_container,
                    paint.on_warning_container,
                ),
            };
            let card = self.card_of(finding);
            let name = card.as_deref().map(|pointer| {
                let nodes = walk(&self.nodes);
                let node = nodes.iter().find(|node| node.pointer == pointer);
                node.map_or_else(
                    || cx.text("flows.chart.starter"),
                    |node| node.name.clone().into(),
                )
            });
            let go = card.zip(name).map(|(pointer, name)| {
                let id = format!("go-to {at}");
                let label = cx.text_with("flows.checks.goTo", &[("name", name.into())]);
                let icon = if pointer == STARTER {
                    "bolt"
                } else {
                    "arrow_forward"
                };
                let button = link(id.clone(), icon, label);
                let button = button.on_click(cx.listener(move |this, _, window, cx| {
                    this.reveal(&pointer, window, cx);
                }));
                row().child(button.named(id))
            });
            cards.push(
                column()
                    .w_full()
                    .gap(px(6.))
                    .p(px(12.))
                    .rounded(px(12.))
                    .border_1()
                    .border_color(paint.outline_variant)
                    .child(row().child(chip(cx.text(label), ground, ink)))
                    .child(div().child(finding.message.clone()))
                    .child(hint(finding.fix.clone(), cx))
                    .children(go),
            );
        }
        panel.children(cards)
    }
}
