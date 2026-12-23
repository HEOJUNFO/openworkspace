//! The days a timeline shows, and what moving a task by days does to its times.

use jiff::{
    Timestamp, ToSpan,
    civil::{Date, DateTime},
    tz::TimeZone,
};
use ows_api::projects::project_get::{Dependency, Project};

use crate::{
    goal::Record,
    sources::{Item, Kind},
};

/// How wide a day may be drawn.
pub const WIDTHS: [f32; 4] = [26., 36., 55., 86.];

pub fn day_of(ms: i64, zone: &TimeZone) -> Date {
    local(ms, zone).date()
}
fn local(ms: i64, zone: &TimeZone) -> DateTime {
    let at = Timestamp::from_millisecond(ms).unwrap_or_default();
    at.to_zoned_datetime(zone.clone()).datetime()
}
/// The first and the last day of something. What ends at midnight ends on the day before.
pub fn days_of(item: &Item, zone: &TimeZone) -> Option<(Date, Date)> {
    let start = item.start?;
    let end = item
        .end
        .filter(|end| *end > start)
        .map_or(start, |end| end - 1);
    Some((day_of(start, zone), day_of(end, zone)))
}

#[derive(Clone, Debug, PartialEq)]
pub struct Axis {
    pub origin: Date,
    pub length: i32,
    pub today: i32,
    /// The part something is in.
    pub first: i32,
    pub last: i32,
}
impl Axis {
    pub fn of(goal: &Project, items: &[Item], today: Date, zone: &TimeZone) -> Self {
        let plan = goal.plan();
        let mut days = plan
            .milestones
            .iter()
            .map(|mark| mark.date.as_str())
            .chain(
                plan.baselines
                    .iter()
                    .flatten()
                    .flat_map(|one| [one.start.as_str(), one.end.as_str()]),
            )
            .filter_map(|day| day.parse::<Date>().ok())
            .collect::<Vec<_>>();
        days.extend(goal.deadline().map(|at| day_of(at, zone)));
        days.extend(
            items
                .iter()
                .filter_map(|item| days_of(item, zone))
                .flat_map(|(a, b)| [a, b]),
        );
        // A year on either side is as far as a timeline is any use, however far away one date may be.
        let near = |day: &Date| (between(today, *day)).abs() <= 366;
        days.retain(near);
        let first = days.iter().min().copied().unwrap_or(today);
        let last = days.iter().max().copied().unwrap_or(today);
        let origin = first.min(today).saturating_sub(21.days());
        let end = last.max(today).saturating_add(42.days());
        Self {
            origin,
            length: (between(origin, end) + 1).max(120),
            today: between(origin, today),
            first: between(origin, first),
            last: between(origin, last),
        }
    }
    pub fn index(&self, day: Date) -> i32 {
        between(self.origin, day)
    }
    pub fn at(&self, index: i32) -> Date {
        self.origin.saturating_add(i64::from(index).days())
    }
}
pub fn between(first: Date, last: Date) -> i32 {
    first.until(last).map_or(0, |span| span.get_days())
}

/// Which part of a bar is taken hold of.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Part {
    All,
    Start,
    End,
}
/// The new times of a task.
#[derive(Clone, Debug, PartialEq)]
pub enum Moved {
    Block {
        start: DateTime,
        end: DateTime,
        zone: String,
    },
    /// A day alone, or a day and a time of it.
    Due { due: String, zone: Option<String> },
}
/// Moves a task by whole days in its own zone, so that its hour stays the same when the clocks change.
pub fn shift(item: &Item, days: i32, part: Part, zone: &TimeZone) -> Option<Moved> {
    let own = item.zone.as_ref().and_then(|zone| TimeZone::get(zone).ok());
    let zone = own.unwrap_or_else(|| zone.clone());
    let name = zone.iana_name().unwrap_or("UTC").to_owned();
    let start = item.start?;
    let by = i64::from(days).days();
    let moved = |at: i64, moves: bool| {
        let at = local(at, &zone);
        if moves {
            at.checked_add(by).ok()
        } else {
            Some(at)
        }
    };
    if let Some(end) = item.end {
        let start = moved(start, part != Part::End)?;
        let end = moved(end, part != Part::Start)?;
        return (end > start).then_some(Moved::Block {
            start,
            end,
            zone: name,
        });
    }
    let day = item.due_date.as_ref()?.parse::<Date>().ok()?;
    if item.due_at.is_some() {
        let due = moved(start, true)?.strftime("%Y-%m-%dT%H:%M").to_string();
        return Some(Moved::Due {
            due,
            zone: Some(name),
        });
    }
    let due = day.checked_add(by).ok()?.to_string();
    Some(Moved::Due { due, zone: None })
}

