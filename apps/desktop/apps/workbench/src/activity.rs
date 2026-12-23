//! What a person did and has before them, counted by day. Nothing here reads or draws: it is given what the apps
//! answered, and says what follows from it.

use crate::period::Range;
use jiff::civil::Date;
use ows_api::todos::item_list::Item;
use ows_ui::when::Clock;
use std::collections::{HashMap, HashSet};

/// The app something happened in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Tasks,
    Calendar,
    Drive,
    Mail,
    Chat,
    Approvals,
}
impl Kind {
    pub const ALL: [Self; 6] = [
        Self::Tasks,
        Self::Calendar,
        Self::Drive,
        Self::Mail,
        Self::Chat,
        Self::Approvals,
    ];
    /// Its name in the texts, and in what the workspace records.
    pub fn id(self) -> &'static str {
        match self {
            Self::Tasks => "tasks",
            Self::Calendar => "calendar",
            Self::Drive => "drive",
            Self::Mail => "mail",
            Self::Chat => "chat",
            Self::Approvals => "approvals",
        }
    }
    pub fn icon(self) -> &'static str {
        match self {
            Self::Tasks => "check",
            Self::Calendar => "calendar_month",
            Self::Drive => "description",
            Self::Mail => "mail",
            Self::Chat => "forum",
            Self::Approvals => "assignment",
        }
    }
    /// The module of the workspace it needs.
    pub fn module(self) -> &'static str {
        match self {
            Self::Tasks => "todos",
            other => other.id(),
        }
    }
    /// Its own place.
    pub fn link(self) -> &'static str {
        match self {
            Self::Tasks => "#/calendar/tasks",
            Self::Calendar => "#/calendar",
            Self::Drive => "#/files",
            Self::Mail => "#/mail",
            Self::Chat => "#/chat",
            Self::Approvals => "#/approvals",
        }
    }
    /// Whether the workspace records what people do there. The others are asked for what they hold.
    pub fn is_recorded(self) -> bool {
        !matches!(self, Self::Calendar | Self::Mail)
    }
}

/// Something that happened, and where it leads.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Record {
    pub kind: Option<Kind>,
    /// What was done: the end of a text id, such as `completed`.
    pub action: &'static str,
    pub title: String,
    pub link: String,
    pub at: i64,
    /// When it ends, for what has hours.
    pub end: Option<i64>,
    /// What it is about, as projects name it: `drive.file/<id>`.
    pub resource: String,
    /// The calendar it is in, as projects name it.
    pub calendar: Option<String>,
    pub detail: String,
    /// What sort of file it is.
    pub file: Option<String>,
    pub who: Option<Who>,
    pub unread: bool,
    pub mentions: i64,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Who {
    pub id: String,
    pub name: String,
}
impl Record {
    pub fn is(&self, kind: Kind) -> bool {
        self.kind == Some(kind)
    }
}

/// What happened on a day, or in a month.
#[derive(Clone, Debug, PartialEq)]
pub struct Bucket {
    pub date: Date,
    pub start: i64,
    /// The latest first, by their places among the records.
    pub records: Vec<usize>,
}

/// Sorts what happened into days, the latest first. Saves of a file and messages of a conversation are no work of
/// their own: each counts once a day, and as made on the day it was made.
pub fn by_day(range: &Range, mut records: Vec<Record>) -> (Vec<Record>, Vec<Bucket>) {
    records.retain(|record| range.has(record.at));
    records.sort_by_key(|record| std::cmp::Reverse(record.at));
    let mut kept: Vec<Record> = vec![];
    let mut seen: HashMap<(usize, String), usize> = HashMap::new();
    let mut buckets: Vec<_> = range
        .days
        .iter()
        .map(|(date, start)| Bucket {
            date: *date,
            start: *start,
            records: vec![],
        })
        .collect();
    for record in records {
        let day = range.day_of(record.at);
        let folds = matches!(record.kind, Some(Kind::Drive | Kind::Chat));
        if folds && !record.resource.is_empty() {
            let key = (day, record.resource.clone());
            if let Some(latest) = seen.get(&key) {
                if record.action == "created" {
                    kept[*latest].action = "created";
                }
                continue;
            }
            seen.insert(key, kept.len());
        }
        buckets[day].records.push(kept.len());
        kept.push(record);
    }
    (kept, buckets)
}

