//! The days a person looks back on, in their own calendar: which they are, and when each of them begins.

use jiff::{
    ToSpan,
    civil::{Date, Weekday},
    tz::TimeZone,
};
use ows_ui::when::Clock;

/// Which days are looked at.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Period {
    Today,
    #[default]
    Week,
    Month,
    LastWeek,
    LastMonth,
    /// So many days, and today is the last of them.
    Last(i32),
    /// Days of the person's own choice.
    Own(Date, Date),
}
/// The numbers of days to look back that are offered.
pub const LAST: [(i32, &str); 5] = [
    (7, "seven"),
    (30, "thirty"),
    (90, "ninety"),
    (180, "halfYear"),
    (365, "year"),
];

impl Period {
    /// Its name in the texts.
    pub fn id(self) -> &'static str {
        match self {
            Self::Today => "today",
            Self::Week => "week",
            Self::Month => "month",
            Self::LastWeek => "lastWeek",
            Self::LastMonth => "lastMonth",
            Self::Last(days) => LAST
                .iter()
                .find(|(offered, _)| *offered == days)
                .map_or("custom", |(_, id)| id),
            Self::Own(..) => "custom",
        }
    }
    /// The first day and the last.
    fn ends(self, today: Date, first_day: Weekday) -> (Date, Date) {
        let since = today.weekday().since(first_day);
        let week = add(today, -i32::from(since));
        let month = today.first_of_month();
        match self {
            Self::Today => (today, today),
            Self::Week => (week, today),
            Self::Month => (month, today),
            Self::LastWeek => (add(week, -7), add(week, -1)),
            Self::LastMonth => (add(month, -1).first_of_month(), add(month, -1)),
            Self::Last(days) => (add(today, 1 - days), today),
            Self::Own(first, last) => (first, last),
        }
    }
    /// Whether the workspace still keeps all of it.
    pub fn is_kept(self, today: Date, first_day: Weekday, days: i64) -> bool {
        self.ends(today, first_day).0 >= earliest(today, days)
    }
}

/// The first day of which the organization still keeps what was done.
pub fn earliest(today: Date, days: i64) -> Date {
    add(today, 1 - days as i32)
}

pub fn add(date: Date, days: i32) -> Date {
    date.saturating_add(days.days())
}

/// When a day begins. A change of clocks may leave it without a midnight.
pub fn begins(date: Date, zone: &TimeZone) -> i64 {
    date.to_zoned_datetime(zone.clone())
        .map_or(0, |time| time.timestamp().as_millisecond())
}

/// A period as it is now.
#[derive(Clone, Debug, PartialEq)]
pub struct Range {
    pub now: i64,
    pub today: Date,
    /// Each day, and when it begins.
    pub days: Vec<(Date, i64)>,
    /// What happened before this belongs to it. A period that is not over ends now.
    pub end: i64,
    /// Due dates count to the end of the week or month, though what was done stops at now.
    pub due_through: Date,
    /// When the week ahead ends.
    pub ahead: i64,
}

impl Range {
    pub fn new(clock: &Clock, period: Period) -> Self {
        let now = clock.now();
        let today = now.date();
        let (first, last) = period.ends(today, clock.first_day);
        let mut days = vec![];
        let mut day = first;
        while day <= last {
            days.push((day, begins(day, &clock.zone)));
            day = add(day, 1);
        }
        let now = now.timestamp().as_millisecond();
        Self {
            now,
            today,
            end: if last == today {
                now + 1
            } else {
                begins(add(last, 1), &clock.zone)
            },
            due_through: match period {
                Period::Week => add(first, 6),
                Period::Month => first.last_of_month(),
                _ => last,
            },
            ahead: begins(add(today, 7), &clock.zone),
            days,
        }
    }
    pub fn first(&self) -> Date {
        self.days[0].0
    }
    pub fn last(&self) -> Date {
        self.days[self.days.len() - 1].0
    }
    pub fn start(&self) -> i64 {
        self.days[0].1
    }
    pub fn has(&self, at: i64) -> bool {
        at >= self.start() && at < self.end
    }
    /// The day something happened on, by its place.
    pub fn day_of(&self, at: i64) -> usize {
        self.days
            .partition_point(|(_, start)| *start <= at)
            .saturating_sub(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;
    use ows_ui::Language;

    fn clock(now: &str, zone: &str, first_day: Weekday) -> Clock {
        Clock {
            zone: TimeZone::get(zone).unwrap(),
            fixed: Some(now.parse().unwrap()),
            first_day,
            ..Clock::new(Language::English)
        }
    }

    #[test]
    fn a_week_begins_where_the_person_begins_it() {
        // A Thursday in Tokyo, though still Wednesday in Greenwich.
        let clock = clock("2026-12-23T16:00:00Z", "Asia/Tokyo", Weekday::Sunday);
        let range = Range::new(&clock, Period::Week);
        assert_eq!(range.first(), date(2026, 12, 20));
        assert_eq!(range.last(), date(2026, 12, 24));
        assert_eq!(range.due_through, date(2026, 12, 26));
        assert_eq!(range.end, range.now + 1);
        assert!(range.has(range.now) && !range.has(range.start() - 1));
        let clock = Clock {
            first_day: Weekday::Monday,
            ..clock
        };
        let range = Range::new(&clock, Period::LastWeek);
        assert_eq!(
            (range.first(), range.last()),
            (date(2026, 12, 14), date(2026, 12, 20))
        );
        assert_eq!(range.end, begins(date(2026, 12, 21), &clock.zone));
    }

    #[test]
    fn months_and_days_of_ones_own() {
        let clock = clock("2026-03-31T12:00:00Z", "UTC", Weekday::Monday);
        let month = Range::new(&clock, Period::LastMonth);
        assert_eq!(
            (month.first(), month.last(), month.days.len()),
            (date(2026, 2, 1), date(2026, 2, 28), 28)
        );
        assert_eq!(
            Range::new(&clock, Period::Month).due_through,
            date(2026, 3, 31)
        );
        let own = Period::Own(date(2026, 3, 2), date(2026, 3, 3));
        let range = Range::new(&clock, own);
        assert_eq!((range.days.len(), range.due_through), (2, date(2026, 3, 3)));
        assert_eq!(Range::new(&clock, Period::Last(7)).days.len(), 7);
        let kept = |period: Period| period.is_kept(range.today, Weekday::Monday, 30);
        assert!(kept(Period::Last(30)) && !kept(Period::Last(90)) && !kept(Period::LastMonth));
    }

    #[test]
    fn a_day_that_is_an_hour_shorter() {
        let clock = clock("2026-03-30T12:00:00Z", "Europe/Berlin", Weekday::Monday);
        let range = Range::new(&clock, Period::Last(3));
        let long = |at: usize| range.days[at + 1].1 - range.days[at].1;
        assert_eq!((long(0), long(1)), (24 * 3_600_000, 23 * 3_600_000));
        assert_eq!(range.day_of(range.days[1].1), 1);
        assert_eq!(range.day_of(range.days[2].1 - 1), 1);
        assert_eq!(range.day_of(range.now), 2);
    }
}
