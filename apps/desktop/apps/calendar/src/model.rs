//! What the server says of events and to-dos, as the calendar draws it.

use crate::layout::{Placed, add_days, minutes_from};
use gpui::{App, Hsla, Rgba, SharedString};
use jiff::{
    Timestamp,
    civil::{Date, DateTime, Weekday},
    tz::TimeZone,
};
use ows_api::{
    calendar::{
        calendar_list::Calendar, event_get::Time, event_list::Occurrence,
        freebusy_query::WorkingLocation,
    },
    todos::item_list::Item,
};
use ows_ui::{When, Words, when::Clock};

/// An occurrence with where it stands.
#[derive(Clone, Debug)]
pub struct Shown {
    pub it: Occurrence,
    pub placed: Placed,
}
impl Shown {
    pub fn of(it: Occurrence) -> Option<Self> {
        let placed = Placed {
            start: it.start.parse().ok()?,
            end: it.end.parse().ok()?,
            dates: own_dates(&it.time),
        };
        Some(Self { it, placed })
    }
}

/// The dates of what lasts all day, the last one included.
pub fn own_dates(time: &Time) -> Option<(Date, Date)> {
    if time.kind != "allDay" {
        return None;
    }
    let first: Date = time.start.get(..10)?.parse().ok()?;
    let end: Date = time.end.get(..10)?.parse().ok()?;
    Some((first, add_days(end, -1).max(first)))
}

/// The hours a to-do is planned for, as the calendar places it.
pub fn plan_of(item: &Item) -> Option<Placed> {
    let planned = item.planned.as_ref()?;
    Some(Placed {
        start: planned.start_at.parse().ok()?,
        end: planned.end_at.parse().ok()?,
        dates: None,
    })
}
/// The day a to-do is due, and the minute of it where a time is said.
pub fn due_of(item: &Item, zone: &TimeZone) -> Option<(Date, Option<i32>)> {
    let due = item.due.as_ref()?;
    match &due.at {
        None => Some((due.date.parse().ok()?, None)),
        Some(at) => {
            let local = zone.to_datetime(at.parse().ok()?);
            Some((local.date(), Some(minutes_from(local.date(), local))))
        }
    }
}

/// The colors that are offered first for a calendar and for an event.
pub const COLORS: [&str; 11] = [
    "#d50000", "#e67c73", "#f4511e", "#f6bf26", "#33b679", "#0b8043", "#039be5", "#3f51b5",
    "#7986cb", "#8e24aa", "#616161",
];

/// A color as the server names it, `#039be5`.
pub fn color(hex: &str) -> Hsla {
    Rgba::try_from(hex).unwrap_or(gpui::rgb(0x039be5)).into()
}
/// The same the other way round.
pub fn hex(color: Hsla) -> String {
    let Rgba { r, g, b, .. } = color.into();
    let part = |part: f32| (part * 255.).round() as u8;
    format!("#{:02x}{:02x}{:02x}", part(r), part(g), part(b))
}
/// Black or white, whichever is read better on a color.
pub fn ink_on(ground: Hsla) -> Hsla {
    let Rgba { r, g, b, .. } = ground.into();
    let light = |part: f32| {
        if part <= 0.04045 {
            part / 12.92
        } else {
            ((part + 0.055) / 1.055).powf(2.4)
        }
    };
    let bright = 0.2126 * light(r) + 0.7152 * light(g) + 0.0722 * light(b);
    if 1.05 / (bright + 0.05) >= (bright + 0.05) / 0.05 {
        gpui::white()
    } else {
        gpui::black()
    }
}

pub fn title_of(it: &Occurrence, cx: &App) -> SharedString {
    if it.hidden == Some(true) {
        cx.text("calendar.busy")
    } else if it.title.is_empty() {
        cx.text("calendar.noTitle")
    } else {
        it.title.clone().into()
    }
}

/// When something is, in one line: its dates where it lasts all day, else its day and times on the person's clock.
pub fn when_text(placed: &Placed, clock: &Clock) -> String {
    match placed.dates {
        Some((first, last)) if first == last => clock.day_of(first),
        Some((first, last)) => clock.dates(first, last),
        None => clock.span(placed.start.as_millisecond(), placed.end.as_millisecond()),
    }
}

/// The same in the event's own time zone, where that reads otherwise than on the person's clock.
pub fn own_time_text(time: &Time, placed: &Placed, cx: &App) -> Option<SharedString> {
    let clock = cx.clock();
    let name = time.time_zone.as_ref().filter(|_| time.kind == "zoned")?;
    let zone = TimeZone::get(name).ok()?;
    if zone.to_offset(placed.start) == clock.zone.to_offset(placed.start)
        && zone.to_offset(placed.end) == clock.zone.to_offset(placed.end)
    {
        return None;
    }
    let there = Clock {
        zone,
        ..clock.clone()
    };
    Some(cx.text_with(
        "calendar.details.ownTime",
        &[
            ("zone", name.replace('_', " ").into()),
            ("time", when_text(placed, &there).into()),
        ],
    ))
}

