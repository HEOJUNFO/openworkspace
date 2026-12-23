//! Times as the person reads them: in their time zone, language and clock. Everything the server sends is milliseconds
//! since 1970, and a plain date where a day is meant.

use crate::{Workspace, texts::Language};
use gpui::{App, SharedString};
use jiff::{
    Timestamp, ZonedDateTime,
    civil::{Date, Time, Weekday},
    tz::TimeZone,
};

/// How the person reads times. The workspace keeps it, from their settings.
#[derive(Clone, Debug)]
pub struct Clock {
    pub zone: TimeZone,
    pub language: Language,
    pub twelve_hours: bool,
    /// The day their week begins with.
    pub first_day: Weekday,
    /// For the tests: what "now" is.
    pub fixed: Option<Timestamp>,
}

/// The days of the week in Chinese, from Monday.
const WEEKDAYS: [&str; 7] = [
    "\u{4e00}", "\u{4e8c}", "\u{4e09}", "\u{56db}", "\u{4e94}", "\u{516d}", "\u{65e5}",
];

impl Clock {
    pub fn new(language: Language) -> Self {
        Self {
            zone: TimeZone::system(),
            language,
            twelve_hours: language == Language::English,
            first_day: Weekday::Sunday,
            fixed: None,
        }
    }

    /// Takes a time zone by its name. One that is not known leaves the system's.
    pub fn place(&mut self, zone: &str) {
        if let Ok(zone) = TimeZone::get(zone) {
            self.zone = zone;
        }
    }

    /// Takes the first day of the week as the server counts them: 1 is Monday, 7 is Sunday.
    pub fn begin_week(&mut self, day: i64) {
        let day = i8::try_from(day).ok();
        if let Some(day) = day.and_then(|day| Weekday::from_monday_one_offset(day).ok()) {
            self.first_day = day;
        }
    }

    pub fn now(&self) -> ZonedDateTime {
        self.fixed
            .unwrap_or_else(Timestamp::now)
            .to_zoned_datetime(self.zone.clone())
    }
    pub fn at(&self, ms: i64) -> ZonedDateTime {
        Timestamp::from_millisecond(ms)
            .unwrap_or(Timestamp::UNIX_EPOCH)
            .to_zoned_datetime(self.zone.clone())
    }

    fn write(&self, time: &ZonedDateTime, english: &str, chinese: &str) -> String {
        let pattern = match self.language {
            Language::English => english,
            Language::Chinese => chinese,
        };
        let weekday = WEEKDAYS[time.weekday().to_monday_zero_offset() as usize];
        time.strftime(&pattern.replace("%W", &format!("\u{661f}\u{671f}{weekday}")))
            .to_string()
    }

    /// `9:46 PM`, or `21:46`.
    pub fn time(&self, ms: i64) -> String {
        self.time_of(&self.at(ms))
    }
    pub fn time_of(&self, time: &ZonedDateTime) -> String {
        time.strftime(if self.twelve_hours {
            "%-I:%M %p"
        } else {
            "%H:%M"
        })
        .to_string()
    }

    /// `Dec 23`, with the year where it is another.
    pub fn date(&self, ms: i64) -> String {
        self.date_of(self.at(ms).date())
    }
    pub fn date_of(&self, date: Date) -> String {
        let time = date
            .to_zoned_datetime(TimeZone::UTC)
            .expect("a day has a midnight in UTC");
        if date.year() == self.now().year() {
            self.write(&time, "%b %-d", "%-m\u{6708}%-d\u{65e5}")
        } else {
            self.write(&time, "%b %-d, %Y", "%Y\u{5e74}%-m\u{6708}%-d\u{65e5}")
        }
    }

    /// `Wednesday, December 23`.
    pub fn day_of(&self, date: Date) -> String {
        let time = date
            .to_zoned_datetime(TimeZone::UTC)
            .expect("a day has a midnight in UTC");
        if date.year() == self.now().year() {
            self.write(&time, "%A, %B %-d", "%-m\u{6708}%-d\u{65e5} %W")
        } else {
            self.write(
                &time,
                "%A, %B %-d, %Y",
                "%Y\u{5e74}%-m\u{6708}%-d\u{65e5} %W",
            )
        }
    }

    /// The day a message was written on: today, yesterday, or its date.
    pub fn day(&self, ms: i64) -> String {
        let date = self.at(ms).date();
        match self.days_ago(date) {
            0 => self.language.text("ui.today").into(),
            1 => self.language.text("ui.yesterday").into(),
            _ => self.day_of(date),
        }
    }

    /// `Mon`, or the word for Monday; `narrow` is its one letter, for a column a letter wide.
    pub fn weekday(&self, day: Weekday, narrow: bool) -> String {
        let at = day.to_monday_zero_offset() as usize;
        match self.language {
            Language::English => {
                let name = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"][at];
                if narrow { &name[..1] } else { name }.to_owned()
            }
            Language::Chinese if narrow => WEEKDAYS[at].to_owned(),
            Language::Chinese => format!("\u{5468}{}", WEEKDAYS[at]),
        }
    }

