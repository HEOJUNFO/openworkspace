//! Finding a time: everyone who is invited has a lane with when they are busy, and the time of the event stands over
//! all of them. A drag draws another, moves it, or pulls an edge.

use crate::{
    hours::noted,
    layout::{DAY, SHORTEST, add_days, snap},
    slot::{Lane, Slot, attendance, meet, minutes_of, openings},
};
use gpui::{
    Bounds, Context, Div, EventEmitter, FocusHandle, KeyDownEvent, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, Pixels, Render, Role, ScrollHandle, SharedString, Window, canvas,
    div, point, prelude::*, px,
};
use gpui_component::{
    Sizable,
    button::{Button, ButtonVariants},
    scroll::ScrollableElement,
};
use jiff::{Timestamp, tz::TimeZone};
use ows_api::calendar::{FreebusyQuery, FreebusyQueryInput, freebusy_query::Calendar as Busy};
use ows_ui::{
    Calls, Named, Paints, When, Words, Workspace,
    parts::{column, icon_button, row, waiting},
    people::person,
    when::offset,
};
use std::{cell::Cell, rc::Rc};

const HOUR: f32 = 44.;
const GUTTER: f32 = 56.;

/// Said when another time was chosen.
pub struct SlotChosen(pub Slot);

#[derive(Clone, Copy, PartialEq)]
enum Pull {
    Draw,
    Move,
    Start,
    End,
}

pub struct Lanes {
    slot: Slot,
    zone: TimeZone,
    people: Vec<(String, String)>,
    /// The event that is changed does not stand in its own way.
    without: Option<String>,
    lanes: Vec<Lane>,
    waiting: bool,
    failed: bool,
    asked: String,
    pull: Option<(Pull, (i32, i32), i32, i32)>,
    bounds: Rc<Cell<Bounds<Pixels>>>,
    scroll: ScrollHandle,
    focus: FocusHandle,
}
impl EventEmitter<SlotChosen> for Lanes {}

impl Lanes {
    pub fn new(
        slot: Slot,
        zone: TimeZone,
        without: Option<String>,
        cx: &mut Context<Self>,
    ) -> Self {
        let this = Self {
            slot,
            zone,
            people: vec![],
            without,
            lanes: vec![],
            waiting: false,
            failed: false,
            asked: String::new(),
            pull: None,
            bounds: Rc::default(),
            scroll: ScrollHandle::new(),
            focus: cx.focus_handle(),
        };
        this.show_time();
        this
    }
    fn show_time(&self) {
        let start = self.range().map_or(9 * 60, |range| range.0);
        let top = (start as f32 / 60. - 2.).max(0.) * HOUR;
        self.scroll.set_offset(point(px(0.), px(-top)));
    }
    fn range(&self) -> Option<(i32, i32)> {
        self.slot.range().filter(|_| !self.slot.all_day)
    }

    /// Takes the time and the guests of the form, and asks who is busy where that is another question.
    pub fn follow(
        &mut self,
        slot: Slot,
        zone: TimeZone,
        guests: Vec<(String, String)>,
        cx: &mut Context<Self>,
    ) {
        let moved = slot.range() != self.slot.range();
        (self.slot, self.zone) = (slot, zone);
        self.people = guests;
        if moved && self.pull.is_none() {
            self.show_time();
        }
        self.read(false, cx);
        cx.notify();
    }

    fn read(&mut self, again: bool, cx: &mut Context<Self>) {
        let me = Workspace::of(cx).me.user.clone();
        let mut people = vec![(me.id, me.name)];
        for one in &self.people {
            if !people.iter().any(|known| known.0 == one.0) {
                people.push(one.clone());
            }
        }
        // Only people of the organization have a calendar that can be asked.
        let asked: Vec<_> = people
            .iter()
            .map(|(id, _)| id.clone())
            .filter(|id| !id.contains(':') && !id.contains('@'))
            .collect();
        let day = self.slot.first;
        let at = |day| crate::model::iso(crate::model::instant(day, &self.zone));
        let (from, to) = (at(day.at(0, 0, 0, 0)), at(add_days(day, 2).at(0, 0, 0, 0)));
        let question = format!("{from} {to} {}", asked.join(" "));
        if question == self.asked && !again {
            self.lanes
                .retain(|lane| people.iter().any(|(id, _)| *id == lane.id));
            return;
        }
        self.asked = question.clone();
        (self.waiting, self.failed) = (true, false);
        let input = FreebusyQueryInput {
            people: Some(asked),
            calendars: None,
            from,
            to,
            time_zone: self.zone.iana_name().map(str::to_owned),
            exclude_event_id: self.without.clone(),
        };
        cx.call::<FreebusyQuery>(input, move |this, answer, _| {
            if this.asked != question {
                return;
            }
            this.waiting = false;
            this.failed = answer.is_err();
            let known = answer.map(|answer| answer.calendars).unwrap_or_default();
            this.lanes = people
                .into_iter()
                .map(|(id, name)| {
                    let one = known.iter().find(|one| one.person.as_ref() == Some(&id));
                    let busy = one.and_then(|one| this.busy_of(one));
                    Lane { id, name, busy }
                })
                .collect();
        });
    }
    fn busy_of(&self, one: &Busy) -> Option<Vec<(i32, i32)>> {
        let at = |text: &str| text.parse::<Timestamp>().ok();
        let spans = one.busy.as_ref()?.iter();
        let spans = spans.filter_map(|span| Some((at(&span.start)?, at(&span.end)?)));
        Some(minutes_of(spans, self.slot.first, &self.zone))
    }