/// Where someone works on a day, in words.
pub fn place_text(at: &WorkingLocation, cx: &App) -> SharedString {
    at.building_name.clone().or(at.label.clone()).map_or_else(
        || cx.text(&format!("calendar.workloc.kind.{}", at.kind)),
        Into::into,
    )
}

pub fn may_manage(calendar: &Calendar) -> bool {
    calendar.access == "manage"
}
pub fn may_write(calendar: &Calendar) -> bool {
    matches!(calendar.access.as_str(), "write" | "manage")
}

/// Fits a pair of wall-clock times to what the server takes: `2026-12-23T09:00:00`.
pub fn local(at: DateTime) -> String {
    at.strftime("%Y-%m-%dT%H:%M:%S").to_string()
}
/// The instant a wall-clock time is in a zone. One the clocks skip is moved past the gap, and of one that comes twice
/// the first is meant, as iCalendar has it.
pub fn instant(at: DateTime, zone: &TimeZone) -> Timestamp {
    zone.to_timestamp(at).unwrap_or(Timestamp::UNIX_EPOCH)
}
pub fn iso(at: Timestamp) -> String {
    at.strftime("%Y-%m-%dT%H:%M:%S.%3fZ").to_string()
}

pub const RULE_DAYS: [&str; 7] = ["MO", "TU", "WE", "TH", "FR", "SA", "SU"];
pub fn rule_day(day: Weekday) -> &'static str {
    RULE_DAYS[day.to_monday_zero_offset() as usize]
}

/// The choices of the repetition menu for an event that begins on `date`: the id of their text, and the rule.
pub fn repeat_choices(date: Date, timed: bool) -> Vec<(&'static str, Option<String>)> {
    let day = rule_day(date.weekday());
    let nth = match (date.day() - 1) / 7 + 1 {
        5 => -1,
        nth => nth,
    };
    let mut choices = vec![("none", None)];
    if timed {
        choices.push(("minutely", Some("FREQ=MINUTELY".into())));
        choices.push(("hourly", Some("FREQ=HOURLY".into())));
    }
    choices.extend([
        ("daily", Some("FREQ=DAILY".into())),
        ("weekly", Some(format!("FREQ=WEEKLY;BYDAY={day}"))),
        ("monthly", Some(format!("FREQ=MONTHLY;BYDAY={nth}{day}"))),
        ("monthDate", Some("FREQ=MONTHLY".into())),
        ("yearly", Some("FREQ=YEARLY".into())),
        ("weekdays", Some("FREQ=WEEKLY;BYDAY=MO,TU,WE,TH,FR".into())),
    ]);
    choices
}

/// A rule taken apart as far as the form changes it: how often, how many of those, on which days, and when it ends.
/// What else it says stays as it is.
#[derive(Clone, Debug, PartialEq)]
pub struct Rule {
    pub every: String,
    pub interval: u32,
    pub days: Vec<String>,
    pub count: Option<u32>,
    pub until: Option<String>,
    rest: Vec<(String, String)>,
}
impl Rule {
    pub fn parse(text: &str) -> Option<Self> {
        let mut rule = Self {
            every: String::new(),
            interval: 1,
            days: vec![],
            count: None,
            until: None,
            rest: vec![],
        };
        for part in text.trim_start_matches("RRULE:").split(';') {
            let (name, value) = part.split_once('=')?;
            match name {
                "FREQ" => rule.every = value.to_owned(),
                "INTERVAL" => rule.interval = value.parse().ok()?,
                "BYDAY" => rule.days = value.split(',').map(str::to_owned).collect(),
                "COUNT" => rule.count = Some(value.parse().ok()?),
                "UNTIL" => rule.until = Some(value.to_owned()),
                _ => rule.rest.push((name.to_owned(), value.to_owned())),
            }
        }
        let known = ["MINUTELY", "HOURLY", "DAILY", "WEEKLY", "MONTHLY", "YEARLY"];
        known.contains(&rule.every.as_str()).then_some(rule)
    }
    pub fn write(&self) -> String {
        let mut parts = vec![format!("FREQ={}", self.every)];
        if self.interval > 1 {
            parts.push(format!("INTERVAL={}", self.interval));
        }
        if !self.days.is_empty() {
            parts.push(format!("BYDAY={}", self.days.join(",")));
        }
        parts.extend(
            self.rest
                .iter()
                .map(|(name, value)| format!("{name}={value}")),
        );
        if let Some(count) = self.count {
            parts.push(format!("COUNT={count}"));
        }
        if let Some(until) = &self.until {
            parts.push(format!("UNTIL={until}"));
        }
        parts.join(";")
    }
    /// The date it ends on, where it names one.
    pub fn last(&self) -> Option<Date> {
        let until = self.until.as_ref()?;
        let part = |from: usize, to: usize| until.get(from..to)?.parse::<i16>().ok();
        Date::new(part(0, 4)?, part(4, 6)? as i8, part(6, 8)? as i8).ok()
    }
}

