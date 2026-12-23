//! The places a link leads to: a day, an event, a search, a form that is filled in, a booking, a calendar's settings.

use crate::{
    Calendar,
    calls::work_in,
    form::{Kind, Meet, someone},
    layout::View,
    model::{Shown, may_manage},
    search::Asked,
};
use gpui::{Context, Window};
use jiff::{Timestamp, civil::Date, tz::TimeZone};
use ows_api::{
    calendar::{EventGet, EventGetInput, EventList, EventListInput, event_get::Event},
    contacts::{AddressbookSearch, AddressbookSearchInput},
};
use ows_client::CallError;
use ows_ui::{Loaded, Page, Route, When, Words, open, pick::Someone};

/// The day an event is on: that of the occurrence a link names, or its first.
fn day_of(event: &Event, occurrence: Option<&str>, zone: &TimeZone) -> Option<Date> {
    let day = |text: &str| {
        if let Ok(at) = text.parse::<Timestamp>() {
            return Some(zone.to_datetime(at).date());
        }
        text.get(..10)?.parse().ok()
    };
    occurrence.and_then(day).or_else(|| day(&event.time.start))
}

impl Calendar {
    /// Goes where a link leads that needs the calendars to be known.
    pub(crate) fn follow_link(
        &mut self,
        route: &Route,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(id) = route.get("manage") {
            let known = self.calendar(id).filter(|one| may_manage(one));
            if known.is_some() {
                self.ask_settings(id, window, cx);
            } else {
                self.trouble = Some(cx.text("calendar.anchor.unavailable"));
            }
        } else if let Some(who) = route.get("invite") {
            self.invite(who.trim().to_owned(), window, cx);
        } else if let Some(kind) = route.get("create") {
            let meet = if kind == "meeting" {
                Meet::Wanted
            } else {
                Meet::Unsaid
            };
            self.create_with(Kind::Event, vec![], meet, window, cx);
        } else if route.get("reconnect").is_some() || route.get("googleAuth").is_some() {
            let again = route.get("reconnect").or(route.get("account"));
            self.ask_outside(again.map(str::to_owned), window, cx);
        }
        cx.notify();
    }

    /// Opens an event with someone already invited.
    fn invite(&mut self, who: String, window: &mut Window, cx: &mut Context<Self>) {
        let asked = who.clone();
        work_in(
            cx,
            window,
            move |api| {
                let input = AddressbookSearchInput {
                    query: Some(asked.clone()),
                    sources: Some(vec!["directory".into()]),
                    kinds: Some(vec!["person".into(), "group".into()]),
                    limit: Some(8),
                    ..Default::default()
                };
                let found = api.call::<AddressbookSearch>(&input).ok()?.results;
                found.into_iter().find(|one| {
                    let email = one.email.as_ref();
                    one.id == asked || email.is_some_and(|it| it.eq_ignore_ascii_case(&asked))
                })
            },
            move |this, found, window, cx| {
                let guest = found.map_or_else(|| someone(&who, None, None), Someone::from);
                this.create_with(Kind::Event, vec![guest], Meet::Unsaid, window, cx);
            },
        );
    }

