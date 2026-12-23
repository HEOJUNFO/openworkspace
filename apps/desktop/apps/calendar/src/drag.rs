//! Dragging over the days: out of nothing it makes an event, and what is there it moves or makes longer. It goes by
//! quarters of an hour, and by whole days above the hours and in the month.

use crate::{
    Calendar, Thing,
    calls::work_in,
    hours::HOUR,
    layout::{self, Placed, SHORTEST, add_days, minutes_from},
    model::{instant, iso, local, plan_of},
};
use gpui::{
    AnyElement, Bounds, Context, MouseButton, MouseMoveEvent, MouseUpEvent, Pixels, Point, Window,
    canvas, prelude::*, px,
};
use jiff::{
    civil::{Date, DateTime},
    tz::TimeZone,
};
use ows_api::{
    calendar::{EventGet, EventGetInput, EventUpdate, EventUpdateInput, event_create::Time},
    todos::{ItemSchedule, ItemScheduleInput, ItemUpdate, ItemUpdateInput},
};
use ows_ui::{
    Answer, Calls, Words,
    parts::{toast, toast_problem},
};

/// How far the pointer goes before it is a drag and no longer a click.
const FAR: f32 = 5.;

/// The place of an event that is being made: hours of a day, or whole days.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Ghost {
    Hours { day: Date, start: i32, end: i32 },
    Days { first: Date, last: Date },
}

/// What the pointer holds, by its id: the days may be read again while it does.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Held {
    Event(String),
    Plan(String),
    Due(String),
}
#[derive(Clone, Debug, PartialEq)]
enum What {
    /// Hours, from a minute of a day.
    Hours { day: usize, from: i32 },
    /// Whole days, above the hours or in the month.
    Days { day: usize },
    /// Something that is there; `longer` is its end alone.
    Held { held: Held, longer: bool },
}
pub(crate) struct Drag {
    what: What,
    from: Point<Pixels>,
    at: Point<Pixels>,
    far: bool,
}

impl Calendar {
    /// The day a place of the window is on, among those that are shown side by side.
    fn day_at(&self, bounds: Bounds<Pixels>, x: Pixels) -> usize {
        let days = self.drawn.days.len().max(1);
        let part = (x - bounds.left()) / bounds.size.width.max(px(1.));
        ((part * days as f32).floor().max(0.) as usize).min(days - 1)
    }
    fn minute_at(&self, y: Pixels) -> f32 {
        f32::from(y - self.places.hours.get().top()) / HOUR * 60.
    }
    /// The day of a month's cell.
    fn cell_at(&self, at: Point<Pixels>) -> usize {
        let bounds = self.places.month.get();
        let across = self.month_columns();
        let days = self.drawn.days.len().max(1);
        let rows = days.div_ceil(across);
        let part = |at: Pixels, from: Pixels, size: Pixels, count: usize| {
            let part = f32::from(at - from) / f32::from(size).max(1.) * count as f32;
            (part.floor().max(0.) as usize).min(count - 1)
        };
        let column = part(at.x, bounds.left(), bounds.size.width, across);
        let row = part(at.y, bounds.top(), bounds.size.height, rows);
        (row * across + column).min(days - 1)
    }

    pub(crate) fn press_hours(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) {
        let what = What::Hours {
            day: self.day_at(self.places.hours.get(), at.x),
            from: layout::snap(self.minute_at(at.y)),
        };
        self.press(what, at, cx);
    }
    pub(crate) fn press_days(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) {
        let day = if self.view.has_hours() {
            self.day_at(self.places.long.get(), at.x)
        } else {
            self.cell_at(at)
        };
        self.press(What::Days { day }, at, cx);
    }
    pub(crate) fn press_thing(
        &mut self,
        held: Held,
        longer: bool,
        at: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        self.press(What::Held { held, longer }, at, cx);
    }
    fn press(&mut self, what: What, at: Point<Pixels>, cx: &mut Context<Self>) {
        self.dragged = false;
        self.drag = Some(Drag {
            what,
            from: at,
            at,
            far: false,
        });
        cx.notify();
    }