    fn choose(&mut self, slot: Slot, cx: &mut Context<Self>) {
        self.slot = slot;
        cx.emit(SlotChosen(slot));
        cx.notify();
    }
    fn turn(&mut self, days: i32, cx: &mut Context<Self>) {
        let slot = Slot {
            first: add_days(self.slot.first, days),
            last: add_days(self.slot.last, days),
            ..self.slot
        };
        self.choose(slot, cx);
        self.read(false, cx);
    }

    /// Who is busy at the chosen time, in one line.
    pub fn summary(&self, cx: &mut Context<Self>) -> Option<Div> {
        let paint = cx.paint();
        let range = self.slot.range()?;
        if self.lanes.is_empty() {
            return None;
        }
        let (conflicts, free, unknown) = attendance(&self.lanes, range);
        let say = |id: &str, count: usize| cx.text_with(id, &[("count", count.into())]);
        Some(
            row()
                .flex_wrap()
                .gap(px(10.))
                .text_size(px(12.))
                .child(
                    div()
                        .text_color(if conflicts.is_empty() {
                            paint.success
                        } else {
                            paint.error
                        })
                        .child(say("calendar.lanes.conflicts", conflicts.len())),
                )
                .child(div().child(say("calendar.lanes.free", free)))
                .children((unknown > 0).then(|| {
                    div()
                        .text_color(paint.on_surface_variant)
                        .child(say("calendar.lanes.unknown", unknown))
                }))
                .children(self.failed.then(|| {
                    Button::new("retry-lanes")
                        .link()
                        .xsmall()
                        .label(cx.text("calendar.lanes.retry"))
                        .on_click(cx.listener(|this, _, _, cx| this.read(true, cx)))
                }))
                .relative()
                .named("availability"),
        )
    }

    fn minute(&self, y: Pixels) -> i32 {
        snap(f32::from(y - self.bounds.get().top()) / HOUR * 60.)
    }
    fn press(&mut self, pull: Pull, at: Pixels, cx: &mut Context<Self>) {
        let at = self.minute(at).min(DAY - SHORTEST);
        let now = self.range().unwrap_or((at, at + 60));
        self.pull = Some((pull, now, at, at));
        cx.notify();
    }
    /// The time a drag comes to.
    fn pulled(&self) -> Option<(i32, i32)> {
        let (pull, (start, end), from, at) = self.pull?;
        Some(match pull {
            Pull::Start => (at.min(end - SHORTEST).clamp(0, DAY - SHORTEST), end),
            Pull::End => (start, at.max(start + SHORTEST)),
            Pull::Move => {
                let begins = (start + at - from).clamp(0, DAY - SHORTEST);
                (begins, begins + end - start)
            }
            Pull::Draw if at == from => (from, from + end - start),
            Pull::Draw => (from.min(at), from.max(at)),
        })
    }

    fn draw_lane(
        &self,
        at: usize,
        lane: &Lane,
        range: Option<(i32, i32)>,
        cx: &Context<Self>,
    ) -> Div {
        let paint = cx.paint();
        let clock = cx.clock();
        let say = |minutes: i32| crate::layout::at_minutes(self.slot.first, minutes).time();
        let blocks: Vec<_> = lane
            .busy
            .iter()
            .flatten()
            .filter_map(|(start, end)| {
                let (top, bottom) = ((*start).max(0), (*end).min(DAY));
                let clash = range.is_some_and(|range| meet((*start, *end), range));
                (top < bottom).then(|| {
                    div()
                        .absolute()
                        .left(px(2.))
                        .right(px(2.))
                        .top(px(top as f32 / 60. * HOUR))
                        .h(px((bottom - top) as f32 / 60. * HOUR - 1.))
                        .px(px(5.))
                        .rounded(px(5.))
                        .overflow_hidden()
                        .text_size(px(10.))
                        .map(|block| {
                            if clash {
                                block
                                    .bg(paint.error_container)
                                    .text_color(paint.on_error_container)
                            } else {
                                block
                                    .bg(paint.surface_container_high)
                                    .text_color(paint.on_surface_variant)
                            }
                        })
                        .child(clock.times(say(*start), say(*end)))
                })
            })
            .collect();
        div()
            .relative()
            .flex_1()
            .min_w(px(110.))
            .h_full()
            .when(at > 0, |lane| {
                lane.border_l_1().border_color(paint.outline_variant)
            })
            .when(lane.busy.is_none() && !self.waiting, |lane| {
                lane.bg(paint.surface_container.opacity(0.6))
            })
            .children(blocks)
    }

