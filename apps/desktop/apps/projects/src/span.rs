//! From when until when: two days and two times. Moving the beginning keeps how long it takes.

use gpui::{
    AppContext, Context, Entity, EventEmitter, IntoElement, Render, Subscription, Window, div,
    prelude::*, px,
};
use gpui_component::{
    calendar::Date as Chosen,
    date_picker::{DatePicker, DatePickerEvent, DatePickerState},
};
use jiff::{
    SignedDuration,
    civil::{Date, DateTime, Time},
};
use ows_ui::{
    Named, Words,
    parts::{column, quiet, row},
    pick::time_button,
};

/// Another time is chosen.
pub struct Moved;

pub struct Span {
    /// Said in the names of its fields, so that two of them on one screen can be told apart.
    name: &'static str,
    first: Entity<DatePickerState>,
    last: Entity<DatePickerState>,
    start: Option<Time>,
    end: Option<Time>,
    /// How long something takes that had no time before.
    hours: i64,
    /// What stood here before the last choice: a field that says it changed holds the new day already.
    before: Option<(DateTime, DateTime)>,
    _heard: [Subscription; 2],
}
impl EventEmitter<Moved> for Span {}

/// Where the end goes when the beginning moves.
pub fn moved(before: Option<(DateTime, DateTime)>, start: DateTime, hours: i64) -> DateTime {
    let long = before
        .filter(|(start, end)| end > start)
        .map(|(start, end)| end.duration_since(start));
    let long = long.unwrap_or_else(|| SignedDuration::from_hours(hours));
    start.checked_add(long).unwrap_or(start)
}

impl Span {
    pub fn new(
        name: &'static str,
        value: Option<(DateTime, DateTime)>,
        hours: i64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let first = cx.new(|cx| DatePickerState::new(window, cx));
        let last = cx.new(|cx| DatePickerState::new(window, cx));
        let heard = [
            cx.subscribe_in(
                &first,
                window,
                |this, _, event: &DatePickerEvent, window, cx| {
                    let DatePickerEvent::Change(day) = event;
                    let day = day.start().map(|day| day.date());
                    let time = this.start.unwrap_or(Time::constant(9, 0, 0, 0));
                    this.begin(day.map(|day| day.to_datetime(time)), window, cx);
                },
            ),
            cx.subscribe_in(&last, window, |this, _, _: &DatePickerEvent, _, cx| {
                this.end = this.end.or(Some(Time::constant(18, 0, 0, 0)));
                this.before = this.value(cx);
                cx.emit(Moved);
                cx.notify();
            }),
        ];
        let mut span = Self {
            name,
            first,
            last,
            start: None,
            end: None,
            hours,
            before: None,
            _heard: heard,
        };
        span.set(value, window, cx);
        span
    }
    fn day(state: &Entity<DatePickerState>, cx: &gpui::App) -> Option<Date> {
        state.read(cx).date().start()
    }
    fn begins(&self, cx: &gpui::App) -> Option<DateTime> {
        Some(Self::day(&self.first, cx)?.to_datetime(self.start?))
    }
    fn ends(&self, cx: &gpui::App) -> Option<DateTime> {
        Some(Self::day(&self.last, cx)?.to_datetime(self.end?))
    }
    pub fn value(&self, cx: &gpui::App) -> Option<(DateTime, DateTime)> {
        self.begins(cx)
            .zip(self.ends(cx))
            .filter(|(start, end)| end > start)
    }
    /// Nothing is chosen at all, which is an answer as well.
    pub fn is_empty(&self, cx: &gpui::App) -> bool {
        Self::day(&self.first, cx).is_none() && Self::day(&self.last, cx).is_none()
    }
    pub fn is_wrong(&self, cx: &gpui::App) -> bool {
        !self.is_empty(cx) && self.value(cx).is_none()
    }
    pub fn set(
        &mut self,
        value: Option<(DateTime, DateTime)>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        for (state, day) in [
            (&self.first, value.map(|(start, _)| start.date())),
            (&self.last, value.map(|(_, end)| end.date())),
        ] {
            state.update(cx, |state, cx| {
                state.set_date(Chosen::Single(day), window, cx)
            });
        }
        self.start = value.map(|(start, _)| start.time());
        self.end = value.map(|(_, end)| end.time());
        self.before = value;
        cx.emit(Moved);
        cx.notify();
    }
    pub fn begin(&mut self, start: Option<DateTime>, window: &mut Window, cx: &mut Context<Self>) {
        let value = start.map(|start| (start, moved(self.before, start, self.hours)));
        self.set(value, window, cx);
    }
}
impl Render for Span {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let edge = |last: bool, cx: &mut Context<Self>| {
            let (day, time, label) = if last {
                (&self.last, self.end, "projects.plan.to")
            } else {
                (&self.first, self.start, "projects.plan.from")
            };
            let this = cx.entity().downgrade();
            let choose = move |time: Option<Time>, window: &mut Window, cx: &mut gpui::App| {
                let _ = this.update(cx, |this, cx| {
                    if last {
                        this.end = time;
                        this.before = this.value(cx);
                        cx.emit(Moved);
                        cx.notify();
                    } else if let (Some(day), Some(time)) = (Self::day(&this.first, cx), time) {
                        this.begin(Some(day.to_datetime(time)), window, cx);
                    }
                });
            };
            let end = if last { "end" } else { "start" };
            let id: &'static str = if last { "span-end" } else { "span-start" };
            let none = Some(gpui::SharedString::from("--:--"));
            row()
                .gap(px(6.))
                .child(quiet(cx.text(label), cx).w(px(38.)))
                .child(
                    div()
                        .relative()
                        .w(px(180.))
                        .child(DatePicker::new(day).cleanable(true))
                        .named(format!("{} {end} day", self.name)),
                )
                .child(
                    div()
                        .relative()
                        .child(time_button(id, time, none, choose))
                        .named(format!("{} {end} time", self.name)),
                )
        };
        column()
            .gap(px(8.))
            .child(edge(false, cx))
            .child(edge(true, cx))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::datetime;

    #[test]
    fn moving_the_beginning_keeps_the_length() {
        let start = datetime(2026, 3, 2, 9, 0, 0, 0);
        let end = datetime(2026, 3, 3, 10, 30, 0, 0);
        let later = datetime(2026, 3, 9, 14, 0, 0, 0);
        let until = datetime(2026, 3, 10, 15, 30, 0, 0);
        assert_eq!(moved(Some((start, end)), later, 1), until);
        // Without an end before, it takes as long as such a thing does.
        assert_eq!(moved(None, later, 1), datetime(2026, 3, 9, 15, 0, 0, 0));
        assert_eq!(
            moved(Some((end, start)), later, 2),
            datetime(2026, 3, 9, 16, 0, 0, 0)
        );
    }
}
