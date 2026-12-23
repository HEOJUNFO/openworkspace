//! What the parts of a project have to do with each other. Every connection comes out of a record the person can read
//! and names where it is written; nothing is concluded from two names that look alike but the one kind that says so.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use ows_api::projects::project_get::{Binding, Project};
use ows_ui::Route;
use serde_json::json;

use crate::{
    bits::place,
    communication::origin,
    files::pin,
    goal::{Asked, Record, name_of},
    sources::{FILE, Item, Kind, REQUEST, Row, TASK, ms},
};

/// The kinds of things in the order they are shown, with their icons and the hue each has on the map.
pub const CATEGORIES: [(&str, &str, f32); 11] = [
    ("target", "flag", 0.59),
    ("milestone", "flag", 0.10),
    ("person", "group", 0.49),
    ("task", "checklist", 0.70),
    ("file", "description", 0.61),
    ("approval", "approval", 0.08),
    ("event", "calendar_month", 0.55),
    ("chat", "chat_bubble", 0.95),
    ("link", "folder_open", 0.62),
    ("flow", "account_tree", 0.23),
    ("booking", "event_available", 0.87),
];

/// One thing of one project, and what is known of it there.
#[derive(Clone, Debug)]
pub struct Path {
    pub key: String,
    pub category: &'static str,
    /// The account, of a person.
    pub person: Option<String>,
    pub project: Arc<Project>,
    pub title: String,
    pub added: i64,
    pub to: Option<Route>,
    pub version: Option<String>,
    pub note: Option<String>,
    pub start: Option<i64>,
    pub end: Option<i64>,
    /// Which occurrence of what a booking is for.
    pub occurrence: Option<String>,
    pub role: Option<String>,
    pub status: Option<String>,
}
/// How one thing has to do with another, and where that is written.
#[derive(Clone, Debug)]
pub struct Tie {
    pub from: String,
    pub to: String,
    pub kind: &'static str,
    pub evidence: Option<Route>,
    pub quote: Option<String>,
}
#[derive(Clone, Debug, Default)]
pub struct Found {
    pub paths: Vec<Path>,
    pub ties: Vec<Tie>,
    /// Something could not be read, so that ties may be missing.
    pub incomplete: bool,
}

/// Names a thing across projects. A route to the map carries it.
pub fn key(kind: &str, id: &str) -> String {
    json!([kind, id]).to_string()
}

