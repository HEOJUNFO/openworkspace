//! The chart over the history: how much was done on each day, piled up by app.

use crate::{
    activity::{Bucket, Kind},
    history::Which,
    overview::Overview,
    rows::tone,
};
use gpui::{Context, Div, Role, SharedString, div, prelude::*, px, relative};
use ows_ui::{
    Named, Paints, When, Words,
    parts::{column, row},
    texts::grouped,
};

/// How high the largest pile of the chart is.
const PILE: f32 = 64.;

impl Overview {
    /// How much was done on each day, piled up by app.
    pub(crate) fn draw_piles(
        &self,
        which: Which,
        piles: &[Bucket],
        monthly: bool,
        active: Option<&Bucket>,
        cx: &mut Context<Self>,
    ) -> Div {
        let paint = cx.paint();
        let most = piles.iter().map(|pile| pile.records.len()).max();
        let most = most.unwrap_or(1).max(1) as f32;
        let few = piles.len() <= 7;
        let step = piles.len().div_ceil(6);
        let bars: Vec<_> = piles
            .iter()
            .enumerate()
            .map(|(at, pile)| {
                let count = pile.records.len();
                let date = if monthly {
                    cx.clock().month_of(pile.date, true)
                } else {
                    cx.clock().date_of(pile.date)
                };
                let label = cx.text_with(
                    "workbench.bucket",
                    &[("date", date.into()), ("count", count.into())],
                );
                let left = piles.len() - at;
                let dated = few || left == 1 || (at % step == 0 && left > step / 2 + 1);
                let short = if monthly {
                    cx.clock().month_of(pile.date, false)
                } else {
                    format!("{}/{}", pile.date.month(), pile.date.day())
                };
                let parts = Kind::ALL.into_iter().filter_map(|kind| {
                    let of = pile.records.iter();
                    let of = of.filter(|at| self.worked.records[**at].is(kind)).count();
                    (of > 0).then(|| {
                        div()
                            .w_full()
                            .h(px((PILE * of as f32 / most).max(2.)))
                            .bg(tone(kind, cx))
                    })
                });
                let parts: Vec<_> = parts.collect();
                let on = active.is_some_and(|active| active.date == pile.date);
                let day = pile.date;
                let hint = label.clone();
                column()
                    .id(SharedString::from(format!("pile {day}")))
                    .role(Role::Button)
                    .aria_label(label)
                    .relative()
                    .tab_index(0)
                    .flex_1()
                    .min_w_0()
                    .items_center()
                    .justify_end()
                    .pt(px(6.))
                    .rounded(px(5.))
                    .cursor_pointer()
                    .hover(|pile| pile.bg(paint.surface_container))
                    .focus_visible(|pile| pile.border_1().border_color(paint.focus_ring))
                    .when(on, |pile| pile.bg(paint.secondary_container))
                    .tooltip(move |window, cx| {
                        gpui_component::tooltip::Tooltip::new(hint.clone()).build(window, cx)
                    })
                    .children((few && count > 0).then(|| {
                        div()
                            .text_size(px(11.))
                            .text_color(paint.on_surface_variant)
                            .child(grouped(count as i64))
                    }))
                    .child(
                        column()
                            .w(relative(0.62))
                            .max_w(px(26.))
                            .rounded(px(3.))
                            .overflow_hidden()
                            .children(parts),
                    )
                    .child(div().w_full().h(px(1.)).bg(paint.outline_variant))
                    .child(
                        div()
                            .h(px(18.))
                            .whitespace_nowrap()
                            .text_size(px(11.))
                            .text_color(paint.on_surface_variant)
                            .children(dated.then_some(short)),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.change_feed(which, |feed| {
                            if monthly {
                                feed.month = Some(day);
                            } else if feed.day == Some(day) {
                                feed.day = None;
                            } else {
                                feed.day = Some(day);
                            }
                        });
                        cx.notify();
                    }))
                    .named(format!("pile {day}"))
            })
            .collect();
        row()
            .w_full()
            .h(px(PILE + 44.))
            .items_stretch()
            .gap(px(if few { 6. } else { 1. }))
            .children(bars)
            .relative()
            .named(if monthly { "by-month" } else { "by-day" })
    }
}