    /// Hears the pointer wherever it goes while something is dragged.
    pub(crate) fn draw_drag(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        self.drag.as_ref()?;
        let this = cx.entity();
        let heard = canvas(
            |_, _, _| {},
            move |_, _, window, _| {
                let moving = this.clone();
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                    if phase.bubble() {
                        moving.update(cx, |this, cx| this.pull(event.position, cx));
                    }
                });
                window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                    if phase.bubble() && event.button == MouseButton::Left {
                        this.update(cx, |this, cx| this.let_go(window, cx));
                    }
                });
            },
        );
        Some(heard.absolute().size_0().into_any_element())
    }

    fn pull(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) {
        let Some(drag) = &mut self.drag else { return };
        drag.at = at;
        let way = at - drag.from;
        drag.far |= f32::from(way.x).hypot(f32::from(way.y)) >= FAR;
        // At the edge of the hours the day moves on under the pointer.
        if drag.far && self.view.has_hours() && !matches!(drag.what, What::Days { .. }) {
            let view = self.hours.bounds();
            let by = if at.y > view.bottom() - px(12.) {
                px(-14.)
            } else if at.y < view.top() + px(12.) {
                px(14.)
            } else {
                px(0.)
            };
            let mut offset = self.hours.offset();
            offset.y = (offset.y + by).clamp(-self.hours.max_offset().y, px(0.));
            self.hours.set_offset(offset);
        }
        cx.notify();
    }

    /// What is under way, as it would be if the pointer let go now.
    pub(crate) fn shown_ghost(&self, cx: &gpui::App) -> Option<Ghost> {
        let Some(drag) = &self.drag else {
            return self.ghost.clone();
        };
        let days = &self.drawn.days;
        match &drag.what {
            What::Hours { day, from } => {
                let (start, end) = if drag.far {
                    let at = layout::snap(self.minute_at(drag.at.y));
                    layout::stretch(*from, at, SHORTEST)
                } else {
                    (from / 30 * 30, from / 30 * 30 + 60)
                };
                Some(Ghost::Hours {
                    day: days[*day],
                    start: start.min(23 * 60),
                    end: end.min(layout::DAY),
                })
            }
            What::Days { day } => {
                let at = if self.view.has_hours() {
                    self.day_at(self.places.long.get(), drag.at.x)
                } else {
                    self.cell_at(drag.at)
                };
                Some(Ghost::Days {
                    first: days[*day.min(&at)],
                    last: days[*day.max(&at)],
                })
            }
            What::Held { held, .. } if drag.far => {
                let zone = Self::zone(cx);
                let (days, minutes, longer) = self.pulled(drag);
                match held {
                    Held::Event(_) | Held::Plan(_) => {
                        let placed = self.placed_of(held)?;
                        let (start, end) = moved(placed, &zone, days, minutes, longer);
                        Some(Ghost::Hours {
                            day: start.date(),
                            start: minutes_from(start.date(), start),
                            end: minutes_from(start.date(), end),
                        })
                    }
                    Held::Due(_) => None,
                }
            }
            What::Held { .. } => None,
        }
    }
    pub(crate) fn is_held(&self, one: &Held) -> bool {
        self.drag.as_ref().is_some_and(|drag| {
            drag.far && matches!(&drag.what, What::Held { held, .. } if held == one)
        })
    }
    /// How far a due mark was pulled: days, and minutes.
    pub(crate) fn pulled_due(&self, id: &str) -> Option<(i32, i32)> {
        let drag = self.drag.as_ref().filter(|drag| drag.far)?;
        let What::Held { held, .. } = &drag.what else {
            return None;
        };
        let (days, minutes, _) = self.pulled(drag);
        (*held == Held::Due(id.to_owned())).then_some((days, minutes))
    }

    /// Days, minutes, and minutes of the end alone.
    fn pulled(&self, drag: &Drag) -> (i32, i32, i32) {
        let way = drag.at - drag.from;
        let minutes = (f32::from(way.y) / HOUR * 4.).round() as i32 * 15;
        if matches!(drag.what, What::Held { longer: true, .. }) {
            return (0, 0, minutes);
        }
        let hours = self.places.hours.get();
        let days = self.day_at(hours, drag.at.x) as i32 - self.day_at(hours, drag.from.x) as i32;
        (days, minutes, 0)
    }

    fn placed_of(&self, held: &Held) -> Option<&Placed> {
        let at = self
            .drawn
            .things
            .iter()
            .position(|thing| match (thing, held) {
                (Thing::Event(at), Held::Event(id)) => self.all()[*at].it.id == *id,
                (Thing::Plan(at), Held::Plan(id)) => self.todos[*at].id == *id,
                _ => false,
            })?;
        Some(&self.drawn.placed[at])
    }

    fn let_go(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let ghost = self.shown_ghost(cx);
        let Some(drag) = self.drag.take() else { return };
        self.dragged = drag.far;
        cx.notify();
        match &drag.what {
            What::Hours { .. } | What::Days { .. } => {
                if let Some(ghost) = ghost {
                    self.begin(ghost, drag.at, window, cx);
                }
            }
            What::Held { held, .. } if drag.far => {
                let (days, minutes, longer) = self.pulled(&drag);
                if (days, minutes, longer) != (0, 0, 0) {
                    self.shift(held, days, minutes, longer, window, cx);
                }
            }
            What::Held { .. } => {}
        }
    }

    /// Moves what is there by days and minutes, or its end alone, and tells the server.
    pub(crate) fn shift(
        &mut self,
        held: &Held,
        days: i32,
        minutes: i32,
        longer: i32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match held {
            Held::Event(id) => self.shift_event(id, days, minutes, longer, window, cx),
            Held::Plan(id) => self.shift_plan(id, days, minutes, longer, window, cx),
            Held::Due(id) => self.shift_due(id, days, minutes, window, cx),
        }
    }

    fn shift_event(
        &mut self,
        id: &str,
        days: i32,
        minutes: i32,
        longer: i32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let zone = Self::zone(cx);
        let Some(one) = self
            .events
            .ready_mut()
            .and_then(|events| events.iter_mut().find(|one| one.it.id == id))
        else {
            return;
        };
        let (start, end) = moved(&one.placed, &zone, days, minutes, longer);
        // It stands in its new place at once. The server's answer puts it right.
        one.placed.start = instant(start, &zone);
        one.placed.end = instant(end, &zone);
        let (from, to) = (one.placed.start, one.placed.end);
        let event = one.it.event.clone();
        self.arrange(cx);
        work_in(
            cx,
            window,
            move |api| {
                let whole = api.call::<EventGet>(&EventGetInput {
                    event: event.clone(),
                })?;
                // An event keeps the zone it was planned in.
                let own = whole.time.time_zone.as_deref();
                let there = own.and_then(|name| TimeZone::get(name).ok());
                let there = there.unwrap_or(zone);
                api.call::<EventUpdate>(&EventUpdateInput {
                    event,
                    expected_version: whole.version,
                    time: Some(Time {
                        kind: "zoned".into(),
                        start: local(there.to_datetime(from)),
                        end: local(there.to_datetime(to)),
                        time_zone: Some(there.iana_name().unwrap_or("UTC").into()),
                        dst: None,
                    }),
                    ..Default::default()
                })
                .map(|_| ())
            },
            |this, answer, window, cx| {
                this.was_moved(answer, "calendar.eventMoved", window, cx);
            },
        );
    }

    fn shift_plan(
        &mut self,
        id: &str,
        days: i32,
        minutes: i32,
        longer: i32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let zone = Self::zone(cx);
        let Some(item) = self.todos.iter_mut().find(|item| item.id == id) else {
            return;
        };
        let (Some(placed), Some(planned)) = (plan_of(item), item.planned.as_mut()) else {
            return;
        };
        let (start, end) = moved(&placed, &zone, days, minutes, longer);
        let (start, end) = (instant(start, &zone), instant(end, &zone));
        (planned.start_at, planned.end_at) = (iso(start), iso(end));
        let there = TimeZone::get(&planned.time_zone).unwrap_or(zone);
        let minute = |at| {
            let at = there.to_datetime(at);
            at.strftime("%Y-%m-%dT%H:%M").to_string()
        };
        let input = ItemScheduleInput {
            item: id.to_owned(),
            start: minute(start),
            end: minute(end),
            time_zone: Some(planned.time_zone.clone()),
            ..Default::default()
        };
        self.arrange(cx);
        cx.call_in::<ItemSchedule>(window, input, |this, answer, window, cx| {
            this.was_moved(answer.map(|_| ()), "calendar.tasks.rescheduled", window, cx);
        });
    }

    fn shift_due(
        &mut self,
        id: &str,
        days: i32,
        minutes: i32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let zone = Self::zone(cx);
        let Some(item) = self.todos.iter_mut().find(|item| item.id == id) else {
            return;
        };
        let Some(due) = item.due.as_mut() else { return };
        let at = due.at.as_ref().and_then(|at| at.parse().ok());
        let (text, there) = match at {
            None => {
                let Ok(date) = due.date.parse::<Date>() else {
                    return;
                };
                due.date = add_days(date, days).to_string();
                (due.date.clone(), None)
            }
            Some(at) => {
                let from = zone.to_datetime(at);
                let day = add_days(from.date(), days);
                let to = layout::at_minutes(day, minutes_from(from.date(), from) + minutes);
                let to = instant(to, &zone);
                due.at = Some(iso(to));
                let own = due.time_zone.as_deref();
                let there = own
                    .and_then(|name| TimeZone::get(name).ok())
                    .unwrap_or(zone);
                let text = there.to_datetime(to).strftime("%Y-%m-%dT%H:%M").to_string();
                (text, there.iana_name().map(str::to_owned))
            }
        };
        let input = ItemUpdateInput {
            item: id.to_owned(),
            due: Some(Some(text)),
            due_time_zone: there,
            ..Default::default()
        };
        self.arrange(cx);
        cx.call_in::<ItemUpdate>(window, input, |this, answer, window, cx| {
            this.was_moved(answer.map(|_| ()), "calendar.tasks.dueMoved", window, cx);
        });
    }

    fn was_moved(
        &mut self,
        answer: Answer<()>,
        said: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match answer {
            Ok(()) => toast(cx.text(said), window, cx),
            Err(error) => toast_problem(&error, window, cx),
        }
        // What was refused goes back to its place.
        self.read_days(cx);
    }
}

/// The wall-clock times of something after a drag.
fn moved(
    placed: &Placed,
    zone: &TimeZone,
    days: i32,
    minutes: i32,
    longer: i32,
) -> (DateTime, DateTime) {
    let times = (zone.to_datetime(placed.start), zone.to_datetime(placed.end));
    layout::moved(times, days, minutes, longer)
}