    /// Goes to the day of an event and opens it there.
    fn seek(&mut self, route: &Route, window: &mut Window, cx: &mut Context<Self>) {
        let text = |name: &str| {
            let text = route.get(name).map(|text| text.trim().to_owned());
            text.filter(|text| !text.is_empty())
        };
        let path = (route.part(1), route.part(2));
        let id = match path {
            (Some("event" | "events"), Some(id)) => Some(id.to_owned()),
            _ => text("event"),
        };
        let Some(id) = id else {
            self.trouble = Some(cx.text("calendar.anchor.unavailable"));
            return cx.notify();
        };
        let calendar = text("calendar");
        let occurrence = text("occurrence").or_else(|| text("start"));
        let view = route.part(1).and_then(View::of).unwrap_or(self.view);
        let (zone, name) = (Self::zone(cx), Self::zone_name(cx));
        work_in(
            cx,
            window,
            move |api| -> Result<Option<(Date, Shown)>, CallError> {
                let event = api.call::<EventGet>(&EventGetInput { event: id })?;
                if calendar.is_some_and(|calendar| calendar != event.calendar) {
                    return Ok(None);
                }
                let Some(day) = day_of(&event, occurrence.as_deref(), &zone) else {
                    return Ok(None);
                };
                let edge = |by: i32| {
                    let day = crate::layout::add_days(day, by);
                    crate::model::iso(crate::model::instant(day.at(0, 0, 0, 0), &zone))
                };
                let found = api.call::<EventList>(&EventListInput {
                    from: Some(edge(0)),
                    to: Some(edge(1)),
                    time_zone: Some(name),
                    ..Default::default()
                })?;
                let mut on = found.occurrences.unwrap_or_default().into_iter();
                let mut found = on.by_ref().filter(|one| one.event == event.id);
                let shown = found.find(|one| {
                    occurrence.as_ref().is_none_or(|start| {
                        let same = |text: &str| {
                            text == start
                                || text.parse::<Timestamp>().ok().is_some_and(|at| {
                                    start.parse::<Timestamp>().is_ok_and(|start| start == at)
                                })
                        };
                        same(&one.start) || same(&one.recurrence_id)
                    })
                });
                Ok(shown.and_then(Shown::of).map(|shown| (day, shown)))
            },
            move |this, answer, window, cx| match answer {
                Ok(Some((day, shown))) => {
                    this.turn(view, day, window, cx);
                    this.marked = Some(shown.it.id.clone());
                    let place = this.place_of(day, window);
                    this.show_event(shown, place, window, cx);
                }
                _ => this.trouble = Some(cx.text("calendar.anchor.unavailable")),
            },
        );
    }
}

impl Page for Calendar {
    fn go(&mut self, route: &Route, window: &mut Window, cx: &mut Context<Self>) {
        match (route.part(1), route.part(2)) {
            // To-dos are an app of their own here.
            (Some("tasks"), _) => {
                let mut tasks = route.clone();
                tasks.path.remove(0);
                return window.defer(cx, move |window, cx| open(tasks, window, cx));
            }
            (Some("booking"), Some(id)) => return self.show_booking(id, window, cx),
            (Some("event" | "events"), Some(_)) => return self.seek(route, window, cx),
            _ => {}
        }
        let only = route.get("projectCalendar").map(str::to_owned);
        if self.only != only {
            self.only = only;
            self.arrange(cx);
            cx.notify();
        }
        if let Some(view) = route.part(1).and_then(View::of) {
            let date = route.part(2).and_then(|date| date.parse().ok());
            let date = date.unwrap_or_else(|| cx.clock().now().date());
            self.turn(view, date, window, cx);
        }
        if route.get("search").is_some() {
            self.search(Asked::of(route).unwrap_or_default(), window, cx);
        } else if route.get("event").is_some() || route.get("passage").is_some() {
            self.seek(route, window, cx);
        } else if !route.query.is_empty() {
            self.link = Some(route.clone());
            self.go_on(window, cx);
        }
    }
}
impl Calendar {
    /// Follows a link as soon as the calendars are there.
    pub(crate) fn go_on(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if matches!(self.calendars, Loaded::Waiting) {
            return;
        }
        if let Some(route) = self.link.take() {
            cx.defer_in(window, move |this, window, cx| {
                this.follow_link(&route, window, cx);
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::{civil::date, tz::Offset};
    use ows_api::calendar::event_get::Time;

    fn event(start: &str) -> Event {
        Event {
            time: Time {
                start: start.into(),
                ..Default::default()
            },
            ..Default::default()
        }
    }

    #[test]
    fn a_link_leads_to_the_day_of_its_occurrence() {
        let zone = TimeZone::fixed(Offset::constant(9));
        let evening = event("2026-12-24T20:00:00Z");
        assert_eq!(day_of(&evening, None, &zone), Some(date(2026, 12, 25)));
        assert_eq!(
            day_of(&evening, Some("2026-12-31T20:00:00Z"), &zone),
            Some(date(2027, 1, 1))
        );
        assert_eq!(
            day_of(&event("2026-12-24"), None, &zone),
            Some(date(2026, 12, 24))
        );
        assert_eq!(
            day_of(&event("2026-12-24T10:00:00"), None, &zone),
            Some(date(2026, 12, 24))
        );
    }
}
