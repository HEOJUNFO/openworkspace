//! The head of the timeline with its days and marks, its tools and what its colors mean.

use super::{DAYS, EVENTS, Gantt, Hold, Unscheduled};
use crate::{
    axis::days_of,
    bits::wide_button,
    goal::{Goal, Record},
    plan::milestone,
    sources::{Item, Kind},
    task,
};
use gpui::{
    AnyElement, App, Context, Entity, Hsla, IntoElement, MouseButton, PathBuilder, SharedString,
    Window, canvas, div, point, prelude::*, px,
};
use gpui_component::{
    Selectable, Sizable, WindowExt,
    button::{Button, ButtonVariants},
};
use jiff::civil::Date;
use ows_api::projects::project_get::{Milestone, Project};
use ows_ui::{
    Named, Paints, Route, When, Words, open,
    parts::{Ask, column, icon_button, quiet, row, symbol},
};
use std::{collections::BTreeMap, sync::Arc};

impl Gantt {
    /// The days in sight and a few beside them.
    pub(super) fn days_seen(&self) -> (i32, i32) {
        let length = self.axis.as_ref().map_or(0, |axis| axis.length);
        let left = -f32::from(self.scroll.offset().x) / self.width();
        // Before it was drawn once its width is not known.
        let wide = f32::from(self.scroll.bounds().size.width).max(1200.) / self.width();
        (
            (left as i32 - 4).max(0),
            ((left + wide) as i32 + 5).min(length),
        )
    }
    pub(super) fn draw_head(&self, goal: &Project, cx: &mut Context<Self>) -> gpui::Div {
        let paint = cx.paint();
        let clock = cx.clock();
        let Some(axis) = self.axis.clone() else {
            return div();
        };
        let (width, (from, to)) = (self.width(), self.days_seen());
        let creates = goal.editable();
        let mut buckets: BTreeMap<i32, Vec<Item>> = BTreeMap::new();
        for item in self.items.iter().filter(|item| item.kind == Kind::Event) {
            if let Some((day, _)) = days_of(item, &clock.zone) {
                buckets
                    .entry(axis.index(day))
                    .or_default()
                    .push(item.clone());
            }
        }
        let days = (from..to).map(|at| {
            let day = axis.at(at);
            let first = day.day() == 1;
            let over = if first {
                // Three letters are the short name in English, and no month is longer in Chinese.
                clock.month_of(day, false).chars().take(3).collect()
            } else {
                clock.weekday(day.weekday(), true)
            };
            let today = at == axis.today;
            let number = row()
                .justify_center()
                .h(px(20.))
                .min_w(px(20.))
                .rounded_full()
                .when(today, |day| {
                    day.bg(paint.primary).text_color(paint.on_primary)
                })
                .child(day.day().to_string());
            let cell = column()
                .id(("day", at as usize))
                .absolute()
                .top_0()
                .left(px(at as f32 * width))
                .w(px(width))
                .h(px(DAYS))
                .items_center()
                .justify_center()
                .when(day.weekday().to_monday_zero_offset() > 4, |cell| {
                    cell.bg(paint.surface_container)
                })
                .child(
                    div()
                        .text_size(px(10.))
                        .whitespace_nowrap()
                        .text_color(paint.on_surface_variant)
                        .child(over),
                )
                .child(number.text_size(px(12.)));
            if !creates {
                return cell.into_any_element();
            }
            cell.cursor_pointer()
                .hover(|cell| cell.bg(paint.surface_hover))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, cx| {
                        this.hold = Some(Hold::Days {
                            first: at,
                            last: at,
                        });
                        cx.notify();
                    }),
                )
                .named(format!("day {day}"))
                .into_any_element()
        });
        let days = days.collect::<Vec<_>>();
        let meets = |all: &[Item]| all.iter().any(|item| item.meets);
        let events = buckets
            .into_iter()
            .filter(|(at, _)| *at >= from && *at < to)
            .map(|(at, all)| {
                let icon = if meets(&all) {
                    "videocam"
                } else {
                    "calendar_month"
                };
                let label = if all.len() > 1 {
                    all.len().to_string()
                } else if self.zoom >= 2 {
                    all[0].title.clone()
                } else {
                    String::new()
                };
                let name = format!("events of {}", axis.at(at));
                let day = axis.at(at);
                row()
                    .id(("events", at as usize))
                    .absolute()
                    .top(px(DAYS + 4.))
                    .left(px(at as f32 * width + 1.))
                    .w(px(width - 2.))
                    .h(px(EVENTS - 8.))
                    .justify_center()
                    .gap(px(2.))
                    .rounded(px(5.))
                    .bg(paint.tertiary_container)
                    .cursor_pointer()
                    .overflow_hidden()
                    .on_click(
                        cx.listener(move |this, _, window, cx| match all.as_slice() {
                            [one] => this.open(&one.clone(), window, cx),
                            all => this.list(day, all.to_vec(), window, cx),
                        }),
                    )
                    .child(symbol(icon).size(px(14.)))
                    .child(div().min_w_0().truncate().text_size(px(11.)).child(label))
                    .named(name)
            });
        let events = self.events.then(|| events.collect::<Vec<_>>());
        let edits = goal.editable();
        let marks = goal.plan().milestones.into_iter().filter_map(|mark| {
            let at = axis.index(mark.date.parse().ok()?);
            (at >= from && at < to).then(|| self.draw_mark(mark, at, edits, cx))
        });
        let marks = marks.collect::<Vec<_>>();
        div()
            .relative()
            .h_full()
            .w(px(axis.length as f32 * width))
            .children(days)
            .children(events.into_iter().flatten())
            .children(marks)
    }
    fn draw_mark(
        &self,
        mark: Milestone,
        at: i32,
        edits: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let paint = cx.paint();
        let (ground, ink) = if mark.done {
            (paint.success_container, paint.on_success_container)
        } else {
            (paint.warning_container, paint.on_warning_container)
        };
        let high = DAYS + if self.events { EVENTS } else { 0. };
        let name = format!("mark {}", mark.title);
        let title = SharedString::from(mark.title.clone());
        let diamond = div()
            .id(SharedString::from(format!("mark {}", mark.id)))
            .absolute()
            .left(px((at as f32 + 0.5) * self.width() - 7.))
            .top(px(high - 7.))
            .size(px(14.))
            .tooltip(move |window, cx| {
                gpui_component::tooltip::Tooltip::new(title.clone()).build(window, cx)
            })
            .child(diamond(14., ground, ink));
        if !edits {
            return diamond.named(name).into_any_element();
        }
        diamond
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, window, cx| {
                milestone(&this.goal, Some(mark.clone()), window, cx);
            }))
            .named(name)
            .into_any_element()
    }
    /// Everything of a day that has more than one event.
    fn list(&mut self, day: Date, all: Vec<Item>, window: &mut Window, cx: &mut Context<Self>) {
        list_day(&self.goal, day, all, window, cx);
    }

    pub(super) fn draw_tools(
        &self,
        goal: &Project,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let middle = {
            let wide = self.scroll.bounds().size.width;
            let at = f32::from(-self.scroll.offset().x + wide / 2.) / self.width();
            let axis = self.axis.as_ref();
            axis.map(|axis| cx.clock().month_of(axis.at(at as i32), true))
        };
        let undated = self
            .goal
            .read(cx)
            .tasks(cx)
            .iter()
            .filter(|task| task.start.is_none())
            .count();
        let undated = (undated > 0).then(|| {
            Button::new("unscheduled")
                .ghost()
                .small()
                .label(format!(
                    "{} \u{b7} {undated}",
                    cx.text("projects.plan.unscheduled")
                ))
                .on_click(cx.listener(|_, _, _, cx| cx.emit(Unscheduled)))
                .named("unscheduled")
        });
        let planned = goal.plan().baselines.is_some_and(|all| !all.is_empty());
        let toggle = |id: &'static str, icon: &str, label: &str, on: bool, cx: &App| {
            Button::new(id)
                .ghost()
                .small()
                .selected(on)
                .icon(symbol(if on { "check" } else { icon }).size(px(16.)))
                .label(cx.text(label))
        };
        let compare = planned.then(|| {
            toggle(
                "compare",
                "compare_arrows",
                "projects.plan.compare",
                self.compare,
                cx,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.compare = !this.compare;
                let items = std::mem::take(&mut this.items);
                let all = items.clone();
                this.show(items, &all, cx);
            }))
            .named("compare")
        });
        let events = toggle(
            "events-track",
            "calendar_month",
            "projects.plan.track",
            self.events,
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.events = !this.events;
            cx.notify();
        }))
        .named("events-track");
        row()
            .gap(px(6.))
            .child(
                Button::new("timeline-today")
                    .outline()
                    .small()
                    .label(cx.text("projects.month.today"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        let today = this.axis.as_ref().map_or(0, |axis| axis.today);
                        this.look_at(today as f32, cx);
                    }))
                    .named("timeline-today"),
            )
            .child(
                icon_button("fit", "fit_width", cx.text("projects.plan.fit"))
                    .on_click(cx.listener(|this, _, _, cx| this.fit(cx)))
                    .named("fit"),
            )
            .child(div().font_weight(gpui::FontWeight::MEDIUM).children(middle))
            .child(div().flex_1())
            .children(undated)
            .child(events)
            .children(compare)
            .child(
                icon_button("zoom-out", "zoom_out", cx.text("projects.plan.zoomOut"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.set_zoom(this.zoom.saturating_sub(1), cx);
                    }))
                    .named("zoom-out"),
            )
            .child(
                icon_button("zoom-in", "zoom_in", cx.text("projects.plan.zoomIn"))
                    .on_click(cx.listener(|this, _, _, cx| this.set_zoom(this.zoom + 1, cx)))
                    .named("zoom-in"),
            )
            .child(wide_button(
                &self.goal,
                "projects.plan.expand",
                "projects.plan.collapse",
                cx,
            ))
    }
    pub(super) fn draw_key(&self, goal: &Project, cx: &App) -> impl IntoElement + use<> {
        let paint = cx.paint();
        let key = |color: Hsla, label: SharedString| {
            row()
                .gap(px(5.))
                .child(
                    div()
                        .size(px(10.))
                        .rounded(px(3.))
                        .bg(color)
                        .border_1()
                        .border_color(paint.outline_variant),
                )
                .child(quiet(label, cx))
        };
        let deadline = goal.deadline().map(|at| {
            let date = cx.clock().date(at);
            key(
                paint.error,
                cx.text_with("projects.panel.deadline", &[("date", date.into())]),
            )
        });
        row()
            .flex_wrap()
            .gap(px(14.))
            .child(key(
                paint.primary_container,
                cx.text("projects.plan.scheduled"),
            ))
            .child(key(
                paint.success_container,
                cx.text("projects.summary.done"),
            ))
            .child(key(
                paint.error_container,
                cx.text("projects.summary.overdue"),
            ))
            .child(key(
                paint.tertiary_container,
                cx.text("projects.panel.kind.event"),
            ))
            .child(key(paint.warning_container, cx.text("projects.plan.mark")))
            .children(deadline)
    }
}

