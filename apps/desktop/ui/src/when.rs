//! Times as the person reads them: in their time zone, language and clock. Everything the server sends is milliseconds
//! since 1970, and a plain date where a day is meant.

use crate::{Workspace, texts::Language};
use gpui::{App, SharedString};
use jiff::{Timestamp, ZonedDateTime, civil::Date, tz::TimeZone};

/// How the person reads times. The workspace keeps it, from their settings.
#[derive(Clone, Debug)]
pub struct Clock {
    pub zone: TimeZone,
    pub language: Language,
    pub twelve_hours: bool,
    /// For the tests: what "now" is.
    pub fixed: Option<Timestamp>,
}

impl Clock {
    pub fn new(language: Language) -> Self {
        Self {
            zone: TimeZone::system(),
            language,
            twelve_hours: language == Language::English,
            fixed: None,
        }
    }

    /// Takes a time zone by its name. One that is not known leaves the system's.
    pub fn place(&mut self, zone: &str) {
        if let Ok(zone) = TimeZone::get(zone) {
            self.zone = zone;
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
        let weekday = [
            "\u{4e00}", "\u{4e8c}", "\u{4e09}", "\u{56db}", "\u{4e94}", "\u{516d}", "\u{65e5}",
        ][time.weekday().to_monday_zero_offset() as usize];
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
}
