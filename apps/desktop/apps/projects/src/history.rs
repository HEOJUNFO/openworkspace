//! How an event of the project was planned before: every change since it was linked, or what was known at a moment.

use std::sync::Arc;

use gpui::{
    AnyElement, App, AppContext, Context, Entity, IntoElement, Render, SharedString, Subscription,
    Window, div, prelude::*, px,
};
use gpui_component::{
    Sizable,
    button::{Button, ButtonVariants},
    date_picker::{DatePicker, DatePickerEvent, DatePickerState},
};
use jiff::ToSpan;
use ows_api::Value;
use ows_client::{Api, api::Answer};
use ows_ui::{
    Calls, Named, Paints, When, Words,
    parts::{column, field, quiet, row, symbol, waiting_rows},
    pick::choice_button,
};
use serde_json::json;

use crate::{
    bits::small,
    goal::{Goal, zone},
    sources::{EVENT, Item, Kind, ms, start_of},
};

/// One version of an event, from when it was recorded until the next one took its place.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Entry {
    revision: i64,
    recorded: i64,
    superseded: Option<i64>,
    from: i64,
    until: Option<i64>,
    /// The time, the rule it repeats by and the occurrences that differ.
    schedule: Value,
}
#[derive(Clone, Debug)]
struct Past {
    entries: Vec<Entry>,
    version: i64,
}

fn key(event: &str) -> String {
    format!("source-history:{EVENT}:{event}")
}
/// The versions the calendar itself wrote down, the oldest first. What was read out of texts is no evidence here.
pub fn entries(facts: &[Value], workspace: &str, event: &str) -> Vec<Entry> {
    let known = |fact: &&Value| {
        let sources = fact["sources"]
            .as_array()
            .map(Vec::as_slice)
            .unwrap_or_default();
        let [source] = sources else { return false };
        let of = &source["resource"];
        fact["factKey"] == key(event).as_str()
            && fact["predicate"] == "schedule"
            && fact["subjectType"] == "Event"
            && fact["extracted"] != true
            && fact["inConflict"] != true
            && source["module"] == "calendar"
            && source["origin"] == "module"
            && of["workspace"] == workspace
            && of["type"] == EVENT
            && of["id"] == event
            && of["source"].is_null()
    };
    let mut entries = facts
        .iter()
        .filter(known)
        .filter_map(|fact| {
            let revision = match &fact["value"] {
                Value::String(text) => text.parse().ok()?,
                other => other.as_i64()?,
            };
            let schedule = fact["valueJson"].clone();
            (revision > 0 && schedule["time"].is_object()).then(|| Entry {
                revision,
                recorded: fact["recordedAt"].as_i64().unwrap_or_default(),
                superseded: fact["supersededAt"].as_i64(),
                from: fact["validFrom"].as_i64().unwrap_or_default(),
                until: fact["validTo"].as_i64(),
                schedule,
            })
        })
        .collect::<Vec<_>>();
    entries.sort_by_key(|entry| entry.revision);
    entries
}
/// What was known at a moment. A gap means that a version is missing: it is never filled with an earlier one.
pub fn known_at(entries: &[Entry], at: i64, version: i64) -> Option<&Entry> {
    let place = entries.iter().position(|entry| {
        entry.recorded <= at
            && entry.superseded.is_none_or(|end| at < end)
            && entry.from <= at
            && entry.until.is_none_or(|end| at < end)
    })?;
    let entry = &entries[place];
    let next = entries.get(place + 1).map(|next| next.revision);
    let whole =
        entry.revision == version || entry.revision < version && next == Some(entry.revision + 1);
    whole.then_some(entry)
}
/// What changed since the event was linked, the newest first.
pub fn changes(entries: &[Entry], linked: i64) -> Vec<&Entry> {
    let mut found = entries
        .iter()
        .enumerate()
        .filter(|(at, entry)| {
            let stands = entry.superseded.is_none_or(|end| end > linked);
            let new = at.checked_sub(1).is_none_or(|before| {
                let before = &entries[before];
                before.recorded < linked || before.schedule != entry.schedule
            });
            stands && new
        })
        .map(|(_, entry)| entry)
        .collect::<Vec<_>>();
    found.reverse();
    found
}

