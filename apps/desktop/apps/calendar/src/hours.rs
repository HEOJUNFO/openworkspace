//! Days side by side with their hours: what lasts all day above them, the events and the planned to-dos in them, when
//! others are busy, and the line of the current time.

use crate::{
    Calendar, Thing,
    blocks::todo_color,
    drag::Ghost,
    layout::{self, Block, DAY},
    model::place_text,
};
use gpui::{
    AnyElement, Bounds, Context, Div, FontWeight, MouseButton, MouseDownEvent, Pixels, Role,
    SharedString, Stateful, canvas, div, prelude::*, px, relative,
};
use gpui_component::scroll::ScrollableElement;
use jiff::Timestamp;
use ows_ui::{
    Named, Paints, When, Words,
    parts::{column, row, symbol},
    when::offset,
};
use std::cell::Cell;

/// The height of an hour, as in the page.
pub(crate) const HOUR: f32 = 48.;
/// The width of the hours beside the days.
const GUTTER: f32 = 60.;
/// The height of a bar above the hours, with the space under it.
const BAR: f32 = 24.;
/// The height of the label of what is due at a time.
const LABEL: f32 = 20.;

fn tall(minutes: i32) -> Pixels {
    px(minutes as f32 * HOUR / 60.)
}

/// The minutes the label of a due time covers, in the middle of which the time is.
pub(crate) fn label_of(minutes: i32) -> (i32, i32) {
    let height = (LABEL * 60. / HOUR) as i32;
    let top = (minutes - height / 2).clamp(0, DAY - height);
    (top, top + height)
}

/// Notes where something was drawn, for the pointer to find its place in it.
pub(crate) fn noted(note: impl Fn(Bounds<Pixels>) + 'static) -> impl IntoElement {
    canvas(move |bounds, _, _| note(bounds), |_, _, _, _| {})
        .absolute()
        .top_0()
        .left_0()
        .size_full()
}

impl Calendar {
    fn note(&self, which: fn(&crate::Places) -> &Cell<Bounds<Pixels>>) -> impl IntoElement + use<> {
        let places = self.places.clone();
        noted(move |bounds| which(&places).set(bounds))
    }

