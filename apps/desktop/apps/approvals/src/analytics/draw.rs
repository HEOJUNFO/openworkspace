//! The report itself: its controls, the numbers, the advice and the groups.

use super::{Analytics, FREQUENCIES, GROUPS, Group::*, average, label, ratio};
use crate::model::{Measure, Report};
use gpui::{
    AnyElement, App, Context, Div, FontWeight, SharedString, div, prelude::*, px, relative,
};
use gpui_component::{
    Selectable, Sizable,
    button::{Button, ButtonVariants},
};
use ows_ui::{
    Named, Paints, When, Words,
    money::number,
    parts::{banner, column, icon_button, quiet, row, symbol},
    pick::choice_button,
};

impl Analytics {
    fn draw_controls(&self, report: &Report, cx: &mut Context<Self>) -> Div {
        let count = self.filter.update(cx, |filter, cx| filter.count(cx));
        let word = if count == 0 {
            cx.text("approvals.filter.toggle")
        } else {
            cx.text_with("approvals.filter.count", &[("count", count.into())])
        };
        let days = format!(
            "{} \u{2013} {}",
            cx.clock().date(report.date_from),
            cx.clock().date(report.date_to)
        );
        let presets = (!report.presets.is_empty()).then(|| {
            let mut choices = vec![(String::new(), cx.text("approvals.report.saved"))];
            choices.extend(report.presets.iter().map(|one| {
                let often = FREQUENCIES
                    .iter()
                    .find(|(id, _)| *id == one.frequency)
                    .map_or("approvals.report.off", |(_, word)| word);
                (
                    one.id.clone(),
                    SharedString::from(format!("{} \u{b7} {}", one.name, cx.text(often))),
                )
            }));
            let (this, presets) = (cx.entity(), report.presets.clone());
            let button = choice_button(
                "saved-reports",
                &self.preset,
                choices,
                move |id, window, cx| {
                    this.update(cx, |this, cx| {
                        match presets.iter().find(|one| one.id == id) {
                            Some(preset) => this.take(preset.clone(), window, cx),
                            None => this
                                .filter
                                .clone()
                                .update(cx, |filter, cx| filter.clear(window, cx)),
                        }
                    });
                },
            );
            let remove = (!self.preset.is_empty()).then(|| {
                icon_button(
                    "remove-report",
                    "delete",
                    cx.text("approvals.report.remove"),
                )
                .on_click(cx.listener(|this, _, window, cx| this.remove(window, cx)))
                .named("remove-report")
            });
            row().gap(px(4.)).child(button).children(remove)
        });
        row()
            .flex_wrap()
            .gap(px(12.))
            .child(
                Button::new("report-filters")
                    .outline()
                    .icon(symbol("filter_list"))
                    .label(word)
                    .selected(self.open)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.open = !this.open;
                        cx.notify();
                    }))
                    .named("report-filters"),
            )
            .child(div().flex_1().child(quiet(days, cx)))
            .children(presets)
    }

    fn draw_numbers(&self, total: &Measure, cx: &App) -> Div {
        let paint = cx.paint();
        let numbers = [
            (
                "approvals.report.total",
                number(total.total as f64, 0).into(),
            ),
            (
                "approvals.report.pending",
                number(total.pending as f64, 0).into(),
            ),
            (
                "approvals.report.overdue",
                number(total.overdue as f64, 0).into(),
            ),
            ("approvals.report.average", average(total, cx)),
        ];
        let cards = numbers.map(|(word, value): (&str, SharedString)| {
            column()
                .flex_1()
                .min_w(px(130.))
                .gap(px(4.))
                .p(px(14.))
                .rounded(px(10.))
                .bg(paint.surface_container)
                .child(quiet(cx.text(word), cx))
                .child(
                    div()
                        .text_size(px(22.))
                        .font_weight(FontWeight::BOLD)
                        .child(value),
                )
        });
        row()
            .items_stretch()
            .flex_wrap()
            .gap(px(12.))
            .children(cards)
    }
    /// What stands out: the step with the most that is late, and the template that comes back most.
    fn draw_advice(&self, report: &Report, cx: &App) -> Option<Div> {
        let late = report
            .stages
            .iter()
            .filter(|row| row.overdue > 0)
            .max_by_key(|row| row.overdue)
            .map(|row| {
                let step = label(row, Stages, cx);
                cx.text_with(
                    "approvals.author.backlog",
                    &[
                        ("step", step.as_ref().into()),
                        ("count", row.overdue.into()),
                    ],
                )
            });
        let back = report
            .templates
            .iter()
            .filter(|row| row.returned > 0)
            .max_by_key(|row| row.returned)
            .map(|row| {
                let template = label(row, Templates, cx);
                cx.text_with(
                    "approvals.author.returns",
                    &[
                        ("template", template.as_ref().into()),
                        ("count", row.returned.into()),
                    ],
                )
            });
        let words: Vec<_> = late.into_iter().chain(back).collect();
        (!words.is_empty()).then(|| {
            column()
                .gap(px(6.))
                .child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .child(cx.text("approvals.author.insights")),
                )
                .children(words.into_iter().map(|words| banner("info", words, cx)))
        })
    }

    fn draw_lines(&self, report: &Report, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let rows = report.group(self.group);
        if rows.is_empty() {
            return div()
                .py(px(20.))
                .child(quiet(cx.text("approvals.report.empty"), cx))
                .into_any_element();
        }
        let most = rows.iter().map(|row| row.total).max().unwrap_or(1).max(1);
        let cell = |text: SharedString| div().w(px(96.)).flex_none().text_right().child(text);
        let head = ["total", "pending", "rate", "returned", "average"]
            .map(|word| cell(cx.text(&format!("approvals.report.{word}"))));
        let head = row()
            .gap(px(10.))
            .h(px(32.))
            .text_size(px(12.))
            .text_color(paint.on_surface_variant)
            .child(div().flex_1().child(cx.text("approvals.report.name")))
            .children(head);
        let lines = rows.iter().enumerate().map(|(at, one)| {
            let name = label(one, self.group, cx);
            let share = if self.group == Categories {
                format!(" \u{b7} {}", ratio(one.total, report.total.total))
            } else {
                String::new()
            };
            let numbers: [SharedString; 5] = [
                format!("{}{share}", number(one.total as f64, 0)).into(),
                number(one.pending as f64, 0).into(),
                ratio(one.overdue, one.pending).into(),
                number(one.returned as f64, 0).into(),
                average(one, cx),
            ];
            let leads = self.group != Stages && one.total > 0;
            let title: AnyElement = if leads {
                let one = one.clone();
                row()
                    .child(
                        Button::new(("line", at))
                            .link()
                            .label(name.clone())
                            .on_click(cx.listener(move |this, _, _, cx| this.follow_line(&one, cx)))
                            .named(format!("line {name}")),
                    )
                    .into_any_element()
            } else {
                div().truncate().child(name).into_any_element()
            };
            let bar = div()
                .h(px(4.))
                .w_full()
                .rounded(px(2.))
                .bg(paint.surface_container_high)
                .child(
                    div()
                        .h_full()
                        .rounded(px(2.))
                        .bg(paint.primary)
                        .w(relative(one.total as f32 / most as f32)),
                );
            row()
                .gap(px(10.))
                .py(px(8.))
                .border_t_1()
                .border_color(paint.outline_variant)
                .child(
                    column()
                        .flex_1()
                        .min_w_0()
                        .gap(px(6.))
                        .child(title)
                        .child(bar),
                )
                .children(numbers.map(cell))
        });
        let lines: Vec<_> = lines.collect();
        column().child(head).children(lines).into_any_element()
    }

    pub(super) fn draw_report(&self, report: &Report, cx: &mut Context<Self>) -> Div {
        let groups = GROUPS.map(|(group, word)| {
            Button::new(word)
                .ghost()
                .small()
                .label(cx.text(word))
                .selected(self.group == group)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.group = group;
                    cx.notify();
                }))
                .named(word.trim_start_matches("approvals.report."))
        });
        let hint = if self.group == Stages {
            "approvals.report.stageHint"
        } else {
            "approvals.report.drill"
        };
        column()
            .gap(px(16.))
            .when(self.busy, |old| old.opacity(0.6))
            .child(self.draw_controls(report, cx))
            .children(self.open.then(|| self.filter.clone()))
            .child(self.draw_numbers(&report.total, cx))
            .children(self.draw_advice(report, cx))
            .child(row().flex_wrap().gap(px(4.)).children(groups))
            .child(quiet(cx.text(hint), cx))
            .child(self.draw_lines(report, cx))
            .child(quiet(cx.text("approvals.report.note"), cx))
    }
}
