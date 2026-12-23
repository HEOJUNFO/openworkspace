//! Talking about the project: a meeting that begins now, and an event in the project's own calendar, with a meeting or
//! without.

use gpui::{
    App, AppContext, Context, Entity, IntoElement, Render, SharedString, Window, div, prelude::*,
    px,
};
use gpui_component::{
    Disableable, Sizable, WindowExt,
    button::{Button, ButtonVariants},
    checkbox::Checkbox,
    input::InputState,
};
use ows_api::projects::project_get::{Discussion, Project};
use ows_client::{Api, CallError};
use ows_ui::{
    Calls, Named, Paints, Route, When, Words, Workspace, open,
    parts::{Ask, column, field, pointed, quiet, row, toast, toast_problem},
    people::person,
};
use serde_json::{Value, json};

use crate::{
    form::written,
    goal::{Goal, bound, me, name_of, zone_name},
    sources::{self, EVENT, Item, Kind, PROJECT, ROOM},
    span::Span,
};

/// Whether this person may begin a meeting here.
pub fn may(cx: &App) -> bool {
    let workspace = Workspace::of(cx);
    workspace.has("meet")
        && workspace
            .me
            .workspace
            .as_ref()
            .is_some_and(|one| one.role != "guest")
}

/// Everyone else of the project, by id and name.
fn others(goal: &Project, cx: &App) -> Vec<(String, String)> {
    let me = me(cx);
    let all = goal.participants.iter().filter(|one| one.user_id != me);
    all.map(|one| (one.user_id.clone(), name_of(one))).collect()
}
/// Says in the plan that a task is talked about there. Making the room may itself have changed the project, so it is
/// read again first.
fn discuss(api: &Api, project: &str, task: &str, kind: &str, id: &str) -> Result<(), CallError> {
    let now = sources::record(api, project)?;
    let mut plan = now.plan.clone().unwrap_or_default();
    let mut all = plan.discussions.take().unwrap_or_default();
    if all
        .iter()
        .any(|one| one.task_id == task && one.r#type == kind && one.id == id)
    {
        return Ok(());
    }
    all.push(Discussion {
        task_id: task.into(),
        r#type: kind.into(),
        id: id.into(),
    });
    plan.discussions = Some(all);
    let input = json!({ "projectId": project, "expectedVersion": now.version, "plan": plan });
    api.call_value(&format!("{PROJECT}.update"), &input)
        .map(|_| ())
}

/// Who is asked to come, as ticks.
fn draw_people<V: 'static>(
    people: &[(String, String)],
    chosen: &[String],
    busy: bool,
    of: fn(&mut V) -> &mut Vec<String>,
    cx: &mut Context<V>,
) -> Option<impl IntoElement + use<V>> {
    if people.is_empty() {
        return None;
    }
    let every = people.iter().map(|(id, _)| id.clone()).collect::<Vec<_>>();
    let all = Button::new("invite-all")
        .ghost()
        .small()
        .label(cx.text_with("projects.plan.inviteAll", &[("count", people.len().into())]))
        .disabled(busy || chosen.len() == people.len())
        .on_click(cx.listener(move |this, _, _, cx| {
            *of(this) = every.clone();
            cx.notify();
        }))
        .named("invite-all");
    let lines = people.iter().map(|(id, name)| {
        let who = id.clone();
        let tick = Checkbox::new(SharedString::from(format!("invite {id}")))
            .label(name.clone())
            .checked(chosen.contains(id))
            .disabled(busy)
            .on_click(cx.listener(move |this, on: &bool, _, cx| {
                let chosen = of(this);
                chosen.retain(|one| *one != who);
                if *on {
                    chosen.push(who.clone());
                }
                cx.notify();
            }));
        row()
            .gap(px(8.))
            .py(px(3.))
            .child(person(id, name.clone(), None, 22., cx))
            .child(pointed(tick, format!("invite {name}")))
    });
    let lines = lines.collect::<Vec<_>>();
    Some(
        column()
            .gap(px(6.))
            .child(
                row()
                    .justify_between()
                    .child(quiet(cx.text("projects.plan.invite"), cx))
                    .child(all),
            )
            .child(
                column()
                    .id("invited")
                    .max_h(px(180.))
                    .overflow_y_scroll()
                    .children(lines),
            ),
    )
}

