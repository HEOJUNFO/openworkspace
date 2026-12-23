//! When an event is to be, as its form holds it, and who is free then. Minutes count from the midnight its first day
//! begins with, on the wall clock of its time zone, past the end of the day where it goes on.

use crate::layout::{DAY, SHORTEST, add_days, at_minutes, days_between, minutes_from, wall_times};
use jiff::{
    Timestamp,
    civil::{Date, DateTime, Time},
    tz::TimeZone,
};
use ows_api::calendar::event_create::{Dst, Time as Given};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slot {
    pub first: Date,
    /// The last day, included.
    pub last: Date,
    pub start: Time,
    pub end: Time,
    pub all_day: bool,
}
impl Slot {
    /// A stretch of minutes of a day.
    pub fn of(day: Date, (start, end): (i32, i32)) -> Self {
        let (from, to) = (at_minutes(day, start), at_minutes(day, end));
        Self {
            first: from.date(),
            last: to.date(),
            start: from.time(),
            end: to.time(),
            all_day: false,
        }
    }
    pub fn days(first: Date, last: Date) -> Self {
        Self {
            last: last.max(first),
            all_day: true,
            ..Self::of(first, (9 * 60, 10 * 60))
        }
    }
    pub fn from(&self) -> DateTime {
        self.first.to_datetime(self.start)
    }
    pub fn to(&self) -> DateTime {
        self.last.to_datetime(self.end)
    }
    /// Its minutes. None where it ends before it begins.
    pub fn range(&self) -> Option<(i32, i32)> {
        if self.all_day {
            let days = days_between(self.first, self.last) + 1;
            return (days > 0).then_some((0, days * DAY));
        }
        let start = minutes_from(self.first, self.from());
        let end = minutes_from(self.first, self.to());
        (end > start).then_some((start, end))
    }
    /// The same length, beginning elsewhere.
    pub fn begun(self, first: Date, start: Time) -> Self {
        let Some((from, to)) = self.range() else {
            return Self {
                first,
                start,
                last: self.last.max(first),
                ..self
            };
        };
        if self.all_day {
            return Self {
                first,
                start,
                last: add_days(first, (to - from) / DAY - 1),
                ..self
            };
        }
        let begins = i32::from(start.hour()) * 60 + i32::from(start.minute());
        Self::of(first, (begins, begins + to - from))
    }
    pub fn instants(&self, zone: &TimeZone) -> Option<(Timestamp, Timestamp)> {
        self.range()?;
        if self.all_day {
            let midnight = |day: Date| crate::model::instant(day.at(0, 0, 0, 0), zone);
            return Some((midnight(self.first), midnight(add_days(self.last, 1))));
        }
        let at = |at| crate::model::instant(at, zone);
        Some((at(self.from()), at(self.to())))
    }
    /// As the server takes it.
    pub fn input(&self, zone: &str, dst: Option<Dst>) -> Given {
        if self.all_day {
            let last = self.last.max(self.first);
            return Given {
                kind: "allDay".into(),
                start: self.first.to_string(),
                end: add_days(last, 1).to_string(),
                ..Default::default()
            };
        }
        Given {
            kind: "zoned".into(),
            start: crate::model::local(self.from()),
            end: crate::model::local(self.to()),
            time_zone: Some(zone.into()),
            dst,
        }
    }
}

/// When something new is offered to begin: at the next half hour today, and in the morning on a day to come.
pub fn next_start(date: Date, now: DateTime) -> (Date, i32) {
    if date > now.date() {
        return (date, 9 * 60);
    }
    let half = if now.minute() < 30 { 30 } else { 60 };
    let minutes = i32::from(now.hour()) * 60 + half;
    if minutes >= DAY {
        (add_days(now.date(), 1), 9 * 60)
    } else {
        (now.date(), minutes)
    }
}

/// Someone who is invited, and when they are busy on the day. None where that is not known.
#[derive(Clone, Debug, PartialEq)]
pub struct Lane {
    pub id: String,
    pub name: String,
    pub busy: Option<Vec<(i32, i32)>>,
}
/// Busy stretches as minutes of the day.
pub fn minutes_of(
    busy: impl IntoIterator<Item = (Timestamp, Timestamp)>,
    day: Date,
    zone: &TimeZone,
) -> Vec<(i32, i32)> {
    busy.into_iter()
        .flat_map(|(start, end)| wall_times(start, end, zone))
        .map(|(from, to)| (minutes_from(day, from), minutes_from(day, to)))
        .collect()
}
pub fn meet(one: (i32, i32), other: (i32, i32)) -> bool {
    one.0 < other.1 && one.1 > other.0
}