    fn draw_person(&self, lane: &Lane, range: Option<(i32, i32)>, cx: &Context<Self>) -> Div {
        let paint = cx.paint();
        let state = range
            .filter(|_| !self.waiting)
            .map(|range| match &lane.busy {
                None => ("calendar.lanes.state.unknown", paint.on_surface_variant),
                Some(busy) if busy.iter().any(|busy| meet(*busy, range)) => {
                    ("calendar.lanes.state.conflict", paint.error)
                }
                Some(_) => ("calendar.lanes.state.free", paint.success),
            });
        row()
            .flex_1()
            .min_w(px(110.))
            .gap(px(6.))
            .px(px(6.))
            .py(px(6.))
            .child(person(&lane.id, lane.name.clone(), None, 24., cx))
            .child(
                column()
                    .min_w_0()
                    .child(div().truncate().text_size(px(12.)).child(lane.name.clone()))
                    .children(state.map(|(id, ink)| {
                        div().text_size(px(11.)).text_color(ink).child(cx.text(id))
                    })),
            )
            .relative()
            .named(format!("lane {}", lane.name))
    }

    fn draw_band(&self, (start, end): (i32, i32), cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let bottom = end.min(DAY);
        let edge = |pull: Pull| {
            div()
                .absolute()
                .left_0()
                .right_0()
                .h(px(8.))
                .cursor_ns_resize()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                        cx.stop_propagation();
                        this.press(pull, event.position.y, cx);
                    }),
                )
        };
        div()
            .absolute()
            .left_0()
            .right_0()
            .top(px(start as f32 / 60. * HOUR))
            .h(px((bottom - start).max(SHORTEST) as f32 / 60. * HOUR))
            .rounded(px(6.))
            .border_2()
            .border_color(paint.primary)
            .bg(paint.primary.opacity(0.12))
            .cursor_grab()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    this.press(Pull::Move, event.position.y, cx);
                }),
            )
            .child(edge(Pull::Start).top_0())
            .children((end <= DAY).then(|| edge(Pull::End).bottom_0()))
            .named("band")
    }

    fn draw_heard(&self, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        self.pull?;
        let this = cx.entity();
        let heard = canvas(
            |_, _, _| {},
            move |_, _, window, _| {
                let moving = this.clone();
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                    if phase.bubble() {
                        moving.update(cx, |this, cx| {
                            let at = this.minute(event.position.y);
                            if let Some(pull) = &mut this.pull {
                                pull.3 = at;
                            }
                            cx.notify();
                        });
                    }
                });
                window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                    if phase.bubble() && event.button == MouseButton::Left {
                        this.update(cx, |this, cx| {
                            if let Some(range) = this.pulled() {
                                this.pull = None;
                                this.choose(Slot::of(this.slot.first, range), cx);
                            }
                        });
                    }
                });
            },
        );
        Some(heard.absolute().size_0())
    }

    fn key(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let by = match event.keystroke.key.as_str() {
            "up" => -SHORTEST,
            "down" => SHORTEST,
            _ => return,
        };
        cx.stop_propagation();
        let (start, end) = self.range().unwrap_or((9 * 60, 10 * 60));
        let range = if event.keystroke.modifiers.shift {
            (start, (end + by).max(start + SHORTEST))
        } else {
            let begins = (start + by).clamp(0, DAY - SHORTEST);
            (begins, begins + end - start)
        };
        self.choose(Slot::of(self.slot.first, range), cx);
    }

    fn draw_openings(&self, cx: &mut Context<Self>) -> Option<Div> {
        let clock = cx.clock();
        let now = clock.now().timestamp().to_zoned_datetime(self.zone.clone());
        let earliest = match self.slot.first.cmp(&now.date()) {
            std::cmp::Ordering::Less => DAY,
            std::cmp::Ordering::Equal => i32::from(now.hour()) * 60 + i32::from(now.minute()),
            std::cmp::Ordering::Greater => 0,
        };
        let free = openings(&self.lanes, self.range()?, earliest);
        if free.is_empty() {
            return None;
        }
        let buttons: Vec<_> = free
            .into_iter()
            .enumerate()
            .map(|(at, range)| {
                let slot = Slot::of(self.slot.first, range);
                Button::new(("opening", at))
                    .outline()
                    .xsmall()
                    .label(clock.times(slot.start, slot.end))
                    .on_click(cx.listener(move |this, _, _, cx| this.choose(slot, cx)))
                    .named(format!("opening {at}"))
            })
            .collect();
        Some(
            row()
                .flex_wrap()
                .gap(px(6.))
                .text_size(px(12.))
                .child(cx.text("calendar.lanes.suggestions"))
                .children(buttons),
        )
    }
}