/// How an event repeats, in words: `Weekly on Monday`, with how many weeks apart and when it ends.
pub fn repeat_text(rule: &str, from: Date, cx: &App) -> SharedString {
    let clock = cx.clock();
    let Some(rule) = Rule::parse(rule) else {
        return cx.text("calendar.repeats");
    };
    let days: Vec<String> = rule
        .days
        .iter()
        .filter_map(|day| {
            let at = RULE_DAYS.iter().position(|known| day.ends_with(known))?;
            let day = Weekday::from_monday_zero_offset(at as i8).ok()?;
            Some(clock.weekday(day, false))
        })
        .collect();
    let base = Rule {
        interval: 1,
        count: None,
        until: None,
        ..rule.clone()
    }
    .write();
    let choice = repeat_choices(from, true)
        .into_iter()
        .find(|(_, known)| known.as_deref() == Some(&base));
    let every = || {
        let unit = cx.text_with(
            "calendar.repeatUnit",
            &[
                ("unit", rule.every.as_str().into()),
                ("count", i64::from(rule.interval).into()),
            ],
        );
        cx.text_with(
            "calendar.everyUnits",
            &[
                ("count", i64::from(rule.interval).into()),
                ("unit", unit.as_ref().into()),
            ],
        )
    };
    let mut text = match choice {
        Some((id, _)) if rule.interval == 1 => cx.text_with(
            &format!("calendar.repeat.{id}"),
            &[("day", clock.weekday(from.weekday(), false).into())],
        ),
        _ if days.is_empty() => every(),
        _ => cx.text_with(
            "calendar.onDays",
            &[
                ("every", every().as_ref().into()),
                ("days", days.join(", ").into()),
            ],
        ),
    };
    if let Some(last) = rule.last() {
        text = cx.text_with(
            "calendar.untilDate",
            &[
                ("repeat", text.as_ref().into()),
                ("date", clock.date_of(last).into()),
            ],
        );
    } else if let Some(count) = rule.count {
        text = cx.text_with(
            "calendar.timesInAll",
            &[
                ("repeat", text.as_ref().into()),
                ("count", i64::from(count).into()),
            ],
        );
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(text: &str) -> Date {
        text.parse().unwrap()
    }

    #[test]
    fn what_repeats_is_offered_by_its_day() {
        let rules = |date| -> Vec<String> {
            repeat_choices(day(date), false)
                .into_iter()
                .filter_map(|(_, rule)| rule)
                .collect()
        };
        assert_eq!(
            rules("2026-11-26"),
            [
                "FREQ=DAILY",
                "FREQ=WEEKLY;BYDAY=TH",
                "FREQ=MONTHLY;BYDAY=4TH",
                "FREQ=MONTHLY",
                "FREQ=YEARLY",
                "FREQ=WEEKLY;BYDAY=MO,TU,WE,TH,FR"
            ]
        );
        assert_eq!(rules("2026-11-30")[2], "FREQ=MONTHLY;BYDAY=-1MO");
        assert_eq!(repeat_choices(day("2026-11-26"), true).len(), 9);
    }

    #[test]
    fn a_rule_keeps_what_the_form_does_not_change() {
        let text = "FREQ=MONTHLY;INTERVAL=2;BYDAY=1MO;BYSETPOS=1;UNTIL=20270301T000000Z";
        let mut rule = Rule::parse(text).unwrap();
        assert_eq!(rule.write(), text);
        assert_eq!(rule.last(), Some(day("2027-03-01")));
        rule.interval = 1;
        rule.until = None;
        rule.count = Some(4);
        assert_eq!(rule.write(), "FREQ=MONTHLY;BYDAY=1MO;BYSETPOS=1;COUNT=4");
        assert!(Rule::parse("FREQ=SECONDLY").is_none());
    }

    #[test]
    fn an_all_day_event_ends_on_its_last_day() {
        let time = Time {
            kind: "allDay".into(),
            start: "2026-11-20".into(),
            end: "2026-11-22".into(),
            ..Default::default()
        };
        assert_eq!(
            own_dates(&time),
            Some((day("2026-11-20"), day("2026-11-21")))
        );
    }

    #[test]
    fn colors_are_read_and_written_on() {
        assert_eq!(ink_on(color("#fbd75b")), gpui::black());
        assert_eq!(ink_on(color("#0b8043")), gpui::white());
        assert_eq!(color("none"), color("#039be5"));
    }
}