/// Opens what stands in the schedule: a task here, an event where it lives.
pub fn show(goal: &Entity<Goal>, item: &Item, window: &mut Window, cx: &mut App) {
    if item.kind == Kind::Task {
        task::show(goal, item.clone(), window, cx);
    } else if let Some(to) = &item.route {
        open(to.clone(), window, cx);
    } else {
        open(
            Route::of(["calendar", "event", item.id.as_str()]),
            window,
            cx,
        );
    }
}
/// Everything of one day, where the day itself has no room for it.
pub fn list_day(goal: &Entity<Goal>, day: Date, all: Vec<Item>, window: &mut Window, cx: &mut App) {
    let (goal, all) = (goal.clone(), Arc::new(all));
    Ask::new(cx.clock().date_of(day), cx.text("projects.panel.close"))
        .width(440.)
        .closes()
        .open(
            move |_, cx| {
                let paint = cx.paint();
                let lines = all.iter().map(|item| {
                    let (goal, shown) = (goal.clone(), item.clone());
                    let icon = match (item.kind, item.meets) {
                        (Kind::Task, _) => "checklist",
                        (_, true) => "videocam",
                        _ => "calendar_month",
                    };
                    let time = item
                        .start
                        .filter(|_| !item.all_day)
                        .map(|at| cx.clock().time(at));
                    row()
                        .id(SharedString::from(item.key()))
                        .relative()
                        .h(px(36.))
                        .gap(px(10.))
                        .px(px(8.))
                        .rounded(px(6.))
                        .cursor_pointer()
                        .hover(|line| line.bg(paint.surface_hover))
                        .on_click(move |_, window, cx| {
                            window.close_dialog(cx);
                            show(&goal, &shown, window, cx);
                        })
                        .child(symbol(icon).size(px(18.)))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .child(item.title.clone()),
                        )
                        .children(time.map(|time| quiet(time, cx)))
                        .named(format!("that day {}", item.title))
                });
                let lines = lines.collect::<Vec<_>>();
                column()
                    .id("all of the day")
                    .max_h(px(400.))
                    .overflow_y_scroll()
                    .children(lines)
                    .into_any_element()
            },
            |_, _| true,
            window,
            cx,
        );
}

pub(super) fn diamond(wide: f32, ground: Hsla, edge: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, (), window, _| {
            let (left, top, half) = (bounds.left(), bounds.top(), px(wide / 2.));
            let corners = [
                point(left + half, top),
                point(left + half * 2., top + half),
                point(left + half, top + half * 2.),
                point(left, top + half),
            ];
            for (mut path, color) in [
                (PathBuilder::fill(), ground),
                (PathBuilder::stroke(px(1.)), edge),
            ] {
                path.move_to(corners[0]);
                for corner in &corners[1..] {
                    path.line_to(*corner);
                }
                path.close();
                if let Ok(path) = path.build() {
                    window.paint_path(path, color);
                }
            }
        },
    )
    .size(px(wide))
}