/// Why a task may not go as it is planned.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Warning {
    /// It is planned before what it waits for ends.
    Overlap,
    /// What it waits for is still open.
    Blocked,
}
/// The warning of a task with the name of what it waits for.
pub fn warning(task: &Item, tasks: &[Item], links: &[Dependency]) -> Option<(Warning, String)> {
    if task.kind != Kind::Task || task.done() {
        return None;
    }
    let before = links.iter().filter(|link| link.after == task.id);
    let before = before.filter_map(|link| tasks.iter().find(|one| one.id == link.before));
    let open = before.filter(|one| !one.done()).collect::<Vec<_>>();
    let clash = open.iter().find(|one| clashes(one, task));
    let clash = clash.map(|one| (Warning::Overlap, one.title.clone()));
    clash.or_else(|| Some((Warning::Blocked, open.first()?.title.clone())))
}
/// Whether one task is planned before the open one it waits for ends.
pub fn clashes(before: &Item, after: &Item) -> bool {
    let end = before.end.or(before.start).unwrap_or_default();
    !before.done() && after.start.is_some_and(|start| end > start)
}

/// How something in the schedule stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State {
    Planned,
    Done,
    Late,
    Event,
}
pub fn state(item: &Item) -> State {
    if item.kind != Kind::Task {
        return State::Event;
    }
    let after_due = item.end.zip(item.due).is_some_and(|(end, due)| end > due);
    if item.done() {
        State::Done
    } else if item.overdue || after_due {
        State::Late
    } else {
        State::Planned
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sources::ms;
    use jiff::civil::date;

    fn block(start: &str, end: &str, zone: &str) -> Item {
        Item {
            kind: Kind::Task,
            start: ms(start),
            end: ms(end),
            zone: Some(zone.into()),
            ..Item::default()
        }
    }

    #[test]
    fn a_task_keeps_its_hour_when_the_clocks_change() {
        // New York goes to summer time on 8 March 2026.
        let task = block(
            "2026-03-06T14:00:00Z",
            "2026-03-06T15:00:00Z",
            "America/New_York",
        );
        let Some(Moved::Block { start, end, zone }) = shift(&task, 3, Part::All, &TimeZone::UTC)
        else {
            panic!("a block");
        };
        assert_eq!(start, date(2026, 3, 9).at(9, 0, 0, 0));
        assert_eq!(end, date(2026, 3, 9).at(10, 0, 0, 0));
        assert_eq!(zone, "America/New_York");
        // An end cannot be dragged before the beginning.
        assert_eq!(shift(&task, -1, Part::End, &TimeZone::UTC), None);
    }

    #[test]
    fn a_task_with_only_a_day_moves_that() {
        let task = Item {
            kind: Kind::Task,
            start: ms("2026-03-02T00:00:00Z"),
            due_date: Some("2026-03-02".into()),
            ..Item::default()
        };
        let moved = shift(&task, 5, Part::All, &TimeZone::UTC);
        assert_eq!(
            moved,
            Some(Moved::Due {
                due: "2026-03-07".into(),
                zone: None
            })
        );
    }

    #[test]
    fn a_day_that_ends_at_midnight_is_one_day() {
        let day = block("2026-03-02T00:00:00Z", "2026-03-03T00:00:00Z", "UTC");
        assert_eq!(
            days_of(&day, &TimeZone::UTC),
            Some((date(2026, 3, 2), date(2026, 3, 2)))
        );
    }

    #[test]
    fn what_waits_for_an_open_task_is_warned_of() {
        let mut first = block("2026-03-02T09:00:00Z", "2026-03-04T09:00:00Z", "UTC");
        first.id = "a".into();
        first.title = "Draft".into();
        let mut then = block("2026-03-03T09:00:00Z", "2026-03-05T09:00:00Z", "UTC");
        then.id = "b".into();
        let links = [Dependency {
            before: "a".into(),
            after: "b".into(),
        }];
        let warned = |all: &[Item; 2]| warning(&all[1], all, &links).map(|one| one.0);
        assert_eq!(
            warned(&[first.clone(), then.clone()]),
            Some(Warning::Overlap)
        );
        then.start = ms("2026-03-04T09:00:00Z");
        assert_eq!(
            warned(&[first.clone(), then.clone()]),
            Some(Warning::Blocked)
        );
        first.status = "done".into();
        assert_eq!(warned(&[first, then]), None);
    }

    #[test]
    fn the_axis_holds_today_and_every_near_date() {
        let mut goal = Project {
            deadline_at: Some("2026-04-10T00:00:00Z".into()),
            ..Project::default()
        };
        let today = date(2026, 3, 2);
        let axis = Axis::of(&goal, &[], today, &TimeZone::UTC);
        assert_eq!(axis.at(axis.today), today);
        assert!(axis.index(date(2026, 4, 10)) < axis.length);
        goal.deadline_at = Some("2046-04-10T00:00:00Z".into());
        assert!(Axis::of(&goal, &[], today, &TimeZone::UTC).length < 400);
    }
}
