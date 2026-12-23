//! The hours someone offers: periods of a day, for every week and for single days.

use crate::times::time_field;
use gpui::{Context, Div, Entity, EventEmitter, Render, Window, prelude::*, px};
use gpui_component::time_field::{TimeField, TimeFieldEvent, TimeFieldState};
use jiff::civil::{Date, Time};
use ows_ui::{Named, parts::row};

/// The times of one day, from and to, in minutes from midnight.
pub type Spans = Vec<(i64, i64)>;

/// From nine to five, unless the person says otherwise.
pub const WORKDAY: (i64, i64) = (540, 1020);
const DAY: i64 = 1440;

/// Another period for a day that has some: an hour after the last one, or in the first gap where a day ends late.
pub fn another(periods: &[(i64, i64)]) -> Option<(i64, i64)> {
    let mut periods = periods.to_vec();
    periods.sort_unstable();
    let Some((_, end)) = periods.last() else {
        return Some(WORKDAY);
    };
    if *end <= DAY - 60 {
        let start = (end + 60).min(DAY - 60);
        return Some((start, start + 60));
    }
    let mut free = 0;
    for (start, end) in periods {
        if start > free {
            let begin = free.max(WORKDAY.0.min(start - 60));
            return Some((begin, start.min(begin + 60)));
        }
        free = free.max(end);
    }
    (free < DAY).then_some((free, DAY))
}

/// Whether each period ends after it begins and none lies over another.
pub fn sound(periods: &[(i64, i64)]) -> bool {
    let mut periods = periods.to_vec();
    periods.sort_unstable();
    periods.iter().all(|(start, end)| start < end)
        && periods.windows(2).all(|pair| pair[0].1 <= pair[1].0)
}

/// Which hours are offered on a day: its own where it has some, else those of its weekday.
pub fn on_day(day: Date, week: &[Spans], own: &[(Date, Spans)]) -> Spans {
    match own.iter().find(|(date, _)| *date == day) {
        Some((_, periods)) => periods.clone(),
        None => week[day.weekday().to_monday_zero_offset() as usize].clone(),
    }
}

/// Two fields for the hours a period begins and ends at.
pub struct Period {
    start: Entity<TimeFieldState>,
    end: Entity<TimeFieldState>,
    value: (i64, i64),
}
pub struct PeriodChanged;
impl EventEmitter<PeriodChanged> for Period {}
impl Period {
    pub fn new(value: (i64, i64), window: &mut Window, cx: &mut Context<Self>) -> Self {
        let time = |minutes: i64| {
            let minutes = minutes.rem_euclid(DAY);
            Time::new((minutes / 60) as i8, (minutes % 60) as i8, 0, 0).unwrap_or(Time::midnight())
        };
        let start = time_field(time(value.0), window, cx);
        let end = time_field(time(value.1), window, cx);
        let minutes = |time: Time| i64::from(time.hour()) * 60 + i64::from(time.minute());
        cx.subscribe(&start, move |this, field, _: &TimeFieldEvent, cx| {
            this.value.0 = minutes(field.read(cx).time());
            cx.emit(PeriodChanged);
        })
        .detach();
        cx.subscribe(&end, move |this, field, _: &TimeFieldEvent, cx| {
            let minutes = minutes(field.read(cx).time());
            // Midnight ends the day it is written in.
            this.value.1 = if minutes == 0 { DAY } else { minutes };
            cx.emit(PeriodChanged);
        })
        .detach();
        Self { start, end, value }
    }
    pub fn value(&self) -> (i64, i64) {
        self.value
    }
}
impl Render for Period {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let field = |name: &'static str, state: &Entity<TimeFieldState>| -> Div {
            gpui::div()
                .relative()
                .child(TimeField::new(state))
                .named(name)
        };
        row()
            .gap(px(6.))
            .child(field("period-start", &self.start))
            .child("\u{2013}")
            .child(field("period-end", &self.end))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    #[test]
    fn another_period_follows_the_last_or_fills_a_gap() {
        assert_eq!(another(&[]), Some(WORKDAY));
        assert_eq!(another(&[(540, 1020)]), Some((1080, 1140)));
        assert_eq!(another(&[(1200, 1440)]), Some((540, 600)));
        assert_eq!(another(&[(0, 600), (660, 1440)]), Some((600, 660)));
        assert_eq!(another(&[(0, 1440)]), None);
    }
    #[test]
    fn periods_do_not_lie_over_each_other() {
        assert!(sound(&[(600, 700), (540, 600)]));
        assert!(!sound(&[(540, 610), (600, 700)]));
        assert!(!sound(&[(540, 540)]));
    }
    #[test]
    fn a_day_with_hours_of_its_own_keeps_them() {
        let mut week = vec![vec![]; 7];
        week[3] = vec![WORKDAY];
        let own = [(date(2026, 12, 31), vec![])];
        assert_eq!(on_day(date(2026, 12, 24), &week, &own), vec![WORKDAY]);
        assert!(on_day(date(2026, 12, 31), &week, &own).is_empty());
    }
}