/// Who is busy then, how many are free, and of how many it is not known.
pub fn attendance(lanes: &[Lane], range: (i32, i32)) -> (Vec<usize>, usize, usize) {
    let mut conflicts = vec![];
    let mut unknown = 0;
    for (at, lane) in lanes.iter().enumerate() {
        match &lane.busy {
            None => unknown += 1,
            Some(busy) if busy.iter().any(|busy| meet(*busy, range)) => conflicts.push(at),
            Some(_) => {}
        }
    }
    let free = lanes.len() - conflicts.len() - unknown;
    (conflicts, free, unknown)
}

/// Up to three other times of the same length between nine and six when nobody is known to be busy, those nearest to
/// what is chosen.
pub fn openings(lanes: &[Lane], range: (i32, i32), earliest: i32) -> Vec<(i32, i32)> {
    let long = range.1 - range.0;
    if long <= 0 || long > 9 * 60 || lanes.iter().all(|lane| lane.busy.is_none()) {
        return vec![];
    }
    let first = (9 * 60).max((earliest + SHORTEST - 1) / SHORTEST * SHORTEST);
    let mut free: Vec<_> = (first..=18 * 60 - long)
        .step_by(SHORTEST as usize)
        .map(|start| (start, start + long))
        .filter(|one| one.0 != range.0)
        .filter(|one| attendance(lanes, *one).0.is_empty())
        .collect();
    free.sort_by_key(|one| (one.0 - range.0).abs());
    let mut best: Vec<(i32, i32)> = vec![];
    for one in free {
        if !best.iter().any(|other| meet(*other, one)) {
            best.push(one);
        }
        if best.len() == 3 {
            break;
        }
    }
    best.sort_unstable();
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(text: &str) -> Date {
        text.parse().unwrap()
    }
    fn lane(busy: Option<&[(i32, i32)]>) -> Lane {
        Lane {
            id: String::new(),
            name: String::new(),
            busy: busy.map(<[_]>::to_vec),
        }
    }

    #[test]
    fn a_new_start_keeps_the_length() {
        let late = Slot::of(day("2026-11-20"), (23 * 60, 24 * 60 + 30));
        assert_eq!(late.last, day("2026-11-21"));
        let moved = late.begun(day("2026-11-22"), Time::constant(9, 0, 0, 0));
        assert_eq!(moved, Slot::of(day("2026-11-22"), (9 * 60, 10 * 60 + 30)));
        let trip = Slot::days(day("2026-11-20"), day("2026-11-22"));
        let moved = trip.begun(day("2026-12-01"), trip.start);
        assert_eq!(moved.last, day("2026-12-03"));
        // Something that ends before it begins has no length to keep.
        let wrong = Slot {
            end: Time::constant(8, 0, 0, 0),
            ..Slot::of(day("2026-11-20"), (540, 600))
        };
        assert_eq!(wrong.range(), None);
        assert_eq!(
            wrong.begun(day("2026-11-25"), wrong.start).last,
            day("2026-11-25")
        );
    }

    #[test]
    fn the_server_takes_the_day_after_the_last() {
        let input = Slot::days(day("2026-11-20"), day("2026-11-21")).input("UTC", None);
        assert_eq!(
            (input.start.as_str(), input.end.as_str()),
            ("2026-11-20", "2026-11-22")
        );
        let input = Slot::of(day("2026-11-20"), (540, 600)).input("Asia/Tokyo", None);
        assert_eq!(input.start, "2026-11-20T09:00:00");
        assert_eq!(input.time_zone.as_deref(), Some("Asia/Tokyo"));
    }

    #[test]
    fn something_new_begins_at_the_next_half_hour() {
        let now = |time: &str| format!("2026-11-20T{time}").parse::<DateTime>().unwrap();
        let today = day("2026-11-20");
        assert_eq!(next_start(today, now("10:10:00")), (today, 630));
        assert_eq!(next_start(today, now("10:40:00")), (today, 660));
        assert_eq!(next_start(today, now("23:40:00")), (day("2026-11-21"), 540));
        assert_eq!(
            next_start(day("2026-11-25"), now("10:10:00")),
            (day("2026-11-25"), 540)
        );
    }

    #[test]
    fn free_times_are_found_near_the_chosen_one() {
        let lanes = [
            lane(Some(&[(540, 600), (660, 720)])),
            lane(Some(&[(600, 630)])),
            lane(None),
        ];
        assert_eq!(attendance(&lanes, (585, 645)), (vec![0, 1], 0, 1));
        assert_eq!(attendance(&lanes, (720, 780)), (vec![], 2, 1));
        assert_eq!(
            openings(&lanes, (600, 660), 0),
            [(720, 780), (780, 840), (840, 900)]
        );
        assert_eq!(
            openings(&lanes, (600, 630), 0),
            [(630, 660), (720, 750), (750, 780)]
        );
        assert!(openings(&[lane(None)], (600, 660), 0).is_empty());
        assert!(openings(&lanes, (600, 660), DAY).is_empty());
    }
}