/// The same by month, for a period too long for its days.
pub fn by_month(days: &[Bucket]) -> Vec<Bucket> {
    let mut months: Vec<Bucket> = vec![];
    for day in days {
        let date = day.date.first_of_month();
        if months.last().is_none_or(|month| month.date != date) {
            months.push(Bucket {
                date,
                start: day.start,
                records: vec![],
            });
        }
        if let Some(month) = months.last_mut() {
            // The latest first, here too.
            month.records.splice(0..0, day.records.iter().copied());
        }
    }
    months
}

/// How a to-do stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Done,
    Pending,
    Overdue,
}
impl State {
    pub const ALL: [Self; 3] = [Self::Done, Self::Pending, Self::Overdue];
    pub fn id(self) -> &'static str {
        match self {
            Self::Done => "done",
            Self::Pending => "pending",
            Self::Overdue => "overdue",
        }
    }
}

/// A to-do that is the person's to do.
#[derive(Clone, Debug, PartialEq)]
pub struct Mine {
    /// Its place among those that were read.
    pub item: usize,
    pub due: Option<i64>,
    pub state: State,
    /// Whether it is due in the period.
    pub in_period: bool,
}

pub fn moment(text: &str) -> Option<i64> {
    let time: jiff::Timestamp = text.parse().ok()?;
    Some(time.as_millisecond())
}

/// The to-dos of a person, those due first at the top.
pub fn my_tasks(items: &[Item], me: &str, range: &Range, clock: &Clock) -> Vec<Mine> {
    let mut mine: Vec<_> = items
        .iter()
        .enumerate()
        .filter(|(_, item)| {
            let whose = item.assigned_to.as_ref().unwrap_or(&item.owner);
            item.state != "dismissed" && whose.id == me
        })
        .map(|(at, item)| {
            let due = item.due.as_ref().and_then(|due| match &due.at {
                Some(at) => moment(at),
                None => {
                    let date: Date = due.date.parse().ok()?;
                    Some(crate::period::begins(date, &clock.zone))
                }
            });
            let day = due.map(|due| clock.at(due).date());
            Mine {
                item: at,
                due,
                state: if item.state == "done" {
                    State::Done
                } else if item.overdue {
                    State::Overdue
                } else {
                    State::Pending
                },
                in_period: day.is_some_and(|day| day >= range.first() && day <= range.due_through),
            }
        })
        .collect();
    mine.sort_by_key(|one| one.due.unwrap_or(i64::MAX));
    mine
}