fn read(api: &Api, workspace: &str, event: &str) -> Answer<Option<Past>> {
    let answer = api.call_value("knowledge.fact.history", &json!({ "factKey": key(event) }))?;
    let facts = answer["versions"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    let entries = entries(facts, workspace, event);
    if entries.is_empty() {
        return Ok(None);
    }
    let now = api.call_value("calendar.event.get", &json!({ "event": event }))?;
    let version = now["version"].as_i64().unwrap_or_default();
    Ok((version > 0 && now["hidden"] != true).then_some(Past { entries, version }))
}

/// The moments one looks back from: when a report was made and when a request was sent.
fn moments(api: &Api, project: &str) -> Vec<(i64, String)> {
    let answer = api.call_value(
        &format!("{}.report.list", crate::sources::PROJECT),
        &json!({ "projectId": project }),
    );
    let answer = answer.unwrap_or_default();
    let reports = answer["reports"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    reports
        .iter()
        .filter_map(|one| {
            let at = ms(one["createdAt"].as_str()?)?;
            Some((at, one["title"].as_str()?.to_owned()))
        })
        .collect()
}

pub struct History {
    goal: Entity<Goal>,
    open: bool,
    event: Option<String>,
    past: Option<Option<Arc<Past>>>,
    moments: Vec<(i64, String)>,
    day: Option<Entity<DatePickerState>>,
    /// The moment that is looked at, with whether it is one of the list.
    at: Option<(i64, bool)>,
    turn: usize,
    _heard: Option<Subscription>,
}
impl History {
    pub fn new(goal: Entity<Goal>, _: &mut Context<Self>) -> Self {
        Self {
            goal,
            open: false,
            event: None,
            past: None,
            moments: vec![],
            day: None,
            at: None,
            turn: 0,
            _heard: None,
        }
    }
    /// Each visible event once, with when it was linked first.
    fn events(&self, cx: &App) -> Vec<(Item, i64)> {
        let mut found: Vec<(Item, i64)> = vec![];
        for one in self.goal.read(cx).all().iter() {
            let linked = ms(&one.binding.added_at).unwrap_or_default();
            let items = match &one.occurrences {
                Some(occurrences) => occurrences.as_slice(),
                None => one.item.as_slice(),
            };
            for item in items.iter().filter(|item| item.kind == Kind::Event) {
                match found.iter_mut().find(|(known, _)| known.id == item.id) {
                    Some((_, first)) => *first = linked.min(*first),
                    None => found.push((item.clone(), linked)),
                }
            }
        }
        found
    }
    fn unfold(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open = !self.open;
        cx.notify();
        if !self.open || self.day.is_some() {
            return;
        }
        let day = cx.new(|cx| DatePickerState::new(window, cx));
        self._heard = Some(cx.subscribe(&day, |this, _, event, cx| {
            let DatePickerEvent::Change(date) = event;
            let end = date.start().map(|date| date.date().saturating_add(1.day()));
            this.at = end.map(|end| (start_of(end, &zone(cx)) - 1, false));
            cx.notify();
        }));
        self.day = Some(day);
        let project = self.goal.read(cx).id.clone();
        cx.work(
            move |api| moments(&api, &project),
            |this, moments, _| this.moments = moments,
        );
        let first = self.events(cx).first().map(|(item, _)| item.id.clone());
        if let Some(first) = first {
            self.look(first, cx);
        }
    }
    fn look(&mut self, event: String, cx: &mut Context<Self>) {
        self.turn += 1;
        self.past = None;
        let (turn, workspace) = (self.turn, self.goal.read(cx).workspace());
        let id = event.clone();
        self.event = Some(event);
        cx.work(
            move |api| read(&api, &workspace, &id),
            move |this, past, _| {
                if this.turn == turn {
                    this.past = Some(past.ok().flatten().map(Arc::new));
                }
            },
        );
        cx.notify();
    }
    fn all_changes(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.at = None;
        if let Some(day) = &self.day {
            let none = gpui_component::calendar::Date::Single(None);
            day.update(cx, |day, cx| day.set_date(none, window, cx));
        }
        cx.notify();
    }

    fn time(time: &Value, cx: &App) -> SharedString {
        let clock = cx.clock();
        let words = |from: String, to: String| {
            cx.text_with(
                "projects.panel.range",
                &[("from", from.into()), ("to", to.into())],
            )
        };
        if time["kind"] == "allDay" {
            let day = |at: &str| {
                time[at]
                    .as_str()
                    .and_then(|day| day.get(..10)?.parse().ok())
            };
            let (Some(first), Some(end)) = (day("start"), day("end")) else {
                return cx.text("projects.schedule.unknown");
            };
            let end: jiff::civil::Date = end;
            return clock
                .dates(first, end.saturating_sub(1.day()).max(first))
                .into();
        }
        let at = |at: &str| {
            let text = time[at].as_str()?;
            // A time that is bound to a place carries the place beside it.
            let zone = time["timeZone"]
                .as_str()
                .and_then(|zone| jiff::tz::TimeZone::get(zone).ok());
            let local = || {
                let civil = text.parse::<jiff::civil::DateTime>().ok()?;
                let at = civil.to_zoned_datetime(zone?).ok()?;
                Some(at.timestamp().as_millisecond())
            };
            ms(text).or_else(local)
        };
        match (at("start"), at("end")) {
            (Some(start), Some(end)) => {
                let write = |at: i64| format!("{} {}", clock.date(at), clock.time(at));
                words(write(start), write(end))
            }
            _ => cx.text("projects.schedule.unknown"),
        }
    }
    fn draw_entry(entry: &Entry, cx: &App) -> AnyElement {
        let paint = cx.paint();
        let schedule = &entry.schedule;
        let rule = schedule["recurrence"].as_str().map(|rule| {
            small(
                cx.text_with(
                    "projects.schedule.repeats",
                    &[("rule", rule.to_owned().into())],
                ),
                false,
                cx,
            )
        });
        let others = schedule["overrides"]
            .as_array()
            .map(Vec::as_slice)
            .unwrap_or_default();
        let others = others.iter().map(|one| {
            let id = one["recurrenceId"].as_str().unwrap_or_default();
            let time = if one["time"].is_object() && one["cancelled"] != true {
                Self::time(&one["time"], cx)
            } else {
                cx.text("projects.schedule.skipped")
            };
            small(format!("{id} \u{b7} {time}"), false, cx)
        });
        let recorded = cx.long(entry.recorded);
        column()
            .relative()
            .gap(px(2.))
            .px(px(12.))
            .py(px(8.))
            .border_l_2()
            .border_color(paint.primary)
            .child(Self::time(&schedule["time"], cx))
            .children(rule)
            .children(others.collect::<Vec<_>>())
            .child(small(
                cx.text_with("projects.schedule.recorded", &[("at", recorded.into())]),
                false,
                cx,
            ))
            .named(format!("version {}", entry.revision))
            .into_any_element()
    }
    fn draw_past(&self, linked: i64, cx: &App) -> AnyElement {
        let past = match &self.past {
            None => return waiting_rows(2).into_any_element(),
            Some(None) => {
                return quiet(cx.text("projects.schedule.unavailable"), cx).into_any_element();
            }
            Some(Some(past)) => past,
        };
        if let Some((at, _)) = self.at {
            let known = (at >= linked)
                .then(|| known_at(&past.entries, at, past.version))
                .flatten();
            return match known {
                Some(entry) => Self::draw_entry(entry, cx),
                None => quiet(cx.text("projects.schedule.unknown"), cx).into_any_element(),
            };
        }
        let behind = past
            .entries
            .last()
            .is_some_and(|last| last.revision != past.version);
        let lines = changes(&past.entries, linked)
            .into_iter()
            .map(|entry| Self::draw_entry(entry, cx));
        column()
            .gap(px(8.))
            .children(behind.then(|| quiet(cx.text("projects.schedule.partial"), cx)))
            .children(lines.collect::<Vec<_>>())
            .into_any_element()
    }
}
impl Render for History {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let events = self.events(cx);
        if events.is_empty() {
            return column();
        }
        let toggle = Button::new("event-history")
            .ghost()
            .small()
            .icon(
                symbol(if self.open {
                    "keyboard_arrow_down"
                } else {
                    "chevron_right"
                })
                .size(px(16.)),
            )
            .label(cx.text("projects.schedule.history"))
            .on_click(cx.listener(|this, _, window, cx| this.unfold(window, cx)))
            .named("event-history");
        let line = column().gap(px(12.)).child(row().child(toggle));
        if !self.open {
            return line;
        }
        let current = events
            .iter()
            .find(|(item, _)| Some(&item.id) == self.event.as_ref());
        let (item, linked) = current.unwrap_or(&events[0]).clone();
        let named = |item: &Item| {
            let when = item
                .start
                .map(|at| format!(" \u{b7} {}", cx.long(at)))
                .unwrap_or_default();
            SharedString::from(format!("{}{when}", item.title))
        };
        let choices = events
            .iter()
            .map(|(item, _)| (item.id.clone(), named(item)))
            .collect();
        let this = cx.entity().downgrade();
        let which = choice_button(
            "history-event",
            &item.id,
            choices,
            move |id: String, _, cx| {
                let _ = this.update(cx, |this, cx| this.look(id, cx));
            },
        );
        let asked = self
            .goal
            .read(cx)
            .asked
            .ready()
            .cloned()
            .unwrap_or_default();
        let sent = asked.iter().filter_map(|one| one.request.as_ref());
        let mut moments = self.moments.clone();
        moments.extend(sent.map(|request| (request.created_at, request.title.clone())));
        moments.sort_by_key(|(at, _)| std::cmp::Reverse(*at));
        let moment = (!moments.is_empty()).then(|| {
            let mut choices = vec![(0, cx.text("projects.schedule.all"))];
            choices.extend(moments.iter().map(|(at, title)| {
                (
                    *at,
                    SharedString::from(format!("{title} \u{b7} {}", cx.long(*at))),
                )
            }));
            let at = self
                .at
                .filter(|(_, listed)| *listed)
                .map_or(0, |(at, _)| at);
            let this = cx.entity().downgrade();
            let choose = choice_button(
                "history-moment",
                &at,
                choices,
                move |at: i64, window, cx| {
                    let _ = this.update(cx, |this, cx| {
                        this.all_changes(window, cx);
                        this.at = (at > 0).then_some((at, true));
                    });
                },
            );
            field(cx.text("projects.schedule.moment"), row().child(choose), cx)
        });
        let every = self.at.is_some().then(|| {
            Button::new("all-changes")
                .ghost()
                .small()
                .label(cx.text("projects.schedule.all"))
                .on_click(cx.listener(|this, _, window, cx| this.all_changes(window, cx)))
                .named("all-changes")
        });
        let day = self.day.as_ref().map(|day| {
            let day = div()
                .relative()
                .w(px(170.))
                .child(DatePicker::new(day).small().cleanable(true))
                .named("history-day");
            field(cx.text("projects.schedule.day"), day, cx)
        });
        line.child(quiet(cx.text("projects.schedule.scope"), cx))
            .child(
                row()
                    .flex_wrap()
                    .items_end()
                    .gap(px(14.))
                    .child(field(
                        cx.text("projects.panel.kind.event"),
                        row().child(which),
                        cx,
                    ))
                    .children(day)
                    .children(moment)
                    .children(every),
            )
            .child(self.draw_past(linked, cx))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(revision: i64, recorded: i64, superseded: Option<i64>, start: &str) -> Entry {
        Entry {
            revision,
            recorded,
            superseded,
            from: recorded,
            until: None,
            schedule: json!({ "time": { "start": start } }),
        }
    }

    #[test]
    fn a_missing_version_is_not_filled() {
        let all = [
            entry(1, 100, Some(200), "a"),
            entry(2, 200, Some(300), "b"),
            entry(4, 400, None, "c"),
        ];
        assert_eq!(known_at(&all, 150, 4).map(|entry| entry.revision), Some(1));
        assert_eq!(known_at(&all, 250, 4), None);
        assert_eq!(known_at(&all, 450, 4).map(|entry| entry.revision), Some(4));
        assert_eq!(known_at(&all, 450, 5), None);
        assert_eq!(known_at(&all, 50, 4), None);
    }

    #[test]
    fn changes_begin_with_the_link() {
        let all = [
            entry(1, 100, Some(200), "a"),
            entry(2, 200, Some(300), "b"),
            entry(3, 300, Some(400), "b"),
            entry(4, 400, None, "c"),
        ];
        let shown = |linked| {
            changes(&all, linked)
                .iter()
                .map(|entry| entry.revision)
                .collect::<Vec<_>>()
        };
        assert_eq!(shown(0), [4, 2, 1]);
        assert_eq!(shown(250), [4, 3, 2]);
    }
}
