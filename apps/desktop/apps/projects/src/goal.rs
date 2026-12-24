//! The project that is open: its record, what it is linked to, and its requests. Every section shows this one copy,
//! and it is read again when something of it changed.

use std::{collections::BTreeMap, sync::Arc};

use gpui::{Context, Entity, EventEmitter, Subscription, Window};
use jiff::tz::TimeZone;
use ows_api::{
    Capability, Value,
    projects::{
        self as api,
        project_get::{Binding, Participant, Plan, Project},
    },
};
use ows_client::{Api, api::Answer};
use ows_ui::{Calls, Loaded, When, Words, Workspace, parts::toast_problem};
use serde::Deserialize;
use serde_json::json;

use crate::{
    files::{self, Source},
    sources::{self, FILE, Item, Kind, REQUEST, Row, ms},
};

/// The same capabilities with a value as what they take: a plan goes back as it came, and `null` clears a field.
macro_rules! plain {
    ($($name:ident of $module:ident => $answer:ty,)*) => {$(
        pub struct $name;
        impl Capability for $name {
            const ID: &'static str = <api::$module as Capability>::ID;
            type Input = Value;
            type Output = $answer;
        }
    )*};
}
plain! {
    Update of ProjectUpdate => Project,
    Create of ProjectCreate => Project,
    Bind of ProjectBind => Binding,
    Unbind of ProjectUnbind => Value,
    People of ProjectParticipantsSet => Project,
    WatchCreate of ProjectWatchCreate => Value,
    ReportGenerate of ProjectReportGenerate => api::project_report_generate::Report,
    ShareGrant of ProjectShareGrant => api::ProjectShareGrantOutput,
    ShareRevoke of ProjectShareRevoke => api::ProjectShareRevokeOutput,
}

/// Changes the times of a task from the version that is shown.
pub struct Schedule;
impl Capability for Schedule {
    const ID: &'static str = "todos.item.schedule";
    type Input = Value;
    type Output = Value;
}
/// Changes a task, among other things the day it is due.
pub struct TaskUpdate;
impl Capability for TaskUpdate {
    const ID: &'static str = "todos.item.update";
    type Input = Value;
    type Output = Value;
}

/// A request for approval, with what the project shows of it.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Request {
    pub id: String,
    pub title: String,
    pub requester_id: String,
    pub requester_name: String,
    pub template_name: Option<String>,
    pub status: String,
    pub form_schema: Value,
    pub form_values: Value,
    pub attachments: Vec<Attached>,
    pub steps: Vec<Step>,
    pub can_decide: bool,
    pub can_return: bool,
    pub can_resubmit: bool,
    pub created_at: i64,
    pub updated_at: i64,
}
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Attached {
    pub file_id: String,
}
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Step {
    pub label: String,
    pub status: String,
    pub assigned_users: Vec<Assigned>,
    pub decisions: Vec<Decision>,
}
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Assigned {
    pub user_id: String,
    pub name: String,
}
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Decision {
    pub user_id: String,
    pub user_name: Option<String>,
    pub decision: String,
    pub comment: Option<String>,
    pub decided_at: i64,
}
impl Request {
    /// Under which of the filters it stands besides all.
    pub fn bucket(&self) -> &'static str {
        if self.status != "pending" && self.status != "returned" {
            "closed"
        } else if self.can_decide || self.can_return || self.can_resubmit {
            "mine"
        } else {
            "others"
        }
    }
}
/// A link to a request, which is missing where the person may not see it.
#[derive(Clone, Debug)]
pub struct Asked {
    pub binding: Binding,
    pub request: Option<Request>,
}