struct Now {
    goal: Entity<Goal>,
    task: Option<Item>,
    title: Entity<InputState>,
    people: Vec<(String, String)>,
    chosen: Vec<String>,
    /// The room that was made, when only linking it failed.
    made: Option<(String, String)>,
    trouble: Option<SharedString>,
    busy: bool,
}
/// Asks what a meeting that begins now is called and who is told of it.
pub fn begin(goal: &Entity<Goal>, task: Option<&Item>, window: &mut Window, cx: &mut App) {
    let Some(record) = goal.read(cx).ready() else {
        return;
    };
    let now = cx.new(|cx| {
        let title = task.map_or(&record.title, |task| &task.title);
        let title = title.chars().take(200).collect::<String>();
        let title = cx.new(|cx| InputState::new(window, cx).default_value(title));
        title.update(cx, |title, cx| title.focus(window, cx));
        Now {
            goal: goal.clone(),
            task: task.cloned(),
            title,
            people: others(&record, cx),
            chosen: vec![],
            made: None,
            trouble: None,
            busy: false,
        }
    });
    let shown = now.clone();
    Ask::new(
        cx.text("projects.plan.instant"),
        cx.text("projects.plan.startRoom"),
    )
    .width(480.)
    .open(
        move |_, _| shown.clone().into_any_element(),
        move |window, cx| {
            now.update(cx, |now, cx| now.start(window, cx));
            false
        },
        window,
        cx,
    );
}
impl Now {
    fn start(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some((_, code)) = &self.made {
            let to = Route::of(["meet", code.as_str()]);
            window.close_dialog(cx);
            return open(to, window, cx);
        }
        let title = self
            .title
            .read(cx)
            .value()
            .trim()
            .chars()
            .take(200)
            .collect::<String>();
        if self.busy || title.is_empty() {
            return;
        }
        self.busy = true;
        self.trouble = None;
        cx.notify();
        let input = json!({ "title": title, "invitees": self.chosen, "calendarEvent": false });
        let goal = self.goal.read(cx);
        let (project, workspace) = (goal.id.clone(), goal.workspace());
        let task = self.task.as_ref().map(|task| task.id.clone());
        let make = move |api: Api| {
            let made = api.call_value("meet.meeting.create", &input)?;
            let text = |name: &str| {
                made["meeting"][name]
                    .as_str()
                    .unwrap_or_default()
                    .to_owned()
            };
            let room = (text("id"), text("code"));
            let link = || -> Result<(), CallError> {
                let input = bound(&project, &workspace, Kind::Meeting.resource(), &room.0);
                api.call_value(&format!("{PROJECT}.bind"), &input)?;
                match &task {
                    Some(task) => discuss(&api, &project, task, ROOM, &room.0),
                    None => Ok(()),
                }
            };
            let linked = link();
            Ok::<_, CallError>((room, linked))
        };
        cx.work_in(window, make, |this, answer, window, cx| {
            this.busy = false;
            match answer {
                Ok((room, Ok(()))) => {
                    window.close_dialog(cx);
                    open(Route::of(["meet", room.1.as_str()]), window, cx);
                }
                Ok((room, Err(error))) => {
                    let words = cx.text("projects.plan.linkProblem");
                    this.trouble = Some(format!("{words} {}", cx.problem(&error)).into());
                    this.made = Some(room);
                }
                Err(error) => toast_problem(&error, window, cx),
            }
            this.goal.update(cx, |goal, cx| goal.read(cx));
            cx.notify();
        });
    }
}
impl Render for Now {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let busy = self.busy || self.made.is_some();
        let people = draw_people(
            &self.people,
            &self.chosen,
            busy,
            |this| &mut this.chosen,
            cx,
        );
        let error = cx.paint().error;
        let ready = self
            .made
            .is_some()
            .then(|| quiet(cx.text("projects.plan.roomReady"), cx));
        column()
            .gap(px(14.))
            .child(field(
                cx.text("projects.plan.subject"),
                written(&self.title, "room-title", busy, cx),
                cx,
            ))
            .children(people)
            .child(quiet(cx.text("projects.plan.roomHelp"), cx))
            .children(
                self.trouble
                    .clone()
                    .map(|words| div().text_color(error).child(words)),
            )
            .children(ready)
    }
}