impl Render for Lanes {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let range = self.pulled().or(self.range());
        let clock = cx.clock();
        let midnight = crate::model::instant(self.slot.first.at(0, 0, 0, 0), &self.zone);
        let zone = SharedString::from(offset(&self.zone, midnight));
        let period = range.map(|range| {
            let slot = Slot::of(self.slot.first, range);
            clock.times(slot.start, slot.end)
        });
        let day = clock.day_of(self.slot.first);
        let hours: Vec<_> = (1..24)
            .map(|hour| {
                row()
                    .absolute()
                    .right(px(6.))
                    .top(px(hour as f32 * HOUR - 8.))
                    .h(px(16.))
                    .text_size(px(10.))
                    .text_color(paint.on_surface_variant)
                    .child(clock.hour(hour as i8))
            })
            .collect();
        let head = row()
            .gap(px(4.))
            .child(
                icon_button(
                    "lanes-before",
                    "chevron_left",
                    cx.text("calendar.previous.day"),
                )
                .small()
                .on_click(cx.listener(|this, _, _, cx| this.turn(-1, cx)))
                .named("lanes-before"),
            )
            .child(div().child(day))
            .child(
                icon_button("lanes-after", "chevron_right", cx.text("calendar.next.day"))
                    .small()
                    .on_click(cx.listener(|this, _, _, cx| this.turn(1, cx)))
                    .named("lanes-after"),
            )
            .children(
                period.map(|period| div().px(px(8.)).text_color(paint.primary).child(period)),
            );
        let people: Vec<_> = self
            .lanes
            .iter()
            .map(|lane| self.draw_person(lane, range, cx))
            .collect();
        let lanes: Vec<_> = self
            .lanes
            .iter()
            .enumerate()
            .map(|(at, lane)| self.draw_lane(at, lane, range, cx))
            .collect();
        let bounds = self.bounds.clone();
        let ring = paint.primary;
        let lines = (1..24).map(|hour| {
            div()
                .absolute()
                .left_0()
                .right_0()
                .top(px(hour as f32 * HOUR))
                .h(px(1.))
                .bg(paint.outline_variant)
        });
        let grid = div()
            .id("lanes-grid")
            .role(Role::Grid)
            .aria_label(cx.text("calendar.lanes.move"))
            .track_focus(&self.focus)
            .tab_index(0)
            .focus_visible(|grid| grid.border_1().border_color(ring))
            .on_key_down(cx.listener(Self::key))
            .relative()
            .flex_1()
            .h_full()
            .child(noted(move |at| bounds.set(at)))
            .children(lines)
            .child(row().items_stretch().size_full().children(lanes))
            .children(range.map(|range| self.draw_band(range, cx)))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, window, cx| {
                    window.focus(&this.focus, cx);
                    this.press(Pull::Draw, event.position.y, cx);
                }),
            )
            .named("lanes-grid");
        column()
            .size_full()
            .gap(px(6.))
            .child(head)
            .children(self.summary(cx))
            .children(self.draw_openings(cx))
            .child(if self.waiting && self.lanes.is_empty() {
                waiting(cx).into_any_element()
            } else {
                column()
                    .flex_1()
                    .min_h_0()
                    .border_1()
                    .border_color(paint.outline_variant)
                    .rounded(px(8.))
                    .overflow_hidden()
                    .child(
                        row()
                            .flex_none()
                            .border_b_1()
                            .border_color(paint.outline_variant)
                            .child(
                                row()
                                    .w(px(GUTTER))
                                    .flex_none()
                                    .justify_center()
                                    .text_size(px(10.))
                                    .text_color(paint.on_surface_variant)
                                    .child(zone),
                            )
                            .children(people),
                    )
                    .child(
                        div()
                            .relative()
                            .flex_1()
                            .min_h_0()
                            .child(
                                div()
                                    .id("lanes")
                                    .size_full()
                                    .overflow_y_scroll()
                                    .track_scroll(&self.scroll)
                                    .child(
                                        row()
                                            .items_stretch()
                                            .h(px(24. * HOUR))
                                            .child(
                                                div()
                                                    .relative()
                                                    .w(px(GUTTER))
                                                    .flex_none()
                                                    .children(hours),
                                            )
                                            .child(grid),
                                    ),
                            )
                            .vertical_scrollbar(&self.scroll),
                    )
                    .into_any_element()
            })
            .children(self.draw_heard(cx))
    }
}
