//! The form of an event that is there already, to change it or to begin another like it.

use crate::{
    form::{FILE, Form, Kind, MEETING, Meet, Start, someone},
    marks,
    model::own_dates,
    slot::Slot,
};
use gpui::{Context, Window};
use jiff::{civil::DateTime, tz::TimeZone};
use ows_api::calendar::{
    calendar_list::Calendar as Shared, event_get::Event, event_list::Occurrence,
};

impl Form {
    /// The form of an event that is there, on its own zone's clock. An occurrence is shown at its own time.
    pub fn of(
        event: Event,
        occurrence: Option<Occurrence>,
        calendars: &[Shared],
        with_meeting: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let time = occurrence.as_ref().map_or(&event.time, |one| &one.time);
        let here = crate::Calendar::zone_name(cx);
        let zone = time.time_zone.clone().unwrap_or(here);
        let there = TimeZone::get(&zone).unwrap_or(TimeZone::UTC);
        let local = |text: &str| -> Option<DateTime> {
            match text.parse::<jiff::Timestamp>() {
                Ok(at) => Some(there.to_datetime(at)),
                Err(_) => text.parse().ok(),
            }
        };
        let slot = match own_dates(time) {
            Some((first, last)) => Slot::days(first, last),
            None => {
                let start = local(&time.start).unwrap_or_default();
                let end = local(&time.end).unwrap_or(start);
                Slot {
                    first: start.date(),
                    last: end.date(),
                    start: start.time(),
                    end: end.time(),
                    all_day: false,
                }
            }
        };
        let meeting = event.attachments.iter().find(|one| one.r#type == MEETING);
        let meet = match meeting {
            Some(meeting) => Meet::Attached(meeting.id.clone()),
            None if with_meeting => Meet::Wanted,
            None => Meet::None,
        };
        // An occurrence's guests are the event's, and those invited to that occurrence alone.
        let alone = occurrence.as_ref().and_then(|one| {
            let known = event.occurrences.as_ref()?;
            known
                .iter()
                .find(|other| other.recurrence_id == one.recurrence_id)
        });
        let excluded = alone
            .and_then(|one| one.excluded.clone())
            .unwrap_or_default();
        let invited = event
            .attendees
            .iter()
            .filter(|one| !excluded.contains(&one.id))
            .chain(alone.iter().flat_map(|one| &one.attendees));
        let mut guests: Vec<_> = invited
            .map(|one| someone(&one.id, one.name.as_deref(), one.picture.clone()))
            .collect();
        let outside = event.external_attendees.iter().flatten();
        guests.extend(outside.map(|address| someone(address, None, None)));
        let lines = event.description_lines.iter().flatten();
        let start = Start {
            kind: Kind::of(event.event_kind.as_deref()),
            title: event.title.clone(),
            calendar: Some(event.calendar.clone()),
            location: event.location.clone().unwrap_or_default(),
            description: (
                lines.map(marks::alike).collect(),
                event.description.clone().unwrap_or_default(),
            ),
            rule: event.recurrence.clone(),
            guests,
            meet,
            full: true,
            event: Some(event.id.clone()),
            ..Start::at(slot, zone)
        };
        let mut this = Self::new(start, calendars, window, cx);
        let note = event.decline_message.clone().unwrap_or_default();
        this.decline_note
            .update(cx, |field, cx| field.set_value(note, window, cx));
        this.take_after(&event, window, cx);
        this.decline = event.auto_decline.unwrap_or(true);
        let rooms = event.resources.iter().flatten();
        this.booked = rooms.map(|one| one.id.clone()).collect();
        this.settings_open = true;
        this.event = Some((event, occurrence));
        let mut before = this.content(cx);
        before.meet = matches!(this.meet, Meet::Attached(_));
        this.before = Some(before);
        this.asked_rooms.clear();
        this.settle_guests(window, cx);
        this.follow_times(window, cx);
        this
    }

    /// What an event is besides its words, its time and who comes. A copy has it too: what was private stays so.
    pub(crate) fn take_after(
        &mut self,
        event: &Event,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.color = event.color.clone();
        self.busy = Some(event.busy);
        self.visibility = event.visibility.clone();
        self.reminder = event.reminder_minutes;
        if let Some(minutes) = self.reminder {
            self.minutes.update(cx, |field, cx| {
                field.set_value(minutes.to_string(), window, cx);
            });
        }
        if let Some(own) = &event.guest_permissions {
            self.permissions = marks::alike(own);
        } else {
            self.permissions.invite = false;
        }
        let files = event.attachments.iter().filter(|one| one.r#type == FILE);
        self.files = files.map(|one| (one.id.clone(), None)).collect();
    }
}