    /// `December 2026`, or `December` alone where the year is said already.
    pub fn month_of(&self, date: Date, with_year: bool) -> String {
        let time = date
            .to_zoned_datetime(TimeZone::UTC)
            .expect("a day has a midnight in UTC");
        if with_year {
            self.write(&time, "%B %Y", "%Y\u{5e74}%-m\u{6708}")
        } else {
            self.write(&time, "%B", "%-m\u{6708}")
        }
    }

    /// The days from one date to another: `Dec 20 – 26`, `Dec 28 – Jan 3`.
    pub fn dates(&self, first: Date, last: Date) -> String {
        let year = self.now().year();
        let same_month = (first.year(), first.month()) == (last.year(), last.month());
        if first == last {
            self.date_of(first)
        } else if self.language == Language::English && same_month {
            let end = if last.year() == year {
                String::new()
            } else {
                format!(", {}", last.year())
            };
            format!("{} \u{2013} {}{end}", first.strftime("%b %-d"), last.day())
        } else {
            format!("{} \u{2013} {}", self.date_of(first), self.date_of(last))
        }
    }

    /// A time of the day where no date is meant: `9:30 AM`, or `09:30`.
    pub fn time_as(&self, time: Time) -> String {
        time.strftime(if self.twelve_hours {
            "%-I:%M %p"
        } else {
            "%H:%M"
        })
        .to_string()
    }
    /// `9:30 – 10:30 AM`, `09:30 – 10:30`.
    pub fn times(&self, start: Time, end: Time) -> String {
        let (from, to) = (self.time_as(start), self.time_as(end));
        let same_half = (start.hour() < 12) == (end.hour() < 12);
        let from = match from.split_once(' ') {
            Some((from, _)) if same_half => from,
            _ => &from,
        };
        format!("{from} \u{2013} {to}")
    }
    /// An hour beside a day's grid: `9 AM`, `09:00`.
    pub fn hour(&self, hour: i8) -> String {
        Time::constant(hour, 0, 0, 0)
            .strftime(if self.twelve_hours { "%-I %p" } else { "%H:%M" })
            .to_string()
    }

    /// When something is, in one line: its day and its times, or both days where it ends on another.
    pub fn span(&self, start: i64, end: i64) -> String {
        let (from, to) = (self.at(start), self.at(end));
        if from.date() == to.date() {
            format!(
                "{} \u{b7} {}",
                self.day_of(from.date()),
                self.times(from.time(), to.time())
            )
        } else {
            format!("{} \u{2013} {}", self.long(start), self.long(end))
        }
    }

    fn days_ago(&self, date: Date) -> i32 {
        (self.now().date() - date).get_days()
    }

    /// What a list shows beside an entry: the time today, then the day, then the date.
    pub fn short(&self, ms: i64) -> String {
        let date = self.at(ms).date();
        match self.days_ago(date) {
            0 => self.time(ms),
            1 => self.language.text("ui.yesterday").into(),
            _ => self.date(ms),
        }
    }

    /// `Dec 23, 9:46 PM`.
    pub fn long(&self, ms: i64) -> String {
        let join = if self.language == Language::English {
            ", "
        } else {
            " "
        };
        format!("{}{join}{}", self.date(ms), self.time(ms))
    }
}

/// [`Clock::short`] and its kin, wherever there is an `App`.
pub trait When {
    fn clock(&self) -> &Clock;
    fn short(&self, ms: i64) -> SharedString {
        self.clock().short(ms).into()
    }
    fn long(&self, ms: i64) -> SharedString {
        self.clock().long(ms).into()
    }
}
impl When for App {
    fn clock(&self) -> &Clock {
        &Workspace::of(self).clock
    }
}

/// How far a time zone is from Greenwich at a moment: `GMT+08`, `GMT+0530`.
pub fn offset(zone: &TimeZone, at: Timestamp) -> String {
    let minutes = zone.to_offset(at).seconds() / 60;
    if minutes == 0 {
        return "GMT".into();
    }
    let sign = if minutes < 0 { '-' } else { '+' };
    let (hours, rest) = (minutes.abs() / 60, minutes.abs() % 60);
    if rest == 0 {
        format!("GMT{sign}{hours:02}")
    } else {
        format!("GMT{sign}{hours:02}{rest:02}")
    }
}