struct Event {
    goal: Entity<Goal>,
    task: Option<Item>,
    title: Entity<InputState>,
    span: Entity<Span>,
    people: Vec<(String, String)>,
    chosen: Vec<String>,
    meets: bool,
    busy: bool,
}
/// Puts an event into the project's calendar. From a task it is a meeting about that task.
pub fn schedule(
    goal: &Entity<Goal>,
    task: Option<&Item>,
    day: Option<jiff::civil::Date>,
    window: &mut Window,
    cx: &mut App,
) {
    let Some(record) = goal
        .read(cx)
        .ready()
        .filter(|goal| goal.schedule_id.is_some())
    else {
        return;
    };
    let clock = cx.clock();
    let today = clock.now().date();
    let planned = task
        .and_then(|task| task.start)
        .map(|at| clock.at(at).date());
    let day = day.or(planned).filter(|day| *day > today);
    // Today it begins at the next full hour, on another day in the morning.
    let hour = if day.is_some() {
        9
    } else {
        (clock.now().hour() + 1).min(23)
    };
    let start = day.unwrap_or(today).at(hour, 0, 0, 0);
    let end = crate::span::moved(None, start, 1);
    let event = cx.new(|cx| {
        let title = task.map(|task| task.title.clone()).unwrap_or_default();
        let title = cx.new(|cx| InputState::new(window, cx).default_value(title));
        title.update(cx, |title, cx| title.focus(window, cx));
        Event {
            goal: goal.clone(),
            task: task.cloned(),
            title,
            span: cx.new(|cx| Span::new("event", Some((start, end)), 1, window, cx)),
            people: others(&record, cx),
            chosen: vec![],
            meets: task.is_some() && may(cx),
            busy: false,
        }
    });
    let shown = event.clone();
    let title = if task.is_some() {
        "projects.plan.scheduleMeeting"
    } else {
        "projects.plan.createEvent"
    };
    Ask::new(cx.text(title), cx.text("projects.plan.create"))
        .width(500.)
        .open(
            move |_, _| shown.clone().into_any_element(),
            move |window, cx| {
                event.update(cx, |event, cx| event.save(window, cx));
                false
            },
            window,
            cx,
        );
}
impl Event {
    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let title = self
            .title
            .read(cx)
            .value()
            .trim()
            .chars()
            .take(200)
            .collect::<String>();
        let span = self.span.read(cx).value(cx);
        let Some(((start, end), zone)) = span.zip(zone_name(cx)) else {
            return;
        };
        let record = self.goal.read(cx).ready();
        let calendar = record.and_then(|goal| goal.schedule_id.clone());
        let Some(calendar) = calendar.filter(|_| !self.busy && !title.is_empty()) else {
            return;
        };
        self.busy = true;
        cx.notify();
        let (project, chosen, meets) = (
            self.goal.read(cx).id.clone(),
            self.chosen.clone(),
            self.meets,
        );
        let task = self.task.as_ref().map(|task| task.id.clone());
        let place = cx.clock().zone.clone();
        let moment = move |at: jiff::civil::DateTime| {
            let at = at
                .to_zoned_datetime(place.clone())
                .map(|at| at.timestamp().as_millisecond());
            at.unwrap_or_default()
        };
        let make = move |api: Api| -> Result<bool, CallError> {
            let id = if meets {
                let made = api.call_value(
                    "meet.meeting.create",
                    &json!({
                        "title": title, "invitees": chosen, "start": moment(start), "end": moment(end),
                        "timeZone": zone, "projectCalendar": calendar,
                    }),
                )?;
                made["meeting"]["calendarEventId"]
                    .as_str()
                    .map(str::to_owned)
            } else {
                let text = |at: jiff::civil::DateTime| at.strftime("%Y-%m-%dT%H:%M").to_string();
                let time = json!({ "kind": "zoned", "start": text(start), "end": text(end), "timeZone": zone });
                let mut input = json!({ "title": title, "calendar": calendar, "time": time });
                if !chosen.is_empty() {
                    input["attendees"] = Value::from(chosen);
                }
                let made = api.call_value("calendar.event.create", &input)?;
                made["id"].as_str().map(str::to_owned)
            };
            // The event stands when only saying what it is about failed.
            Ok(match (task, id) {
                (Some(task), Some(id)) => discuss(&api, &project, &task, EVENT, &id).is_ok(),
                (Some(_), None) => false,
                (None, _) => true,
            })
        };
        cx.work_in(window, make, |this, answer, window, cx| {
            this.busy = false;
            match answer {
                Ok(linked) => {
                    window.close_dialog(cx);
                    let words = if linked {
                        "projects.plan.saved"
                    } else {
                        "projects.plan.linkProblem"
                    };
                    toast(cx.text(words), window, cx);
                }
                Err(error) => toast_problem(&error, window, cx),
            }
            this.goal.update(cx, |goal, cx| goal.read(cx));
            cx.notify();
        });
    }
}
impl Render for Event {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let people = draw_people(
            &self.people,
            &self.chosen,
            self.busy,
            |this| &mut this.chosen,
            cx,
        );
        let meets = may(cx).then(|| {
            let tick = Checkbox::new("event-meets")
                .label(cx.text("projects.event.meets"))
                .checked(self.meets)
                .disabled(self.busy)
                .on_click(cx.listener(|this, on: &bool, _, cx| {
                    this.meets = *on;
                    cx.notify();
                }));
            pointed(tick, "event-meets")
        });
        let paint = cx.paint();
        let wrong = self.span.read(cx).value(cx).is_none().then(|| {
            div()
                .text_color(paint.error)
                .child(cx.text("projects.plan.rangeError"))
        });
        column()
            .gap(px(14.))
            .child(field(
                cx.text("projects.event.title"),
                written(&self.title, "event-title", self.busy, cx),
                cx,
            ))
            .child(self.span.clone())
            .children(wrong)
            .children(meets)
            .children(people)
    }
}
