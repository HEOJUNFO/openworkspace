//! What stands out in a project, out of what is linked to it: what moved lately, and what is late or in the way. The
//! page's side is in `ProjectOverview.tsx`.

use jiff::{civil::Date, tz::TimeZone};
use ows_api::projects::{project_digest::Signal, project_get::Project};
use ows_ui::Route;

use crate::{
    bits::place,
    goal::{Asked, Record, Request},
    sources::{Item, Kind, ms, start_of},
};

/// One fact, by the id of the text that says it and what it is about.
#[derive(Clone, Debug, PartialEq)]
pub struct Fact {
    /// `progress` or `risk`.
    pub kind: &'static str,
    pub text: &'static str,
    pub title: String,
    /// The second name in the text, where it has two.
    pub after: String,
    pub to: Route,
    pub at: i64,
    /// Whether it is newer than the person's last look at the project.
    pub since: bool,
}
impl Fact {
    fn risk(text: &'static str, title: &str, to: Route, at: i64) -> Self {
        Self {
            kind: "risk",
            text,
            title: title.to_owned(),
            after: String::new(),
            to,
            at,
            since: false,
        }
    }
}

/// What the facts are made of.
pub struct Seen<'a> {
    pub goal: &'a Project,
    pub tasks: &'a [Item],
    pub asked: &'a [Asked],
    /// The files with their names and when they were saved last, by id.
    pub files: &'a [(String, String, i64)],
    pub now: i64,
    pub today: Date,
    pub zone: &'a TimeZone,
    /// When the person looked last.
    pub looked: i64,
}

pub fn requests(asked: &[Asked]) -> Vec<&Request> {
    let mut all: Vec<&Request> = vec![];
    for request in asked.iter().filter_map(|one| one.request.as_ref()) {
        if !all.iter().any(|known| known.id == request.id) {
            all.push(request);
        }
    }
    all
}
/// The tasks that are left, what is due first at the top.
pub fn open_tasks(tasks: &[Item]) -> Vec<&Item> {
    let mut open = tasks.iter().filter(|task| !task.done()).collect::<Vec<_>>();
    open.sort_by_key(|task| task.due.or(task.start).unwrap_or(i64::MAX));
    open
}

pub fn facts(seen: &Seen) -> Vec<Fact> {
    let mut all = progress(seen);
    let late = open_tasks(seen.tasks).into_iter().filter_map(|task| {
        let due = task.due?;
        let past = due < seen.now;
        if !past && task.end.unwrap_or(0) <= due + 1 {
            return None;
        }
        let text = if past {
            "projects.brief.late"
        } else {
            "projects.brief.delayed"
        };
        Some(Fact::risk(text, &task.title, task.route.clone()?, due))
    });
    all.extend(late.take(6 - all.len()));
    let mut first = vec![];
    let progress = place(&seen.goal.id, "progress");
    if seen.goal.active() {
        if let Some(due) = seen.goal.deadline().filter(|due| *due < seen.now) {
            let words = "projects.brief.deadline";
            first.push(Fact::risk(words, "", progress.clone(), due));
        }
    }
    if let Some(back) = requests(seen.asked)
        .into_iter()
        .find(|one| one.status == "returned")
    {
        let to = Route::of(["approvals", back.id.as_str()]);
        let words = "projects.brief.returned";
        first.push(Fact::risk(words, &back.title, to, back.updated_at));
    }
    if seen.goal.active() {
        first.extend(conflict(seen, &progress));
        let plan = seen.goal.plan();
        let missed = plan.milestones.iter().find_map(|mark| {
            let date = mark.date.parse::<Date>().ok()?;
            (!mark.done && date < seen.today).then_some((mark, date))
        });
        if let Some((mark, date)) = missed {
            let words = "projects.plan.missed";
            let at = start_of(date, seen.zone);
            first.push(Fact::risk(words, &mark.title, progress, at));
        }
    }
    first.extend(all);
    first
}
/// The first task that begins before the one it waits for ends.
fn conflict(seen: &Seen, to: &Route) -> Option<Fact> {
    let task = |id: &str| seen.tasks.iter().find(|task| task.id == id && !task.done());
    seen.goal.plan().dependencies.iter().find_map(|edge| {
        let (before, after) = (task(&edge.before)?, task(&edge.after)?);
        let begins = after.start?;
        if before.end.or(before.start).unwrap_or(0) <= begins {
            return None;
        }
        let mut fact = Fact::risk("projects.plan.violation", &before.title, to.clone(), begins);
        fact.after = after.title.clone();
        Some(fact)
    })
}
/// The three things that moved last.
fn progress(seen: &Seen) -> Vec<Fact> {
    let mut all: Vec<Fact> = vec![];
    for binding in &seen.goal.bindings {
        let (kind, id) = (Kind::of(binding), binding.resource.id.as_str());
        let task = seen.tasks.iter().find(|task| task.id == id);
        let request = requests(seen.asked).into_iter().find(|one| one.id == id);
        let file = seen.files.iter().find(|file| file.0 == id);
        let done = task.is_some_and(Item::done);
        let (title, changed, to) = if let (Some(Kind::Task), Some(task)) = (kind, task) {
            // An open task is no news before it is done.
            if !done {
                continue;
            }
            let Some(to) = task.route.clone() else {
                continue;
            };
            (task.title.clone(), 0, to)
        } else if let Some(request) = request {
            let to = Route::of(["approvals", request.id.as_str()]);
            (request.title.clone(), request.updated_at, to)
        } else if let Some((_, name, saved)) = file {
            (name.clone(), *saved, Route::of(["file", id]))
        } else {
            continue;
        };
        let linked = ms(&binding.added_at).unwrap_or(0);
        let at = linked.max(changed);
        let text = if done {
            "projects.brief.done"
        } else if changed <= linked {
            "projects.brief.linked"
        } else {
            "projects.context.updated"
        };
        let fact = Fact {
            kind: "progress",
            text,
            title,
            after: String::new(),
            to,
            at,
            since: seen.looked > 0 && at > seen.looked,
        };
        match all.iter_mut().find(|known| known.to == fact.to) {
            Some(known) if known.at < at => *known = fact,
            Some(_) => {}
            None => all.push(fact),
        }
    }
    all.sort_by_key(|fact| std::cmp::Reverse(fact.at));
    all.truncate(3);
    all
}