/// What the record says, in the words of the client.
pub trait Record {
    fn active(&self) -> bool;
    /// Whether the person may add to it and change its plan.
    fn editable(&self) -> bool;
    fn manages(&self) -> bool;
    fn deadline(&self) -> Option<i64>;
    fn plan(&self) -> Plan;
    fn of(&self, kind: Kind) -> Vec<&Binding>;
    fn files(&self) -> Vec<&Binding>;
    fn requests(&self) -> Vec<&Binding>;
    fn person(&self, id: &str) -> Option<&Participant>;
    /// Whether what is saved here keeps its sources, and whether a report or an approval holds them for good.
    fn keeps(&self) -> Option<bool>;
}
impl Record for Project {
    fn active(&self) -> bool {
        self.state == "active"
    }
    fn editable(&self) -> bool {
        self.active() && self.can_edit.unwrap_or(false)
    }
    fn manages(&self) -> bool {
        self.can_manage.unwrap_or(false)
    }
    fn deadline(&self) -> Option<i64> {
        self.deadline_at.as_deref().and_then(ms)
    }
    fn plan(&self) -> Plan {
        self.plan.clone().unwrap_or_default()
    }
    fn of(&self, kind: Kind) -> Vec<&Binding> {
        self.bindings
            .iter()
            .filter(|binding| Kind::of(binding) == Some(kind))
            .collect()
    }
    fn files(&self) -> Vec<&Binding> {
        self.bindings
            .iter()
            .filter(|binding| {
                let kind = binding.resource.r#type.as_str();
                (kind == FILE || kind == "file") && binding.communication.is_none()
            })
            .collect()
    }
    fn requests(&self) -> Vec<&Binding> {
        self.bindings
            .iter()
            .filter(|binding| binding.resource.r#type == REQUEST)
            .collect()
    }
    fn person(&self, id: &str) -> Option<&Participant> {
        self.participants.iter().find(|person| person.user_id == id)
    }
    fn keeps(&self) -> Option<bool> {
        let saved = |one: &Binding| one.retained.unwrap_or(false) || one.communication.is_some();
        self.bindings
            .iter()
            .any(saved)
            .then(|| self.reports_count > 0 || !self.requests().is_empty())
    }
}
/// How someone is called who takes part.
pub fn name_of(person: &Participant) -> String {
    person
        .name
        .clone()
        .or(person.email.clone())
        .unwrap_or_default()
}

pub enum Said {
    /// It is deleted, or the person has no access any more.
    Gone,
    /// Something of it was saved here. The workspace says so too, but later.
    Saved,
}
/// Reads a list that hangs from the project again when something of it was saved, here or elsewhere.
pub fn follow<V: 'static>(
    goal: &Entity<Goal>,
    cx: &mut Context<V>,
    read: impl Fn(&mut V, &mut Context<V>) + Copy + 'static,
) -> Subscription {
    let here = cx.subscribe(goal, move |this, _, said, cx| {
        if matches!(said, Said::Saved) {
            read(this, cx);
        }
    });
    Subscription::join(here, cx.follow(&["projects."], read))
}

pub struct Goal {
    pub id: String,
    pub record: Loaded<Arc<Project>>,
    pub rows: Loaded<Arc<Vec<Row>>>,
    pub asked: Loaded<Arc<Vec<Asked>>>,
    /// The files as they are now, by their ids.
    pub files: Loaded<Arc<BTreeMap<String, Source>>>,
    /// Something of it is being saved.
    pub busy: bool,
    /// The schedule or the graph has the whole window.
    pub wide: bool,
    turn: usize,
    _heard: Subscription,
}
impl EventEmitter<Said> for Goal {}

impl Goal {
    pub fn new(id: String, cx: &mut Context<Self>) -> Self {
        let heard = cx.follow(
            &[
                "projects.",
                "authorization.access.changed",
                "approvals.",
                "calendar.event.",
                "todos.item.",
                "meet.meeting.",
            ],
            |this, cx| this.read(cx),
        );
        let mut goal = Self {
            id,
            record: Loaded::Waiting,
            rows: Loaded::Waiting,
            asked: Loaded::Waiting,
            files: Loaded::Waiting,
            busy: false,
            wide: false,
            turn: 0,
            _heard: heard,
        };
        goal.read(cx);
        goal
    }

