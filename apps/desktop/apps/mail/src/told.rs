//! What is told of addresses, times and files in more than one place.

use jiff::{Timestamp, civil::DateTime, tz::TimeZone};
use ows_ui::{Language, when::Clock};

/// `Ada Example <ada@example.com>` as the name and the address. Without a name, the address stands for it.
pub fn who(written: &str) -> (String, String) {
    let written = written.trim();
    let Some((name, address)) = written.rsplit_once('<') else {
        return (written.to_owned(), written.to_owned());
    };
    let address = address.trim_end_matches('>').trim().to_owned();
    let name = name.trim().trim_matches('"').trim();
    let name = if name.is_empty() { &address } else { name };
    (name.to_owned(), address)
}
pub fn address(written: &str) -> String {
    who(written).1.to_lowercase()
}
/// The names of a list, for a line that has room for no more.
pub fn names(all: &[String]) -> String {
    let names: Vec<_> = all.iter().map(|one| who(one).0).collect();
    names.join(", ")
}
/// Whether something can be written to. The mail server has the last word.
pub fn is_address(written: &str) -> bool {
    let Some((name, domain)) = written.rsplit_once('@') else {
        return false;
    };
    let plain = |part: &str| {
        !part.is_empty()
            && !part.contains(|letter: char| letter.is_whitespace() || "<>(),;\"".contains(letter))
    };
    plain(name)
        && !name.contains('@')
        && plain(domain)
        && !domain.starts_with('.')
        && !domain.ends_with('.')
}

/// Several addresses written or pasted into one field.
pub fn split(written: &str) -> Vec<String> {
    let parts = written.split([',', ';', '\n', '\u{ff0c}', '\u{ff1b}']);
    let parts = parts.map(str::trim).filter(|part| !part.is_empty());
    parts.map(str::to_owned).collect()
}

/// The sender's own clock, where it reads another time than the reader's: `9:00 AM UTC+08:00`.
pub fn sender_time(at: i64, offset: Option<&str>, clock: &Clock) -> Option<String> {
    let offset = offset?;
    let (sign, rest) = offset.split_at_checked(1)?;
    let (hours, minutes) = rest.split_once(':')?;
    let east = hours.parse::<i64>().ok()? * 60 + minutes.parse::<i64>().ok()?;
    let east = if sign == "-" { -east } else { east };
    let here = clock.at(at);
    if i64::from(here.offset().seconds()) == east * 60 {
        return None;
    }
    let theirs = Timestamp::from_millisecond(at + east * 60_000).ok()?;
    let time = clock.time_of(&theirs.to_zoned_datetime(TimeZone::UTC));
    Some(format!("{time} UTC{offset}"))
}

/// From when to when an invitation is. A day is said once.
pub fn calendar_span(start: &str, end: Option<&str>, clock: &Clock) -> String {
    let from = calendar_time(start, clock);
    let Some(to) = end
        .map(|end| calendar_time(end, clock))
        .filter(|to| *to != from)
    else {
        return from;
    };
    let join = if clock.language == Language::English {
        ", "
    } else {
        " "
    };
    let day = |time: &str| time.rsplit_once(join).map(|(day, _)| day.to_owned());
    let to = match day(&to).filter(|same| day(&from).as_ref() == Some(same)) {
        Some(same) => &to[same.len() + join.len()..],
        None => &to,
    };
    format!("{from} \u{2013} {to}")
}

/// A time of an invitation, `20260105T090000Z` or `20260105`, as the reader's clock and calendar have it.
pub fn calendar_time(written: &str, clock: &Clock) -> String {
    let digits: String = written.chars().filter(char::is_ascii_digit).collect();
    let part = |from: usize, to: usize| {
        digits
            .get(from..to)
            .and_then(|part| part.parse::<i64>().ok())
    };
    let day = || {
        let (year, month, day) = (part(0, 4)?, part(4, 6)?, part(6, 8)?);
        jiff::civil::Date::new(year as i16, month as i8, day as i8).ok()
    };
    let Some(day) = day() else {
        return written.to_owned();
    };
    let Some(hour) = part(8, 10) else {
        return clock.date_of(day);
    };
    let minute = part(10, 12).unwrap_or(0);
    let Ok(time) = jiff::civil::Time::new(hour as i8, minute as i8, 0, 0) else {
        return written.to_owned();
    };
    let zone = if written.ends_with('Z') {
        TimeZone::UTC
    } else {
        clock.zone.clone()
    };
    match zone.to_timestamp(DateTime::from_parts(day, time)) {
        Ok(at) => clock.long(at.as_millisecond()),
        Err(_) => written.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sender_has_a_name_and_an_address() {
        assert_eq!(who("\"Example, Ada\" <Ada@example.com>").0, "Example, Ada");
        assert_eq!(who("<ada@example.com>").0, "ada@example.com");
        assert_eq!(address("Ada <Ada@Example.com>"), "ada@example.com");
        assert_eq!(names(&["Ada <a@b.c>".into(), "g@b.c".into()]), "Ada, g@b.c");
    }

    #[test]
    fn addresses_are_told_from_words() {
        assert!(is_address("ada+news@example.com"));
        for no in [
            "ada",
            "ada@",
            "@example.com",
            "a b@example.com",
            "a@b@c",
            "a@.b",
        ] {
            assert!(!is_address(no), "{no}");
        }
        assert_eq!(split("a@b.c; d@e.f,\n g@h.i").len(), 3);
    }

    #[test]
    fn times_are_the_readers() {
        let mut clock = Clock::new(Language::English);
        clock.place("Asia/Tokyo");
        assert!(calendar_time("20260105T000000Z", &clock).contains("9:00"));
        assert!(!calendar_time("20260105", &clock).contains(':'));
        assert_eq!(calendar_time("soon", &clock), "soon");
        let span = calendar_span("20260105T000000Z", Some("20260105T010000Z"), &clock);
        assert_eq!(span.matches("Jan").count(), 1, "{span}");
        let span = calendar_span("20260105", Some("20260106"), &clock);
        assert_eq!(span.matches("Jan").count(), 2, "{span}");
        let at = 1_767_571_200_000;
        assert_eq!(sender_time(at, Some("+09:00"), &clock), None);
        assert!(
            sender_time(at, Some("-05:00"), &clock)
                .unwrap()
                .ends_with("UTC-05:00")
        );
    }
}