/// A length as `3:07`, or `1:02:33`.
pub fn length(seconds: i64) -> String {
    let (hours, minutes, seconds) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

/// A file's size, in the units both languages use.
pub fn size(bytes: i64) -> String {
    let units = ["B", "KB", "MB", "GB", "TB"];
    let (mut size, mut unit) = (bytes.max(0) as f64, 0);
    while size >= 1000. && unit < units.len() - 1 {
        size /= 1024.;
        unit += 1;
    }
    if unit == 0 || size >= 10. {
        format!("{size:.0} {}", units[unit])
    } else {
        format!("{size:.1} {}", units[unit])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times_as_they_are_read() {
        let clock = |language| Clock {
            zone: TimeZone::get("Asia/Shanghai").unwrap(),
            fixed: Some("2026-12-23T13:46:00Z".parse().unwrap()),
            ..Clock::new(language)
        };
        let ms = |text: &str| text.parse::<Timestamp>().unwrap().as_millisecond();
        let (english, chinese) = (clock(Language::English), clock(Language::Chinese));
        let today = ms("2026-12-23T01:05:00Z");
        assert_eq!(
            (english.short(today), chinese.short(today)),
            ("9:05 AM".into(), "09:05".into())
        );
        let late = ms("2026-12-22T15:59:00Z");
        assert_eq!(
            (english.short(late), chinese.day(late)),
            ("Yesterday".into(), "\u{6628}\u{5929}".into())
        );
        let before = ms("2025-03-01T04:00:00Z");
        assert_eq!(english.long(before), "Mar 1, 2025, 12:00 PM");
        assert_eq!(
            chinese.day(before),
            "2025\u{5e74}3\u{6708}1\u{65e5} \u{661f}\u{671f}\u{516d}"
        );
        assert_eq!(
            (size(999), size(1_500_000), size(20 << 20)),
            ("999 B".into(), "1.4 MB".into(), "20 MB".into())
        );
        assert_eq!(
            (length(187), length(3753)),
            ("3:07".into(), "1:02:33".into())
        );
    }

    #[test]
    fn days_and_hours_of_a_calendar() {
        let clock = |language| Clock {
            zone: TimeZone::get("Asia/Shanghai").unwrap(),
            fixed: Some("2026-12-23T13:46:00Z".parse().unwrap()),
            twelve_hours: language == Language::English,
            ..Clock::new(language)
        };
        let day = |text: &str| text.parse::<Date>().unwrap();
        let time = |hour, minute| Time::constant(hour, minute, 0, 0);
        let (english, chinese) = (clock(Language::English), clock(Language::Chinese));
        for (first, last, said) in [
            ("2026-12-20", "2026-12-26", "Dec 20 \u{2013} 26"),
            ("2026-12-27", "2027-01-02", "Dec 27 \u{2013} Jan 2, 2027"),
            ("2027-03-01", "2027-03-02", "Mar 1 \u{2013} 2, 2027"),
            ("2026-12-20", "2026-12-20", "Dec 20"),
        ] {
            assert_eq!(english.dates(day(first), day(last)), said);
        }
        assert_eq!(
            chinese.dates(day("2026-12-20"), day("2026-12-26")),
            "12\u{6708}20\u{65e5} \u{2013} 12\u{6708}26\u{65e5}"
        );
        assert_eq!(
            (
                english.month_of(day("2026-12-20"), true),
                chinese.month_of(day("2026-12-20"), true)
            ),
            ("December 2026".into(), "2026\u{5e74}12\u{6708}".into())
        );
        assert_eq!(
            (
                english.weekday(Weekday::Tuesday, true),
                english.weekday(Weekday::Tuesday, false),
                chinese.weekday(Weekday::Sunday, false)
            ),
            ("T".into(), "Tue".into(), "\u{5468}\u{65e5}".into())
        );
        assert_eq!(
            english.times(time(9, 30), time(10, 0)),
            "9:30 \u{2013} 10:00 AM"
        );
        assert_eq!(
            english.times(time(11, 30), time(12, 0)),
            "11:30 AM \u{2013} 12:00 PM"
        );
        assert_eq!(
            chinese.times(time(9, 30), time(10, 0)),
            "09:30 \u{2013} 10:00"
        );
        assert_eq!(
            (english.hour(13), chinese.hour(9)),
            ("1 PM".into(), "09:00".into())
        );
        let ms = |text: &str| text.parse::<Timestamp>().unwrap().as_millisecond();
        assert_eq!(
            english.span(ms("2026-12-23T01:00:00Z"), ms("2026-12-23T02:00:00Z")),
            "Wednesday, December 23 \u{b7} 9:00 \u{2013} 10:00 AM"
        );
        assert_eq!(
            english.span(ms("2026-12-23T15:00:00Z"), ms("2026-12-23T17:00:00Z")),
            "Dec 23, 11:00 PM \u{2013} Dec 24, 1:00 AM"
        );
        let at = "2026-12-23T13:46:00Z".parse().unwrap();
        for (zone, said) in [
            ("UTC", "GMT"),
            ("Asia/Kolkata", "GMT+0530"),
            ("America/New_York", "GMT-05"),
        ] {
            assert_eq!(offset(&TimeZone::get(zone).unwrap(), at), said);
        }
    }
}
