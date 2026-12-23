//! What a project is linked to: tasks, events, calendars, chats, meetings, flows and other projects. Each is read
//! through the app it belongs to, with the access of the person who reads. The page's side is `project-sources.ts`.

mod offered;

use jiff::{
    Timestamp, ToSpan,
    civil::{Date, DateTime},
    tz::TimeZone,
};
pub use offered::offered;
use ows_api::{
    Value,
    projects::project_get::{Binding, Project},
};
use ows_client::{Api, CallError, api::Answer};
use ows_ui::Route;
use serde_json::json;
use std::sync::Arc;

/// What the resource of a project is called. It is put together, for it is no text of the catalog.
pub const PROJECT: &str = concat!("projects", ".project");
pub const REQUEST: &str = "approvals.request";
pub const FILE: &str = "drive.file";
pub const GROUP: &str = "organization.group";
pub const ROOM: &str = "meet.meeting";
pub const EVENT: &str = "calendar.event";
pub const TASK: &str = "todos.item";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    Meeting,
    Conversation,
    Calendar,
    Event,
    #[default]
    Task,
    Flow,
    Dependency,
    Reference,
    /// A request for approval, which is offered here but read and shown on its own.
    Request,
}
impl Kind {
    pub const ALL: [Self; 8] = [
        Self::Meeting,
        Self::Conversation,
        Self::Calendar,
        Self::Event,
        Self::Task,
        Self::Flow,
        Self::Dependency,
        Self::Reference,
    ];
    /// The type of the resource, and the role it has in the project.
    pub fn resource(self) -> (&'static str, &'static str) {
        match self {
            Self::Meeting => (ROOM, "meeting"),
            Self::Conversation => ("chat.conversation", "chat_space"),
            Self::Calendar => ("calendar.calendar", "supporting"),
            Self::Event => (EVENT, "supporting"),
            Self::Task => (TASK, "supporting"),
            Self::Flow => ("automation.flow", "supporting"),
            Self::Dependency => (PROJECT, "supporting"),
            Self::Reference => (PROJECT, "policy"),
            Self::Request => (REQUEST, "approval"),
        }
    }
    pub fn of(binding: &Binding) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| {
            kind.resource()
                == (
                    binding.resource.r#type.as_str(),
                    binding.binding_role.as_str(),
                )
        })
    }
    /// As it ends the ids of its texts.
    pub fn id(self) -> &'static str {
        match self {
            Self::Meeting => "meeting",
            Self::Conversation => "conversation",
            Self::Calendar => "calendar",
            Self::Event => "event",
            Self::Task => "task",
            Self::Flow => "flow",
            Self::Dependency => "dependency",
            Self::Reference => "reference",
            Self::Request => "request",
        }
    }
    pub fn icon(self) -> &'static str {
        match self {
            Self::Meeting => "videocam",
            Self::Conversation => "chat_bubble",
            Self::Calendar => "calendar_month",
            Self::Event => "event",
            Self::Task => "check_circle",
            Self::Flow => "account_tree",
            Self::Dependency => "link",
            Self::Reference => "history",
            Self::Request => "approval",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Who {
    pub id: String,
    pub name: String,
    pub picture: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Run {
    pub id: String,
    pub at: i64,
    pub state: String,
}

/// One thing the project is linked to, or one occurrence of an event.
#[derive(Clone, Debug, Default)]
pub struct Item {
    pub kind: Kind,
    pub id: String,
    pub title: String,
    pub route: Option<Route>,
    pub status: String,
    pub notes: Option<String>,
    pub start: Option<i64>,
    pub end: Option<i64>,
    pub all_day: bool,
    pub zone: Option<String>,
    pub overdue: bool,
    pub due: Option<i64>,
    pub due_date: Option<String>,
    pub due_at: Option<String>,
    pub assignee: Option<Who>,
    pub creator: Option<Who>,
    pub editable: bool,
    pub version: i64,
    /// An event with a room to meet in.
    pub meets: bool,
    /// Who takes part in a chat or an event.
    pub people: Vec<Who>,
    pub may_post: bool,
    pub owner: Option<Who>,
    pub project: Option<Arc<Project>>,
    /// Whether what a flow does is its last version.
    pub current: Option<bool>,
    pub run: Option<Run>,
    pub attached: Vec<(String, String)>,
    /// Rooms and things an event has taken: their id and name.
    pub booked: Vec<(String, String)>,
}
impl Item {
    pub fn done(&self) -> bool {
        self.status == "done"
    }
    /// Tells one occurrence from another.
    pub fn key(&self) -> String {
        let at = self.start.unwrap_or_default() / 1000;
        format!("{} {} {at}", self.kind.id(), self.id)
    }
}

/// A link of the project with what it leads to, which is missing where it is gone or closed to the person.
#[derive(Clone, Debug)]
pub struct Row {
    pub kind: Kind,
    pub binding: Binding,
    pub item: Option<Item>,
    /// The occurrences in the window that was read, of a calendar or of an event that repeats.
    pub occurrences: Option<Vec<Item>>,
}

pub fn ms(text: &str) -> Option<i64> {
    text.parse::<Timestamp>().ok().map(|at| at.as_millisecond())
}
pub fn start_of(date: Date, zone: &TimeZone) -> i64 {
    date.at(0, 0, 0, 0)
        .to_zoned_datetime(zone.clone())
        .map(|at| at.timestamp().as_millisecond())
        .unwrap_or_default()
}
pub fn stamp(ms: i64) -> String {
    Timestamp::from_millisecond(ms)
        .unwrap_or_default()
        .to_string()
}
/// The four months a list of events shows at once, some weeks of them past.
pub fn window(today: Date, zone: &TimeZone, offset: i64) -> (i64, i64) {
    let first = today.saturating_add((offset * 120 - 30).days());
    let last = first.saturating_add(120.days());
    (start_of(first, zone), start_of(last, zone))
}

fn text(value: &Value, at: &str) -> String {
    value
        .pointer(at)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}
fn maybe(value: &Value, at: &str) -> Option<String> {
    Some(text(value, at)).filter(|text| !text.is_empty())
}
fn is(value: &Value, at: &str) -> bool {
    value.pointer(at).and_then(Value::as_bool).unwrap_or(false)
}
fn each<'a>(value: &'a Value, at: &str) -> impl Iterator<Item = &'a Value> + use<'a> {
    value
        .pointer(at)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
}
fn who(value: &Value, at: &str) -> Option<Who> {
    let id = maybe(value, &format!("{at}/id"));
    let name = maybe(value, &format!("{at}/name"));
    (id.is_some() || name.is_some()).then(|| Who {
        id: id.unwrap_or_default(),
        name: name.unwrap_or_default(),
        picture: maybe(value, &format!("{at}/picture")),
    })
}

/// A task, as Tasks has it or as the project carries it along.
pub fn task(id: &str, title: &str, task: &Value, zone: &TimeZone) -> Item {
    let due_date = maybe(task, "/due/date");
    let due_at = maybe(task, "/due/at");
    let day = due_date
        .as_deref()
        .and_then(|date| date.parse::<Date>().ok());
    let due = match (&due_at, day) {
        (Some(at), _) => ms(at),
        (None, Some(day)) => Some(start_of(day.saturating_add(1.day()), zone) - 1),
        _ => None,
    };
    let planned = task
        .pointer("/planned/startAt")
        .and_then(Value::as_str)
        .and_then(ms);
    let begins = match &due_at {
        Some(at) => ms(at),
        None => day.map(|day| start_of(day, zone)),
    };
    let access = text(task, "/access");
    Item {
        kind: Kind::Task,
        id: id.to_owned(),
        title: title.to_owned(),
        route: Some(Route::of(["tasks", "item", id])),
        status: text(task, "/state"),
        notes: maybe(task, "/notes"),
        start: planned.or(begins),
        end: maybe(task, "/planned/endAt").and_then(|at| ms(&at)),
        all_day: planned.is_none() && due_at.is_none(),
        zone: maybe(task, "/planned/timeZone").or(maybe(task, "/due/timeZone")),
        overdue: is(task, "/overdue"),
        due,
        due_date,
        due_at,
        assignee: who(task, "/assignee")
            .or(who(task, "/assignedTo"))
            .or(who(task, "/owner")),
        creator: who(task, "/createdBy"),
        editable: is(task, "/editable") || access == "manage" || access == "edit",
        version: task
            .get("version")
            .and_then(Value::as_i64)
            .unwrap_or_default(),
        ..Item::default()
    }
}
fn meeting(meeting: &Value) -> Item {
    let code = text(meeting, "/code");
    Item {
        kind: Kind::Meeting,
        id: text(meeting, "/id"),
        title: maybe(meeting, "/title").unwrap_or_else(|| code.clone()),
        route: Some(Route::of(["meet", &code])),
        start: meeting.get("start").and_then(Value::as_i64),
        end: meeting.get("end").and_then(Value::as_i64),
        ..Item::default()
    }
}
fn conversation(chat: &Value) -> Item {
    let id = text(chat, "/id");
    let there =
        |person: &&Value| text(person, "/state") != "erased" && !text(person, "/name").is_empty();
    let people = each(chat, "/people")
        .filter(there)
        .filter_map(|person| who(person, ""))
        .collect::<Vec<_>>();
    let names = people
        .iter()
        .map(|person| person.name.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    let shared = matches!(text(chat, "/kind").as_str(), "space" | "group");
    Item {
        kind: Kind::Conversation,
        title: maybe(chat, "/name").unwrap_or(names),
        route: Some(Route::of(["chat", "c", &id])),
        id,
        people: if shared { people } else { vec![] },
        may_post: shared && is(chat, "/may/post/allowed"),
        ..Item::default()
    }
}
fn flow(flow: &Value) -> Item {
    let id = text(flow, "/id");
    let revision = |at: &str| flow.get(at).and_then(Value::as_i64);
    Item {
        kind: Kind::Flow,
        title: text(flow, "/name"),
        route: Some(Route::of(["flows", "f", &id])),
        id,
        status: if is(flow, "/enabled") {
            "enabled"
        } else {
            "disabled"
        }
        .into(),
        owner: who(flow, "/owner"),
        current: revision("draftRevision")
            .zip(revision("activeRevision"))
            .map(|(draft, active)| draft == active),
        run: flow.get("lastRun").and_then(|run| {
            Some(Run {
                id: text(run, "/id"),
                at: run.get("at")?.as_i64()?,
                state: text(run, "/state"),
            })
        }),
        ..Item::default()
    }
}
pub fn project(kind: Kind, project: Project) -> Item {
    let owner = project
        .participants
        .iter()
        .find(|person| person.user_id == project.owner_id);
    let name = owner.and_then(|owner| owner.name.clone().or(owner.email.clone()));
    Item {
        kind,
        id: project.id.clone(),
        title: project.title.clone(),
        route: Some(Route::of(["projects", "p", &project.id])),
        status: project.state.clone(),
        owner: Some(Who {
            id: project.owner_id.clone(),
            name: name.unwrap_or_default(),
            picture: None,
        }),
        project: Some(Arc::new(project)),
        ..Item::default()
    }
}
fn event_route(calendar: &str, event: &str, occurrence: Option<&str>) -> Route {
    let route = Route::of(["calendar"])
        .with("calendar", calendar)
        .with("event", event)
        .with("anchor", "1");
    match occurrence {
        Some(occurrence) => route.with("occurrence", occurrence),
        None => route,
    }
}
/// The parts of an event that are the same for one that repeats, one that does not, and one occurrence.
fn event(id: &str, event: &Value, occurrence: Option<&str>) -> Item {
    Item {
        kind: Kind::Event,
        id: id.to_owned(),
        title: text(event, "/title"),
        route: Some(event_route(&text(event, "/calendar"), id, occurrence)),
        meets: is(event, "/meeting")
            || each(event, "/attachments").any(|one| text(one, "/type") == ROOM),
        people: each(event, "/attendees")
            .filter_map(|person| who(person, ""))
            .collect(),
        attached: each(event, "/attachments")
            .map(|one| (text(one, "/type"), text(one, "/id")))
            .collect(),
        booked: each(event, "/resources")
            .filter(|one| text(one, "/status") == "accepted" && !text(one, "/id").is_empty())
            .map(|one| (text(one, "/id"), text(one, "/name")))
            .collect(),
        ..Item::default()
    }
}
/// When a time of the calendar is: a moment, a day, or the clock of a place.
fn moment(time: &Value, edge: &str, zone: &TimeZone) -> Option<i64> {
    let at = text(time, edge);
    match text(time, "/kind").as_str() {
        "instant" => ms(&at),
        "allDay" => at.parse::<Date>().ok().map(|day| start_of(day, zone)),
        kind => {
            let named = maybe(time, "/timeZone").filter(|_| kind == "zoned");
            let there = named
                .and_then(|name| TimeZone::get(&name).ok())
                .unwrap_or_else(|| zone.clone());
            let clock = at.parse::<DateTime>().ok()?;
            Some(
                clock
                    .to_zoned_datetime(there)
                    .ok()?
                    .timestamp()
                    .as_millisecond(),
            )
        }
    }
}

/// The occurrences of the person's events in a window, or of one calendar.
pub fn events(
    api: &Api,
    (from, to): (i64, i64),
    zone: &TimeZone,
    calendar: Option<&str>,
) -> Answer<Vec<Item>> {
    let mut input = json!({ "from": stamp(from), "to": stamp(to), "timeZone": zone.iana_name() });
    if let Some(calendar) = calendar {
        input["calendars"] = json!([calendar]);
    }
    let answer = api.call_value("calendar.event.list", &input)?;
    let shown = each(&answer, "/occurrences").filter(|one| !is(one, "/hidden"));
    Ok(shown
        .filter_map(|one| {
            let id = maybe(one, "/event")?;
            let occurrence = maybe(one, "/recurrenceId");
            Some(Item {
                start: ms(&text(one, "/start")),
                end: ms(&text(one, "/end")),
                all_day: text(one, "/time/kind") == "allDay",
                ..event(&id, one, occurrence.as_deref())
            })
        })
        .collect())
}

fn calendars(api: &Api) -> Answer<Vec<Item>> {
    let answer = api.call_value("calendar.calendar.list", &json!({}))?;
    Ok(each(&answer, "")
        .filter(|one| text(one, "/access") != "freeBusy")
        .map(|one| Item {
            kind: Kind::Calendar,
            id: text(one, "/id"),
            title: text(one, "/name"),
            route: Some(Route::of(["calendar"])),
            ..Item::default()
        })
        .collect())
}

pub fn record(api: &Api, id: &str) -> Answer<Project> {
    let answer = api.call_value(&format!("{PROJECT}.get"), &json!({ "projectId": id }))?;
    serde_json::from_value(answer).map_err(|error| CallError::Unreadable(error.to_string()))
}

/// One linked thing, as its app shows it to the person.
pub fn read(api: &Api, kind: Kind, id: &str, zone: &TimeZone) -> Answer<Option<Item>> {
    Ok(Some(match kind {
        Kind::Meeting => {
            let answer = api.call_value("meet.meeting.get", &json!({ "meeting": id }))?;
            meeting(&answer["meeting"])
        }
        Kind::Conversation => {
            conversation(&api.call_value("chat.conversation.get", &json!({ "conversation": id }))?)
        }
        Kind::Task => {
            let input = json!({ "item": id, "timeZone": zone.iana_name() });
            let answer = api.call_value("todos.item.get", &input)?;
            task(id, &text(&answer, "/title"), &answer, zone)
        }
        Kind::Flow => flow(&api.call_value("automation.flow.get", &json!({ "id": id }))?),
        Kind::Calendar => return Ok(calendars(api)?.into_iter().find(|one| one.id == id)),
        Kind::Event => {
            let answer = api.call_value("calendar.event.get", &json!({ "event": id }))?;
            if is(&answer, "/hidden") {
                return Ok(None);
            }
            let repeats = answer.get("recurrence").is_some_and(|rule| !rule.is_null())
                || each(&answer, "/rdates").next().is_some();
            Item {
                status: if repeats { "series" } else { "" }.into(),
                all_day: text(&answer, "/time/kind") == "allDay",
                start: moment(&answer["time"], "/start", zone),
                end: moment(&answer["time"], "/end", zone),
                ..event(id, &answer, None)
            }
        }
        Kind::Dependency | Kind::Reference => project(kind, record(api, id)?),
        Kind::Request => return Ok(None),
    }))
}

/// What the project carries along itself: tasks, single events and chats need no question to their apps.
pub fn carried(goal: &Project, kinds: &[Kind], zone: &TimeZone) -> Vec<Row> {
    let kinds = |binding: &Binding| Kind::of(binding).filter(|kind| kinds.contains(kind));
    goal.bindings
        .iter()
        .filter_map(|binding| {
            let kind = kinds(binding)?;
            let id = binding.resource.id.as_str();
            let item = match kind {
                Kind::Task => binding
                    .title
                    .as_deref()
                    .zip(binding.task_schedule.as_ref())
                    .map(|(title, schedule)| {
                        let schedule = serde_json::to_value(schedule).unwrap_or_default();
                        task(id, title, &schedule, zone)
                    }),
                Kind::Conversation => binding.space.as_ref().map(|space| Item {
                    kind,
                    id: id.to_owned(),
                    title: space.name.clone(),
                    route: Some(Route::of(["chat", "c", id])),
                    may_post: space.may_post,
                    people: space
                        .people
                        .iter()
                        .map(|person| Who {
                            id: person.id.clone(),
                            name: person.name.clone(),
                            picture: person.picture.clone(),
                        })
                        .collect(),
                    ..Item::default()
                }),
                Kind::Event => binding.event_schedule.as_ref().map(|schedule| {
                    let value = serde_json::to_value(schedule).unwrap_or_default();
                    Item {
                        start: ms(&schedule.start_at),
                        end: ms(&schedule.end_at),
                        all_day: schedule.all_day,
                        ..event(id, &value, None)
                    }
                }),
                _ => None,
            };
            Some(Row {
                kind,
                binding: binding.clone(),
                item,
                occurrences: None,
            })
        })
        .collect()
}

/// Everything the project is linked to, with what repeats in a window. At most four questions go out at once.
pub fn rows(
    api: &Api,
    goal: &Project,
    kinds: &[Kind],
    zone: &TimeZone,
    during: (i64, i64),
) -> Vec<Row> {
    let mut rows = carried(goal, kinds, zone);
    let mut open = rows
        .iter_mut()
        .filter(|row| row.item.is_none())
        .collect::<Vec<_>>();
    for some in open.chunks_mut(4) {
        std::thread::scope(|scope| {
            for row in some {
                scope.spawn(move || {
                    let id = row.binding.resource.id.clone();
                    // What is gone or closed to the person can still be unlinked, without a word of what it was.
                    row.item = read(api, row.kind, &id, zone).ok().flatten();
                    if row.kind == Kind::Calendar && row.item.is_some() {
                        row.occurrences = events(api, during, zone, Some(&id)).ok();
                    }
                });
            }
        });
    }
    let repeats = |row: &Row| {
        row.item
            .as_ref()
            .is_some_and(|item| item.status == "series")
    };
    if rows.iter().any(repeats) {
        let all = events(api, during, zone, None).unwrap_or_default();
        for row in rows.iter_mut().filter(|row| repeats(row)) {
            let id = &row.binding.resource.id;
            row.occurrences = Some(all.iter().filter(|one| one.id == *id).cloned().collect());
        }
    }
    rows
}

/// Everything with a time, the earliest first. An occurrence that is linked itself and through its calendar is there
/// once.
pub fn dated(rows: &[Row]) -> Vec<Item> {
    let mut all: Vec<Item> = vec![];
    for row in rows {
        let items = match &row.occurrences {
            Some(occurrences) => occurrences.as_slice(),
            None => row.item.as_slice(),
        };
        for item in items.iter().filter(|item| item.start.is_some()) {
            let known = all.iter().position(|one| one.key() == item.key());
            match known {
                Some(at) if row.occurrences.is_some() => all[at] = item.clone(),
                Some(_) => {}
                None => all.push(item.clone()),
            }
        }
    }
    all.sort_by_key(|item| item.start);
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    fn utc() -> TimeZone {
        TimeZone::UTC
    }

    #[test]
    fn a_task_lasts_until_the_end_of_its_day() {
        let read = task(
            "a",
            "Call",
            &json!({ "state": "open", "overdue": false, "due": { "date": "2026-03-02" }, "version": 3 }),
            &utc(),
        );
        assert_eq!(read.start, ms("2026-03-02T00:00:00Z"));
        assert_eq!(read.due, ms("2026-03-02T23:59:59.999Z"));
        assert!(read.all_day && read.end.is_none() && read.version == 3);
        let planned = json!({ "state": "open", "planned": { "startAt": "2026-03-01T09:00:00Z", "endAt": "2026-03-01T10:00:00Z" }, "due": { "date": "2026-03-02" } });
        let read = task("a", "Call", &planned, &utc());
        assert_eq!(read.start, ms("2026-03-01T09:00:00Z"));
        assert!(!read.all_day);
    }

    #[test]
    fn an_occurrence_is_there_once() {
        let binding = |kind: Kind| Binding {
            binding_role: kind.resource().1.into(),
            ..Binding::default()
        };
        let item = |title: &str| Item {
            kind: Kind::Event,
            id: "e".into(),
            title: title.into(),
            start: Some(5_000),
            ..Item::default()
        };
        let rows = [
            Row {
                kind: Kind::Event,
                binding: binding(Kind::Event),
                item: Some(item("Linked")),
                occurrences: None,
            },
            Row {
                kind: Kind::Calendar,
                binding: binding(Kind::Calendar),
                item: Some(Item::default()),
                occurrences: Some(vec![item("Of the calendar")]),
            },
        ];
        let all = dated(&rows);
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].title, "Of the calendar");
    }

    #[test]
    fn a_calendars_time_is_a_moment_a_day_or_the_clock_of_a_place() {
        let at = |time: Value| moment(&time, "/start", &utc());
        assert_eq!(
            at(json!({ "kind": "allDay", "start": "2026-03-02" })),
            ms("2026-03-02T00:00:00Z")
        );
        assert_eq!(
            at(
                json!({ "kind": "zoned", "start": "2026-03-02T09:00:00", "timeZone": "Asia/Shanghai" })
            ),
            ms("2026-03-02T01:00:00Z")
        );
        assert_eq!(
            at(json!({ "kind": "floating", "start": "2026-03-02T09:00:00" })),
            ms("2026-03-02T09:00:00Z")
        );
    }
}