/// For each project, by the resources that belong to it, what happened with them: the latest first.
pub fn linked<'a>(
    projects: impl Iterator<Item = &'a [String]>,
    records: &[Record],
) -> Vec<Vec<usize>> {
    projects
        .map(|resources| {
            let resources: HashSet<&str> = resources.iter().map(String::as_str).collect();
            let has = |resource: &str| resources.contains(resource);
            records
                .iter()
                .enumerate()
                .filter(|(_, record)| {
                    has(&record.resource) || record.calendar.as_deref().is_some_and(has)
                })
                .map(|(at, _)| at)
                .collect()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::period::{Period, begins};
    use jiff::{civil::date, tz::TimeZone};
    use ows_ui::Language;

    fn clock() -> Clock {
        Clock {
            zone: TimeZone::UTC,
            fixed: Some("2026-12-24T12:00:00Z".parse().unwrap()),
            ..Clock::new(Language::English)
        }
    }
    fn record(kind: Kind, action: &'static str, resource: &str, at: &str) -> Record {
        Record {
            kind: Some(kind),
            action,
            resource: resource.into(),
            at: moment(at).unwrap(),
            ..Default::default()
        }
    }

    #[test]
    fn a_file_counts_once_a_day() {
        let range = Range::new(&clock(), Period::Last(2));
        let (records, days) = by_day(
            &range,
            vec![
                record(
                    Kind::Drive,
                    "created",
                    "drive.file/a",
                    "2026-12-23T08:00:00Z",
                ),
                record(
                    Kind::Drive,
                    "edited",
                    "drive.file/a",
                    "2026-12-23T09:00:00Z",
                ),
                record(
                    Kind::Drive,
                    "edited",
                    "drive.file/a",
                    "2026-12-24T09:00:00Z",
                ),
                record(
                    Kind::Tasks,
                    "completed",
                    "todos.item/a",
                    "2026-12-24T10:00:00Z",
                ),
                record(
                    Kind::Tasks,
                    "completed",
                    "todos.item/a",
                    "2026-12-24T11:00:00Z",
                ),
                record(
                    Kind::Drive,
                    "edited",
                    "drive.file/b",
                    "2026-12-22T23:59:00Z",
                ),
            ],
        );
        let actions: Vec<_> = records.iter().map(|one| one.action).collect();
        assert_eq!(actions, ["completed", "completed", "edited", "created"]);
        assert_eq!(days[0].records, [3]);
        assert_eq!(days[1].records, [0, 1, 2]);
    }

    #[test]
    fn months_hold_their_days_with_the_latest_first() {
        let range = Range::new(&clock(), Period::Last(60));
        let (records, days) = by_day(
            &range,
            vec![
                record(Kind::Tasks, "completed", "a", "2026-11-02T08:00:00Z"),
                record(Kind::Tasks, "completed", "b", "2026-11-30T08:00:00Z"),
                record(Kind::Tasks, "completed", "c", "2026-12-01T08:00:00Z"),
            ],
        );
        let months = by_month(&days);
        let dates: Vec<_> = months.iter().map(|month| month.date).collect();
        assert_eq!(
            dates,
            [date(2026, 10, 1), date(2026, 11, 1), date(2026, 12, 1)]
        );
        let names: Vec<_> = months[1]
            .records
            .iter()
            .map(|at| records[*at].resource.as_str())
            .collect();
        assert_eq!(names, ["b", "a"]);
    }

    #[test]
    fn whose_a_task_is_and_when_it_is_due() {
        let item = |json: serde_json::Value| -> Item { serde_json::from_value(json).unwrap() };
        let items = [
            item(
                serde_json::json!({"id": "later", "owner": {"id": "me"}, "state": "open",
                "due": {"date": "2026-12-27"}}),
            ),
            item(
                serde_json::json!({"id": "given away", "owner": {"id": "me"}, "state": "open",
                "assignedTo": {"id": "other"}}),
            ),
            item(
                serde_json::json!({"id": "late", "owner": {"id": "other"}, "state": "open",
                "assignedTo": {"id": "me"}, "overdue": true,
                "due": {"date": "2026-12-21", "at": "2026-12-21T09:00:00Z"}}),
            ),
            item(serde_json::json!({"id": "some day", "owner": {"id": "me"}, "state": "done"})),
            item(serde_json::json!({"id": "refused", "owner": {"id": "me"}, "state": "dismissed"})),
        ];
        let range = Range::new(&clock(), Period::Week);
        let mine = my_tasks(&items, "me", &range, &clock());
        let said: Vec<_> = mine
            .iter()
            .map(|one| (items[one.item].id.as_str(), one.state, one.in_period))
            .collect();
        assert_eq!(
            said,
            [
                ("late", State::Overdue, true),
                // The week began on Sunday the 20th and ends on the 26th.
                ("later", State::Pending, false),
                ("some day", State::Done, false),
            ]
        );
        assert_eq!(
            mine[1].due,
            Some(begins(date(2026, 12, 27), &TimeZone::UTC))
        );
    }

    #[test]
    fn a_project_has_what_happened_with_its_things() {
        let mut event = record(
            Kind::Calendar,
            "scheduled",
            "calendar.event/a",
            "2026-12-24T08:00:00Z",
        );
        event.calendar = Some("calendar.calendar/shared".into());
        let records = [
            record(
                Kind::Drive,
                "edited",
                "drive.file/a",
                "2026-12-24T09:00:00Z",
            ),
            event,
        ];
        let first = ["calendar.calendar/shared".to_owned()];
        let second = ["drive.file/a".to_owned(), "drive.file/b".to_owned()];
        let linked = linked([&first[..], &second[..], &[]].into_iter(), &records);
        assert_eq!(linked, [vec![1], vec![0], vec![]]);
    }
}