    pub fn widen(&mut self, wide: bool, cx: &mut Context<Self>) {
        self.wide = wide;
        cx.notify();
    }
    /// Reads it again, with everything that hangs from it, after something was saved.
    pub fn saved(&mut self, cx: &mut Context<Self>) {
        self.read(cx);
        cx.emit(Said::Saved);
    }
    pub fn read(&mut self, cx: &mut Context<Self>) {
        let input = api::ProjectGetInput {
            project_id: self.id.clone(),
            schedule_zone: zone_name(cx),
            ..Default::default()
        };
        let name = format!("project {}", self.id);
        cx.read::<api::ProjectGet>(&name, input, |this, answer, cx| {
            if let Err(ows_client::CallError::Refused(refused)) = &answer
                && matches!(refused.status, 403 | 404)
            {
                this.record = Loaded::Waiting;
                return cx.emit(Said::Gone);
            }
            this.set(answer.map(Arc::new), cx);
        });
    }
    /// Takes a new record and reads again what hangs from it.
    pub fn set(&mut self, answer: Answer<Arc<Project>>, cx: &mut Context<Self>) {
        self.record.take(answer);
        cx.notify();
        let Some(goal) = self.record.ready().cloned() else {
            return;
        };
        let clock = cx.clock();
        let (zone, today) = (clock.zone.clone(), clock.now().date());
        // What the record carries along is shown at once, and stands until the rest was asked for.
        if self.rows.ready().is_none() {
            let carried = sources::carried(&goal, &Kind::ALL, &zone);
            if carried.iter().all(|row| row.item.is_some()) {
                self.rows = Loaded::Ready(Arc::new(carried));
            }
        }
        self.turn += 1;
        let turn = self.turn;
        let during = sources::window(today, &zone, 0);
        let known = goal.clone();
        cx.work(
            move |api| sources::rows(&api, &known, &Kind::ALL, &zone, during),
            move |this, rows, _| {
                if this.turn == turn {
                    this.rows = Loaded::Ready(Arc::new(rows));
                }
            },
        );
        let known = goal.clone();
        cx.work(
            move |api| files::sources(&api, &known),
            move |this, files, _| {
                if this.turn == turn {
                    this.files = Loaded::Ready(Arc::new(files));
                }
            },
        );
        cx.work(
            move |api| requests(&api, &goal),
            move |this, asked, _| {
                if this.turn == turn {
                    this.asked = Loaded::Ready(Arc::new(asked));
                }
            },
        );
    }

    pub fn ready(&self) -> Option<Arc<Project>> {
        self.record.ready().cloned()
    }
    pub fn all(&self) -> Arc<Vec<Row>> {
        self.rows.ready().cloned().unwrap_or_default()
    }
    /// The tasks, as the record has them: they are there before anything else was asked.
    pub fn tasks(&self, cx: &gpui::App) -> Vec<Item> {
        let Some(goal) = self.ready() else {
            return vec![];
        };
        sources::carried(&goal, &[Kind::Task], &cx.clock().zone)
            .into_iter()
            .filter_map(|row| row.item)
            .filter(|task| task.status != "dismissed")
            .collect()
    }

