//! The meetings of the person, as every part of the app reads them: one list, read again when one changes or a call
//! begins or ends.

use gpui::{App, Context, SharedString, Subscription};
use jiff::{Timestamp, civil::Date};
use ows_api::meet::{MeetingList, MeetingListInput, meeting_get::Meeting};
use ows_ui::{Calls, Loaded, Words, Workspace, when::Clock};

/// The most the server lists. It lists the newest first, and has no page after them.
pub const MOST: usize = 100;

pub struct Meetings {
    pub all: Loaded<Vec<Meeting>>,
    _followed: Subscription,
}

impl Meetings {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let mut this = Self {
            all: Loaded::Waiting,
            _followed: cx.follow(&["meet.meeting.", "rtc.call."], Self::read),
        };
        this.read(cx);
        this
    }

    pub fn read(&mut self, cx: &mut Context<Self>) {
        let input = MeetingListInput {
            limit: Some(MOST as i64),
        };
        cx.read::<MeetingList>("", input, |this, answer, _| {
            this.all.take(answer.map(|answer| answer.meetings));
        });
    }

    pub fn list(&self) -> &[Meeting] {
        self.all.ready().map_or(&[], Vec::as_slice)
    }
}

fn moment(text: &str) -> Option<i64> {
    let at: Timestamp = text.parse().ok()?;
    Some(at.as_millisecond())
}

/// When a meeting begins: for one that repeats, the time that is now or comes next.
pub fn start_of(meeting: &Meeting) -> Option<i64> {
    let next = meeting.occurrence.as_ref().map(|next| next.start.as_str());
    next.or(meeting.start_at.as_deref())
        .and_then(moment)
        .or(meeting.start)
}
pub fn end_of(meeting: &Meeting) -> Option<i64> {
    let next = meeting.occurrence.as_ref().map(|next| next.end.as_deref());
    next.unwrap_or(meeting.end_at.as_deref())
        .and_then(moment)
        .or(meeting.end)
}

/// Whether a meeting stands on a day of the reader's. One without a time stands on today while it runs, and on the
/// day it was made.
pub fn is_on(meeting: &Meeting, day: Date, clock: &Clock) -> bool {
    match start_of(meeting) {
        Some(start) => clock.at(start).date() == day,
        None => {
            day == clock.now().date()
                && (meeting.call.is_some() || clock.at(meeting.created_at).date() == day)
        }
    }
}

/// Whether the person may change it.
pub fn hosts(meeting: &Meeting) -> bool {
    matches!(meeting.you.as_str(), "host" | "cohost")
}

pub fn title_of(meeting: &Meeting, cx: &App) -> SharedString {
    match &meeting.title {
        Some(title) if !title.trim().is_empty() => title.clone().into(),
        _ => cx.text("meet.home.untitled"),
    }
}

/// The whole address of a meeting, as it is sent to others.
pub fn address_of(meeting: &Meeting, cx: &App) -> String {
    format!("{}/{}", Workspace::of(cx).api.address(), meeting.link)
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::{civil::date, tz::TimeZone};
    use ows_api::meet::meeting_get::{Call, Occurrence};
    use ows_ui::Language;

    fn clock() -> Clock {
        Clock {
            zone: TimeZone::fixed(jiff::tz::offset(8)),
            fixed: moment("2026-12-24T03:00:00Z")
                .and_then(|at| Timestamp::from_millisecond(at).ok()),
            ..Clock::new(Language::English)
        }
    }

    #[test]
    fn a_meeting_stands_on_the_readers_day() {
        let meeting = Meeting {
            start_at: Some("2026-12-17T17:00:00Z".into()),
            occurrence: Some(Occurrence {
                start: "2026-12-23T17:00:00Z".into(),
                ..Default::default()
            }),
            ..Default::default()
        };
        assert!(is_on(&meeting, date(2026, 12, 24), &clock()));
        assert!(!is_on(&meeting, date(2026, 12, 23), &clock()));
    }

    #[test]
    fn a_meeting_without_a_time_stands_on_today() {
        let mut meeting = Meeting {
            created_at: moment("2026-12-20T03:00:00Z").unwrap(),
            ..Default::default()
        };
        assert!(!is_on(&meeting, date(2026, 12, 24), &clock()));
        meeting.call = Some(Call::default());
        assert!(is_on(&meeting, date(2026, 12, 24), &clock()));
        assert!(!is_on(&meeting, date(2026, 12, 25), &clock()));
    }
}