struct Collect {
    project: Arc<Project>,
    found: Found,
}
impl Collect {
    fn path(&self, key: String, category: &'static str, title: &str, added: &str) -> Path {
        Path {
            key,
            category,
            person: None,
            project: self.project.clone(),
            title: title.to_owned(),
            added: ms(added).unwrap_or_default(),
            to: None,
            version: None,
            note: None,
            start: None,
            end: None,
            occurrence: None,
            role: None,
            status: None,
        }
    }
    fn tie(&mut self, from: &str, to: &str, kind: &'static str, evidence: Option<Route>) {
        if from != to {
            self.found.ties.push(Tie {
                from: from.to_owned(),
                to: to.to_owned(),
                kind,
                evidence,
                quote: None,
            });
        }
    }
    fn plan(&mut self) {
        let project = self.project.clone();
        let (plan, at) = (project.plan(), project.updated_at.as_str());
        let progress = place(&project.id, "progress");
        let target = key("target", &project.id);
        let objective = plan.objective.clone().filter(|words| !words.is_empty());
        if let Some(objective) = &objective {
            let mut path = self.path(target.clone(), "target", objective, at);
            path.to = Some(progress.clone());
            path.note = plan.criteria.clone();
            self.found.paths.push(path);
        }
        for mark in &plan.milestones {
            let id = json!(["milestone", project.id, mark.id]).to_string();
            let mut path = self.path(id.clone(), "milestone", &mark.title, at);
            path.to = Some(progress.clone());
            path.note = Some(mark.date.clone());
            self.found.paths.push(path);
            if objective.is_some() {
                self.tie(&target, &id, "includes", Some(progress.clone()));
            }
            for task in &mark.task_ids {
                self.tie(&id, &key(TASK, task), "includes", Some(progress.clone()));
            }
        }
        for link in plan.discussions.iter().flatten() {
            let (task, about) = (key(TASK, &link.task_id), key(&link.r#type, &link.id));
            self.tie(&task, &about, "discussed", Some(progress.clone()));
        }
        for link in &plan.dependencies {
            let (before, after) = (key(TASK, &link.before), key(TASK, &link.after));
            self.tie(&before, &after, "precedes", Some(progress.clone()));
        }
    }
    fn row(&mut self, row: &Row) {
        let category = match row.kind {
            Kind::Meeting | Kind::Conversation => "chat",
            Kind::Event | Kind::Calendar => "event",
            Kind::Dependency | Kind::Reference => "link",
            Kind::Flow => "flow",
            Kind::Task | Kind::Request => return,
        };
        let Some(item) = &row.item else {
            self.found.incomplete = true;
            return;
        };
        let kind = row.binding.resource.r#type.as_str();
        let id = key(kind, &item.id);
        for one in &item.people {
            self.tie(
                &key("person", &one.id),
                &id,
                "participates",
                item.route.clone(),
            );
        }
        for (kind, file) in &item.attached {
            self.tie(&id, &key(kind, file), "attached", item.route.clone());
        }
        let mut path = self.path(id, category, &item.title, &row.binding.added_at);
        path.to = item.route.clone();
        path.note = item.notes.clone();
        (path.start, path.end) = (item.start, item.end);
        self.found.paths.push(path);
    }
    fn bookings(&mut self, rows: &[Row]) {
        // An event that is linked itself and through its calendar takes its room once.
        let mut seen = HashSet::new();
        for row in rows
            .iter()
            .filter(|row| matches!(row.kind, Kind::Calendar | Kind::Event))
        {
            let events: &[Item] = match &row.occurrences {
                Some(occurrences) => occurrences,
                None => row.item.as_slice(),
            };
            for event in events {
                let (Some(start), Some(end)) = (event.start, event.end) else {
                    continue;
                };
                for (id, name) in event.booked.iter().filter(|_| end > start) {
                    let booking = key("booking", id);
                    let from = &row.binding.resource;
                    self.tie(
                        &key(&from.r#type, &from.id),
                        &booking,
                        "books",
                        event.route.clone(),
                    );
                    let occurrence = json!([id, event.id, start / 1000]).to_string();
                    if !seen.insert(occurrence.clone()) {
                        continue;
                    }
                    let mut path = self.path(booking, "booking", name, &row.binding.added_at);
                    path.note = Some(event.title.clone());
                    path.to = event.route.clone();
                    (path.start, path.end) = (Some(start), Some(end));
                    path.occurrence = Some(occurrence);
                    self.found.paths.push(path);
                }
            }
        }
    }
    fn passage(&mut self, binding: &Binding) {
        let Some(source) = &binding.communication else {
            return;
        };
        let Some(to) = origin(source) else { return };
        let id = json!(source).to_string();
        if let Some(room) = &source.anchor.conversation {
            self.tie(
                &key("chat.conversation", room),
                &id,
                "includes",
                Some(to.clone()),
            );
        }
        if source.resource.r#type == FILE {
            self.tie(
                &key(FILE, &source.resource.id),
                &id,
                "includes",
                Some(to.clone()),
            );
        }
        let quote = source
            .anchor
            .quote
            .as_ref()
            .map(|quote| quote.exact.clone());
        let title = binding
            .title
            .clone()
            .filter(|title| !title.is_empty())
            .or(quote.clone());
        if let Some(title) = title {
            let mut path = self.path(id, "chat", &title, &binding.added_at);
            (path.note, path.to) = (quote, Some(to));
            self.found.paths.push(path);
        }
    }
    fn binding(&mut self, binding: &Binding, asked: &[Asked]) {
        if binding.communication.is_some() {
            return self.passage(binding);
        }
        let (kind, id) = (
            binding.resource.r#type.as_str(),
            binding.resource.id.as_str(),
        );
        let own = key(kind, id);
        let title = binding.title.clone().filter(|title| !title.is_empty());
        match kind {
            TASK => {
                let Some(title) = title else {
                    self.found.incomplete = true;
                    return;
                };
                let to = Route::of(["tasks", "item", id]);
                if let Some(schedule) = &binding.task_schedule {
                    if let Some(who) = &schedule.assignee {
                        self.tie(&key("person", &who.id), &own, "assigned", Some(to.clone()));
                    }
                    if let Some(source) = &schedule.source {
                        let source = key(&source.r#type, &source.id);
                        self.tie(&source, &own, "derived", Some(to.clone()));
                    }
                }
                let mut path = self.path(own, "task", &title, &binding.added_at);
                path.to = Some(to);
                self.found.paths.push(path);
            }
            REQUEST => {
                let request = asked.iter().find(|one| one.binding.id == binding.id);
                let Some(request) = request.and_then(|one| one.request.as_ref()) else {
                    self.found.incomplete = true;
                    return;
                };
                let to = Route::of(["approvals", id]);
                let who = key("person", &request.requester_id);
                self.tie(&who, &own, "requested", Some(to.clone()));
                for file in &request.attachments {
                    self.tie(
                        &own,
                        &key(FILE, &file.file_id),
                        "attached",
                        Some(to.clone()),
                    );
                }
                let mut path = self.path(own, "approval", &request.title, &binding.added_at);
                (path.status, path.to) = (Some(request.status.clone()), Some(to));
                self.found.paths.push(path);
            }
            FILE | "file" => {
                let Some(title) = title else {
                    self.found.incomplete = true;
                    return;
                };
                let now = Route::of(["file", id]);
                let native = pin(binding);
                let version = native
                    .map(|number| number.to_string())
                    .or(binding.pinned_revision.clone());
                let to = match (&native, &version) {
                    (Some(number), _) => now
                        .with("viewSnapshot", "1")
                        .with("nativeRevision", number.to_string()),
                    (None, Some(_)) => {
                        place(&binding.project_id, "overview").with("material", &binding.id)
                    }
                    _ => now,
                };
                let mut path = self.path(key(FILE, id), "file", &title, &binding.added_at);
                (path.version, path.to) = (version, Some(to));
                self.found.paths.push(path);
            }
            _ => {}
        }
    }
    fn people(&mut self) {
        let project = self.project.clone();
        for person in &project.participants {
            let name = name_of(person);
            if name.is_empty() {
                continue;
            }
            let mut path = self.path(
                key("person", &person.user_id),
                "person",
                &name,
                &person.added_at,
            );
            path.person = Some(person.user_id.clone());
            path.to = Some(place(&project.id, "people"));
            path.role = Some(person.role.clone());
            path.note = person.responsibility.clone();
            self.found.paths.push(path);
        }
    }
    /// Whole titles of files and tasks that stand in a quote, where only one thing has the title.
    fn mentions(&mut self) {
        let mut titles: HashMap<&str, Option<&str>> = HashMap::new();
        for path in &self.found.paths {
            if matches!(path.category, "file" | "task") && path.title.chars().count() >= 4 {
                titles
                    .entry(&path.title)
                    .and_modify(|known| {
                        if *known != Some(path.key.as_str()) {
                            *known = None;
                        }
                    })
                    .or_insert(Some(&path.key));
            }
        }
        let quoted = self
            .found
            .paths
            .iter()
            .filter(|path| path.category == "chat");
        let ties = quoted
            .filter_map(|path| Some((path, path.note.as_ref()?)))
            .flat_map(|(path, note)| {
                let named = titles.iter().filter(|(title, _)| note.contains(**title));
                let ids = named.filter_map(|(_, id)| *id);
                ids.map(|id| Tie {
                    from: path.key.clone(),
                    to: id.to_owned(),
                    kind: "mentions",
                    evidence: path.to.clone(),
                    quote: Some(note.clone()),
                })
                .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        self.found.ties.extend(ties);
    }
}

pub fn found(project: &Arc<Project>, rows: &[Row], asked: &[Asked]) -> Found {
    let mut all = Collect {
        project: project.clone(),
        found: Found::default(),
    };
    all.plan();
    for row in rows {
        all.row(row);
    }
    all.bookings(rows);
    for binding in &project.bindings {
        all.binding(binding, asked);
    }
    all.people();
    all.mentions();
    let mut found = all.found;
    // Nothing leads to what the person cannot see.
    let keys = found
        .paths
        .iter()
        .map(|path| path.key.clone())
        .collect::<HashSet<_>>();
    let mut seen = HashSet::new();
    found.ties.retain(|tie| {
        keys.contains(&tie.from)
            && keys.contains(&tie.to)
            && seen.insert((tie.from.clone(), tie.to.clone(), tie.kind))
    });
    found
}

/// One thing with everything that is known of it in the projects that are compared.
#[derive(Clone, Debug)]
pub struct Group {
    pub rows: Vec<Path>,
    pub shared: bool,
    /// The projects hold different versions of the same file.
    pub different: bool,
}
impl Group {
    pub fn item(&self) -> &Path {
        &self.rows[0]
    }
    pub fn of(&self, project: &str) -> bool {
        self.rows.iter().any(|row| row.project.id == project)
    }
}
pub fn groups<'a>(paths: impl Iterator<Item = &'a Path>, since: i64) -> Vec<Group> {
    let mut places: HashMap<&str, usize> = HashMap::new();
    let mut groups: Vec<Group> = vec![];
    for path in paths.filter(|path| path.added >= since) {
        let at = *places.entry(&path.key).or_insert_with(|| {
            groups.push(Group {
                rows: vec![],
                shared: false,
                different: false,
            });
            groups.len() - 1
        });
        groups[at].rows.push(path.clone());
    }
    for group in &mut groups {
        let first = &group.rows[0];
        group.shared = group
            .rows
            .iter()
            .any(|row| row.project.id != first.project.id);
        group.different = group.rows.iter().any(|row| row.version != first.version);
    }
    groups.sort_by_key(|group| !group.shared);
    groups
}

/// When what two projects have booked overlaps, with the first project's moved by some minutes.
pub fn overlap(rows: &[Path], minutes: i64) -> Option<(i64, i64)> {
    let first = &rows.first()?.project.id;
    let of = |own: bool| {
        rows.iter()
            .filter(move |row| (row.project.id == *first) == own)
            .filter_map(|row| Some((row.occurrence.as_ref()?, row.start?, row.end?)))
    };
    for (one, start, end) in of(true) {
        let (start, end) = (start + minutes * 60_000, end + minutes * 60_000);
        for (other, begins, ends) in of(false).filter(|(other, _, _)| *other != one) {
            let _ = other;
            let (from, to) = (start.max(begins), end.min(ends));
            if from < to {
                return Some((from, to));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project(id: &str) -> Arc<Project> {
        Arc::new(Project {
            id: id.into(),
            ..Project::default()
        })
    }
    fn path(project: &Arc<Project>, id: &str, category: &'static str, title: &str) -> Path {
        let all = Collect {
            project: project.clone(),
            found: Found::default(),
        };
        all.path(key(category, id), category, title, "2026-03-01T09:00:00Z")
    }

    #[test]
    fn two_projects_share_what_has_one_key() {
        let (one, two) = (project("one"), project("two"));
        let mut again = path(&two, "a", "file", "Plan");
        again.version = Some("4".into());
        let all = [
            path(&one, "b", "task", "Own"),
            path(&one, "a", "file", "Plan"),
            again,
        ];
        let groups = groups(all.iter(), 0);
        assert_eq!(groups.len(), 2);
        assert!(groups[0].shared && groups[0].different && groups[0].of("two"));
        assert!(!groups[1].shared);
    }

    #[test]
    fn a_quote_names_only_what_is_there_once() {
        let one = project("one");
        let mut quote = path(&one, "q", "chat", "Note");
        quote.note = Some("Read the Launch plan before the Weekly review".into());
        let mut all = Collect {
            project: one.clone(),
            found: Found {
                paths: vec![
                    quote,
                    path(&one, "a", "file", "Launch plan"),
                    path(&one, "b", "task", "Weekly review"),
                    path(&one, "c", "task", "Weekly review"),
                ],
                ..Found::default()
            },
        };
        all.mentions();
        assert_eq!(all.found.ties.len(), 1);
        assert_eq!(all.found.ties[0].to, key("file", "a"));
    }

    #[test]
    fn bookings_that_only_touch_do_not_overlap() {
        let booked = |of: &str, start: i64, end: i64| {
            let mut path = path(&project(of), "room", "booking", "Room");
            path.occurrence = Some(format!("{of} {start}"));
            (path.start, path.end) = (Some(start * 60_000), Some(end * 60_000));
            path
        };
        let rows = [booked("one", 0, 60), booked("two", 60, 120)];
        assert_eq!(overlap(&rows, 0), None);
        assert_eq!(overlap(&rows, 30), Some((60 * 60_000, 90 * 60_000)));
    }
}