    /// Calls something that changes the project, reads it again, and says it where that failed.
    pub fn change<C: Capability>(
        &mut self,
        input: C::Input,
        window: &Window,
        cx: &mut Context<Self>,
        then: impl FnOnce(&mut Self, C::Output, &mut Window, &mut Context<Self>) + 'static,
    ) where
        C::Output: 'static,
    {
        if self.busy {
            return;
        }
        self.busy = true;
        cx.notify();
        cx.call_in::<C>(window, input, move |this, answer, window, cx| {
            this.busy = false;
            match answer {
                Ok(answer) => {
                    then(this, answer, window, cx);
                    this.saved(cx);
                }
                Err(error) => {
                    toast_problem(&error, window, cx);
                    this.read(cx);
                }
            }
            cx.notify();
        });
    }
    /// Saves the plan as it was changed from the version that is shown.
    pub fn save_plan(
        &mut self,
        change: impl FnOnce(&mut Plan),
        window: &Window,
        cx: &mut Context<Self>,
        then: impl FnOnce(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) {
        let Some(goal) = self.ready() else { return };
        let mut plan = goal.plan();
        change(&mut plan);
        let input = json!({ "projectId": self.id, "expectedVersion": goal.version, "plan": plan });
        self.change::<Update>(input, window, cx, |this, _, window, cx| {
            then(this, window, cx);
        });
    }
    /// Links something of the workspace.
    pub fn link(
        &mut self,
        kind: &str,
        role: &str,
        id: &str,
        window: &Window,
        cx: &mut Context<Self>,
        then: impl FnOnce(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) {
        let input = bound(&self.id, &self.workspace(), (kind, role), id);
        self.change::<Bind>(input, window, cx, |this, _, window, cx| {
            then(this, window, cx);
        });
    }
    pub fn unlink(&mut self, binding: &Binding, window: &Window, cx: &mut Context<Self>) {
        let input = json!({
            "projectId": self.id, "bindingId": binding.id, "resource": binding.resource,
        });
        self.change::<Unbind>(input, window, cx, |_, _, _, _| {});
    }
    pub fn workspace(&self) -> String {
        self.record
            .ready()
            .map(|goal| goal.workspace_id.clone())
            .unwrap_or_default()
    }
}

/// What linking takes.
pub fn bound(project: &str, workspace: &str, (kind, role): (&str, &str), id: &str) -> Value {
    json!({
        "projectId": project,
        "resource": { "workspace": workspace, "type": kind, "id": id },
        "bindingRole": role,
    })
}
pub fn zone_name(cx: &gpui::App) -> Option<String> {
    cx.clock().zone.iana_name().map(str::to_owned)
}
pub fn zone(cx: &gpui::App) -> TimeZone {
    cx.clock().zone.clone()
}
pub fn me(cx: &gpui::App) -> String {
    Workspace::of(cx).me.user.id.clone()
}

/// The requests of a project, the last changed first.
pub fn requests(api: &Api, goal: &Project) -> Vec<Asked> {
    let mut all = vec![];
    for some in goal.requests().chunks(4) {
        std::thread::scope(|scope| {
            let asked = some
                .iter()
                .map(|binding| {
                    scope.spawn(|| {
                        let input = json!({ "id": binding.resource.id });
                        let request = api
                            .call_value("approvals.request.get", &input)
                            .ok()
                            .and_then(|value| serde_json::from_value(value).ok());
                        Asked {
                            binding: (*binding).clone(),
                            request,
                        }
                    })
                })
                .collect::<Vec<_>>();
            all.extend(asked.into_iter().filter_map(|one| one.join().ok()));
        });
    }
    all.sort_by_key(|one: &Asked| {
        std::cmp::Reverse(one.request.as_ref().map(|request| request.updated_at))
    });
    all
}

/// The words for the state of a project.
pub fn state_text(state: &str, cx: &gpui::App) -> gpui::SharedString {
    cx.text(&format!("projects.workspace.state.{state}"))
}
pub fn role_text(role: &str, cx: &gpui::App) -> gpui::SharedString {
    cx.text(&format!("projects.team.{role}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_report_holds_what_was_saved() {
        let mut goal = Project::default();
        assert_eq!(goal.keeps(), None);
        goal.bindings.push(Binding {
            retained: Some(true),
            ..Binding::default()
        });
        assert_eq!(goal.keeps(), Some(false));
        goal.reports_count = 1;
        assert_eq!(goal.keeps(), Some(true));
    }

    #[test]
    fn a_request_waits_for_whoever_can_act() {
        let mut request = Request {
            status: "pending".into(),
            ..Request::default()
        };
        assert_eq!(request.bucket(), "others");
        request.can_decide = true;
        assert_eq!(request.bucket(), "mine");
        request.status = "approved".into();
        assert_eq!(request.bucket(), "closed");
    }
}