    pub(crate) fn draw_hours(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let ghost = self.shown_ghost(cx);
        let handle = self.hours.clone();
        column()
            .size_full()
            .child(self.draw_heads(cx))
            .children(self.draw_places(cx))
            .child(self.draw_long(ghost.as_ref(), cx))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .border_t_1()
                    .border_color(paint.outline_variant)
                    .child(
                        div()
                            .id("hours")
                            .size_full()
                            .overflow_y_scroll()
                            .track_scroll(&handle)
                            .child(
                                row()
                                    .items_stretch()
                                    .h(tall(DAY))
                                    .child(self.draw_gutter(cx))
                                    .child(self.draw_days(ghost.as_ref(), cx)),
                            ),
                    )
                    .vertical_scrollbar(&handle),
            )
            .into_any_element()
    }

    fn draw_heads(&self, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let clock = cx.clock();
        let today = clock.now().date();
        let zone = offset(&clock.zone, Timestamp::now());
        let heads: Vec<_> = self
            .drawn
            .days
            .iter()
            .map(|day| {
                let day = *day;
                let now = day == today;
                let said = cx.clock().day_of(day);
                column()
                    .flex_1()
                    .min_w_0()
                    .items_center()
                    .gap(px(2.))
                    .py(px(6.))
                    .child(
                        div()
                            .text_size(px(11.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(if now {
                                paint.primary
                            } else {
                                paint.on_surface_variant
                            })
                            .child(cx.clock().weekday(day.weekday(), false)),
                    )
                    .child(
                        row()
                            .id(SharedString::from(format!("head {day}")))
                            .role(Role::Button)
                            .aria_label(SharedString::from(said))
                            .relative()
                            .justify_center()
                            .size(px(34.))
                            .rounded_full()
                            .cursor_pointer()
                            .text_size(px(20.))
                            .map(|date| {
                                if now {
                                    date.bg(paint.primary).text_color(paint.on_primary)
                                } else {
                                    date.hover(|date| date.bg(paint.surface_container))
                                }
                            })
                            .child(day.day().to_string())
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.turn(layout::View::Day, day, window, cx);
                            }))
                            .named(format!("head {day}")),
                    )
            })
            .collect();
        row()
            .flex_none()
            .child(
                row()
                    .w(px(GUTTER))
                    .h_full()
                    .flex_none()
                    .items_end()
                    .justify_end()
                    .pr(px(8.))
                    .pb(px(4.))
                    .text_size(px(10.))
                    .text_color(paint.on_surface_variant)
                    .child(zone)
                    .relative()
                    .named("zone"),
            )
            .children(heads)
    }

    /// Where the person works on each day, where they said so.
    fn draw_places(&self, cx: &mut Context<Self>) -> Option<Div> {
        let paint = cx.paint();
        let days = &self.drawn.days;
        if !days.iter().any(|day| self.locations.contains_key(day)) {
            return None;
        }
        let cells: Vec<_> = days
            .iter()
            .map(|day| {
                let day = *day;
                let badge = self.locations.get(&day).map(|at| {
                    let icon = if at.kind == "home" {
                        "home"
                    } else {
                        "apartment"
                    };
                    row()
                        .id(SharedString::from(format!("place {day}")))
                        .role(Role::Button)
                        .relative()
                        .gap(px(4.))
                        .h(px(20.))
                        .px(px(6.))
                        .rounded(px(6.))
                        .cursor_pointer()
                        .text_size(px(12.))
                        .text_color(paint.on_surface_variant)
                        .hover(|badge| badge.bg(paint.surface_container))
                        .child(symbol(icon).size(px(14.)).flex_none())
                        .child(div().min_w_0().truncate().child(place_text(at, cx)))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.ask_place(day, window, cx);
                        }))
                        .named(format!("place {day}"))
                });
                row().flex_1().min_w_0().px(px(2.)).children(badge)
            })
            .collect();
        Some(
            row()
                .flex_none()
                .h(px(24.))
                .child(div().w(px(GUTTER)).flex_none())
                .children(cells),
        )
    }

    /// What lasts all day, and what is due on a day, above the hours.
    fn draw_long(&mut self, ghost: Option<&Ghost>, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let days = self.drawn.days.len().max(1) as f32;
        let lanes = self.drawn.laid.lanes();
        let ghost = ghost.and_then(|ghost| {
            let Ghost::Days { first, last } = ghost else {
                return None;
            };
            let shown = &self.drawn.days;
            let from = shown.iter().position(|day| day >= first)?;
            let to = shown.iter().rposition(|day| day <= last)?;
            (from <= to).then_some((from, to - from + 1))
        });
        let place = |first: usize, span: usize, lane: usize| {
            div()
                .absolute()
                .left(relative(first as f32 / days))
                .w(relative(span as f32 / days))
                .top(px(lane as f32 * BAR))
                .h(px(BAR))
                .pl(px(2.))
                .pr(px(8.))
                .pb(px(2.))
        };
        let mut parts: Vec<AnyElement> = vec![];
        for bar in &self.drawn.laid.bars {
            let body = match self.drawn.things[bar.of] {
                Thing::Event(at) => self.draw_bar(at, cx),
                Thing::Plan(at) => self.draw_plan(at, None, cx),
            };
            parts.push(
                place(bar.first, bar.span, bar.lane)
                    .child(body)
                    .into_any_element(),
            );
        }
        let ghosts = usize::from(ghost.is_some());
        if let Some((first, span)) = ghost {
            parts.push(
                place(first, span, lanes)
                    .child(self.draw_ghost_bar(cx))
                    .into_any_element(),
            );
        }
        let mut rows = vec![0; self.drawn.days.len()];
        for mark in self.drawn.due.iter().filter(|mark| mark.minutes.is_none()) {
            // A due date moves by whole days alone.
            let id = self.todos[mark.todo].id.clone();
            let shift = self.pulled_due(&id).map_or(0, |(days, _)| days);
            let day = (mark.day as i32 + shift).clamp(0, rows.len() as i32 - 1) as usize;
            let lane = lanes + ghosts + rows[day];
            rows[day] += 1;
            parts.push(
                place(day, 1, lane)
                    .child(self.draw_due(mark.todo, cx))
                    .into_any_element(),
            );
        }
        let all = lanes + ghosts + rows.into_iter().max().unwrap_or(0);
        let lines = (1..self.drawn.days.len()).map(|day| {
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .left(relative(day as f32 / days))
                .w(px(1.))
                .bg(paint.outline_variant)
        });
        let height = all.max(1) as f32 * BAR + 4.;
        row()
            .flex_none()
            .items_stretch()
            .child(
                row()
                    .w(px(GUTTER))
                    .flex_none()
                    .justify_end()
                    .items_start()
                    .pt(px(4.))
                    .pr(px(8.))
                    .text_size(px(10.))
                    .text_color(paint.on_surface_variant)
                    .child(cx.text("calendar.allDay")),
            )
            .child(
                div()
                    .id("long")
                    .flex_1()
                    .max_h(px(6. * BAR + 4.))
                    .overflow_y_scroll()
                    .child(
                        div()
                            .id("long-days")
                            .role(Role::Grid)
                            .aria_label(cx.text("calendar.allDayRow"))
                            .relative()
                            .h(px(height))
                            .child(self.note(|places| &places.long))
                            .children(lines)
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                                    this.press_days(event.position, cx);
                                }),
                            )
                            .children(parts)
                            .named("long"),
                    ),
            )
    }

    fn draw_ghost_bar(&self, cx: &Context<Self>) -> Div {
        let paint = cx.paint();
        row()
            .size_full()
            .px(px(8.))
            .rounded(px(6.))
            .bg(paint.primary)
            .text_color(paint.on_primary)
            .text_size(px(12.))
            .child(div().truncate().child(self.ghost_title(cx)))
            .relative()
            .named("ghost")
    }
    pub(crate) fn ghost_title(&self, cx: &Context<Self>) -> SharedString {
        match &self.ghost_title {
            Some(title) if !title.is_empty() => title.clone(),
            _ => cx.text("calendar.noTitle"),
        }
    }

    fn draw_gutter(&self, cx: &Context<Self>) -> Div {
        let paint = cx.paint();
        div()
            .relative()
            .w(px(GUTTER))
            .flex_none()
            .children((1..24).map(|hour| {
                row()
                    .absolute()
                    .right(px(8.))
                    .top(tall(hour * 60) - px(8.))
                    .h(px(16.))
                    .text_size(px(10.))
                    .text_color(paint.on_surface_variant)
                    .child(cx.clock().hour(hour as i8))
            }))
    }

    fn draw_days(&mut self, ghost: Option<&Ghost>, cx: &mut Context<Self>) -> Stateful<Div> {
        let paint = cx.paint();
        let clock = cx.clock();
        let now = clock.now();
        let count = self.drawn.days.len();
        let mut days: Vec<Vec<AnyElement>> = (0..count).map(|_| vec![]).collect();
        for block in &self.drawn.busy {
            days[block.day].push(
                div()
                    .absolute()
                    .left_0()
                    .right(px(8.))
                    .top(tall(block.top))
                    .h(tall(block.bottom - block.top) - px(2.))
                    .px(px(6.))
                    .py(px(2.))
                    .rounded(px(6.))
                    .overflow_hidden()
                    .bg(paint.surface_container_high)
                    .text_color(paint.on_surface_variant)
                    .text_size(px(11.))
                    .child(block.who.clone())
                    .named(format!("busy {}", block.who))
                    .into_any_element(),
            );
        }
        let placed = |block: &Block, top: i32, height: i32| {
            let share = 1. / block.columns as f32;
            div()
                .absolute()
                .left(relative(block.column as f32 * share))
                .w(relative(share))
                .pr(px(1.))
                .top(tall(top))
                .h(tall(height) - px(2.))
        };
        for block in &self.drawn.laid.blocks {
            let part = match self.drawn.things.get(block.of) {
                Some(Thing::Event(at)) => placed(block, block.top, block.bottom - block.top)
                    .child(self.draw_event(*at, block, cx)),
                Some(Thing::Plan(at)) => placed(block, block.top, block.bottom - block.top)
                    .child(self.draw_plan(*at, Some(block), cx)),
                None => {
                    let timed = self.drawn.due.iter().filter(|mark| mark.minutes.is_some());
                    let Some(mark) = timed.skip(block.of - self.drawn.things.len()).next() else {
                        continue;
                    };
                    let id = &self.todos[mark.todo].id;
                    let (days_on, later) = self.pulled_due(id).unwrap_or_default();
                    let at = mark.minutes.unwrap_or_default() + later;
                    let day = (block.day as i32 + days_on).clamp(0, count as i32 - 1) as usize;
                    let line = div()
                        .absolute()
                        .left_0()
                        .right(px(8.))
                        .top(tall(at))
                        .h(px(2.))
                        .bg(todo_color());
                    days[day].push(line.into_any_element());
                    let label = placed(block, label_of(at).0, block.bottom - block.top)
                        .child(self.draw_due(mark.todo, cx));
                    days[day].push(label.into_any_element());
                    continue;
                }
            };
            days[block.day].push(part.into_any_element());
        }
        if let Some(Ghost::Hours { day, start, end }) = ghost {
            // What is moved past midnight is drawn on both days.
            for (at, date) in self.drawn.days.iter().enumerate() {
                let shift = layout::days_between(*day, *date) * DAY;
                let (top, bottom) = ((start - shift).max(0), (end - shift).min(DAY));
                if top < bottom {
                    days[at].push(self.draw_ghost(*day, *start, *end, top, bottom, cx));
                }
            }
        }
        let columns: Vec<_> = days
            .into_iter()
            .enumerate()
            .map(|(at, parts)| {
                let date = self.drawn.days[at];
                let line = (date == now.date()).then(|| {
                    let minutes = i32::from(now.hour()) * 60 + i32::from(now.minute());
                    div()
                        .absolute()
                        .left(px(-5.))
                        .right_0()
                        .top(tall(minutes) - px(5.))
                        .h(px(10.))
                        .child(
                            div()
                                .absolute()
                                .left(px(5.))
                                .right_0()
                                .top(px(4.))
                                .h(px(2.))
                                .bg(paint.error),
                        )
                        .child(div().size(px(10.)).rounded_full().bg(paint.error))
                        .named("now")
                });
                div()
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .border_l_1()
                    .border_color(paint.outline_variant)
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .bottom_0()
                            .left_0()
                            .right(px(8.))
                            .children(parts),
                    )
                    .children(line)
                    .named(format!("day {date}"))
            })
            .collect();
        let lines = (1..24).map(|hour| {
            div()
                .absolute()
                .left_0()
                .right_0()
                .top(tall(hour * 60))
                .h(px(1.))
                .bg(paint.outline_variant)
        });
        row()
            .id("days")
            .role(Role::Grid)
            .aria_label(cx.text("calendar.timeGrid"))
            .relative()
            .items_stretch()
            .flex_1()
            .h_full()
            .child(self.note(|places| &places.hours))
            .children(lines)
            .children(columns)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    this.press_hours(event.position, cx);
                }),
            )
    }

    fn draw_ghost(
        &self,
        day: jiff::civil::Date,
        start: i32,
        end: i32,
        top: i32,
        bottom: i32,
        cx: &Context<Self>,
    ) -> AnyElement {
        let paint = cx.paint();
        let time = |minutes| layout::at_minutes(day, minutes).time();
        let when = cx.clock().times(time(start), time(end));
        let short = bottom - top < 45;
        column()
            .absolute()
            .left_0()
            .right_0()
            .top(tall(top))
            .h(tall(bottom - top) - px(2.))
            .px(px(6.))
            .py(px(if short { 0. } else { 3. }))
            .rounded(px(6.))
            .overflow_hidden()
            .bg(paint.primary.opacity(0.92))
            .text_color(paint.on_primary)
            .text_size(px(12.))
            .shadow_md()
            .when(!short && self.drag.is_none(), |ghost| {
                ghost.child(div().truncate().child(self.ghost_title(cx)))
            })
            .child(div().truncate().text_size(px(11.)).child(when))
            .named("ghost")
            .into_any_element()
    }
}