/// What a signal of the server says: its short form where a model wrote one.
pub fn words_of(signal: &Signal) -> &str {
    signal.summary.as_deref().unwrap_or(&signal.text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ows_api::projects::project_get::{Binding, Dependency, Milestone, Plan, Resource};

    fn task(id: &str, start: i64, end: i64, due: Option<i64>, status: &str) -> Item {
        Item {
            id: id.into(),
            title: id.to_uppercase(),
            route: Some(Route::of(["tasks", "item", id])),
            start: Some(start),
            end: Some(end),
            due,
            status: status.into(),
            ..Item::default()
        }
    }

    #[test]
    fn what_is_late_or_in_the_way_stands_out() {
        let goal = Project {
            id: "goal".into(),
            state: "active".into(),
            plan: Some(Plan {
                milestones: vec![Milestone {
                    title: "Draft".into(),
                    date: "2026-12-01".into(),
                    ..Milestone::default()
                }],
                dependencies: vec![Dependency {
                    before: "a".into(),
                    after: "b".into(),
                }],
                ..Plan::default()
            }),
            ..Project::default()
        };
        let tasks = [
            task("a", 10, 40, Some(50), "open"),
            task("b", 30, 80, Some(200), "open"),
        ];
        let seen = Seen {
            goal: &goal,
            tasks: &tasks,
            asked: &[],
            files: &[],
            now: 100,
            today: "2026-12-24".parse().unwrap(),
            zone: &TimeZone::UTC,
            looked: 0,
        };
        let texts = facts(&seen)
            .iter()
            .map(|fact| fact.text)
            .collect::<Vec<_>>();
        assert_eq!(
            texts,
            [
                "projects.plan.violation",
                "projects.plan.missed",
                "projects.brief.late"
            ]
        );
    }

    #[test]
    fn what_moved_last_comes_first() {
        let binding = |id: &str, kind: &str, role: &str, at: &str| Binding {
            id: id.into(),
            binding_role: role.into(),
            added_at: at.into(),
            resource: Resource {
                r#type: kind.into(),
                id: id.into(),
                ..Resource::default()
            },
            ..Binding::default()
        };
        let goal = Project {
            bindings: vec![
                binding("file", "drive.file", "supporting", "2026-12-01T00:00:00Z"),
                binding("task", "todos.item", "supporting", "2026-12-02T00:00:00Z"),
            ],
            ..Project::default()
        };
        let saved = ms("2026-12-05T00:00:00Z").unwrap();
        let seen = Seen {
            goal: &goal,
            tasks: &[task("task", 1, 2, None, "done")],
            asked: &[],
            files: &[("file".into(), "Forecast".into(), saved)],
            now: saved,
            today: "2026-12-24".parse().unwrap(),
            zone: &TimeZone::UTC,
            looked: ms("2026-12-04T00:00:00Z").unwrap(),
        };
        let all = facts(&seen);
        assert_eq!(all[0].title, "Forecast");
        assert_eq!(
            (all[0].text, all[0].since),
            ("projects.context.updated", true)
        );
        assert_eq!((all[1].text, all[1].since), ("projects.brief.done", false));
    }
}
