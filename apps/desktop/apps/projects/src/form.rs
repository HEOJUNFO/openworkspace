//! The dialog that begins a project or changes what it says: its name, what it is for, when it is due, who takes part,
//! and an earlier one to learn from.

use std::{rc::Rc, sync::Arc};

use gpui::{
    App, AppContext, Context, Entity, IntoElement, Render, SharedString, Subscription, Window, div,
    prelude::*, px,
};
use gpui_component::{
    Disableable, WindowExt,
    checkbox::Checkbox,
    date_picker::{DatePicker, DatePickerEvent, DatePickerState},
    input::{Input, InputEvent, InputState, Textarea, TextareaState},
};
use jiff::civil::Time;
use ows_api::{
    Value,
    projects::{self as api, project_get::Project},
};
use ows_client::CallError;
use ows_ui::{
    Calls, Named, Off, Paints, Route, When, Words, Workspace, open,
    parts::{Ask, Pressed, column, field, pointed, quiet, row, toast, toast_problem},
    people::person,
    pick::{People, time_button},
};
use serde_json::json;

use crate::{
    goal::{self, Create, Record, Update},
    groups,
    reference::{Counts, checklist},
    sources::{Kind, stamp},
};

/// The way from the main thread's idea of a new project to what is made of it.
type Made = Result<(Project, Option<groups::Failure>), CallError>;

/// What the fields say: the words, the day it is due and who takes part.
type Said = ([SharedString; 4], Option<i64>, Vec<String>);
/// What follows once a project was saved.
type Changed = Rc<dyn Fn(&mut Window, &mut App)>;

pub struct Form {
    /// The project that is changed. There is none where one begins.
    of: Option<Arc<Project>>,
    title: Entity<InputState>,
    summary: Entity<TextareaState>,
    objective: Entity<InputState>,
    criteria: Entity<TextareaState>,
    day: Entity<DatePickerState>,
    time: Time,
    past: Vec<Project>,
    learns: Option<usize>,
    people: Entity<People>,
    group: bool,
    chat: bool,
    mail: bool,
    notify: bool,
    busy: bool,
    /// What the fields said when the dialog opened.
    before: Said,
    _heard: Vec<Subscription>,
}

/// Opens the dialog. `changed` is told once a project was saved.
pub fn edit(
    of: Option<Arc<Project>>,
    changed: impl Fn(&mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) {
    let fresh = of.is_none();
    let (title, action) = if fresh {
        ("projects.create", "projects.submit")
    } else {
        ("projects.edit", "projects.save")
    };
    let form = cx.new(|cx| Form::new(of, window, cx));
    let (shown, kept) = (form.clone(), form.clone());
    let changed = Rc::new(changed);
    let ask = Ask::new(cx.text(title), cx.text(action)).width(620.);
    let ask = ask.guard(move |cx| {
        let form = kept.read(cx);
        form.said(cx) != form.before
    });
    ask.open(
        move |_, _| shown.clone().into_any_element(),
        move |window, cx| {
            let changed = changed.clone();
            form.update(cx, |form, cx| form.save(changed, window, cx));
            false
        },
        window,
        cx,
    );
}

impl Form {
    fn new(of: Option<Arc<Project>>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let plan = of.as_ref().map(|goal| goal.plan()).unwrap_or_default();
        let line = |value: String, window: &mut Window, cx: &mut Context<Self>| {
            cx.new(|cx| InputState::new(window, cx).default_value(value))
        };
        let lines = |value: String, rows: usize, window: &mut Window, cx: &mut Context<Self>| {
            cx.new(|cx| {
                TextareaState::new(window, cx)
                    .auto_grow(rows, 8)
                    .default_value(value)
            })
        };
        let said = of.as_ref();
        let title = line(
            said.map(|goal| goal.title.clone()).unwrap_or_default(),
            window,
            cx,
        );
        let about = said.and_then(|goal| goal.summary.clone());
        let summary = lines(about.unwrap_or_default(), 3, window, cx);
        let objective = line(plan.objective.unwrap_or_default(), window, cx);
        let criteria = lines(plan.criteria.unwrap_or_default(), 2, window, cx);
        let day = cx.new(|cx| DatePickerState::new(window, cx));
        let due = said.and_then(|goal| goal.deadline());
        let mut time = Time::constant(18, 0, 0, 0);
        if let Some(due) = due {
            let at = cx.clock().at(due).datetime();
            time = at.time();
            day.update(cx, |day, cx| day.set_date(at.date(), window, cx));
        }
        let me = goal::me(cx);
        let hint = cx.text("projects.team.add");
        let people = cx.new(|cx| People::new(hint, window, cx).patient().without([me]));
        title.update(cx, |title, cx| title.focus(window, cx));
        let heard = vec![
            cx.subscribe(&day, |_, _, _: &DatePickerEvent, cx| cx.notify()),
            cx.subscribe(&title, |_, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            }),
        ];
        if of.is_none() {
            let input = api::ProjectListInput {
                state: Some("archived".into()),
                limit: Some(200),
                ..Default::default()
            };
            cx.call::<api::ProjectList>(input, |this, answer, _| {
                this.past = answer.map(|answer| answer.goals).unwrap_or_default();
            });
        }
        let chat = Workspace::of(cx).has("chat");
        let mut form = Self {
            of,
            title,
            summary,
            objective,
            criteria,
            day,
            time,
            past: vec![],
            learns: None,
            people,
            group: false,
            chat,
            mail: true,
            notify: false,
            busy: false,
            before: Said::default(),
            _heard: heard,
        };
        form.before = form.said(cx);
        form
    }
    fn said(&self, cx: &App) -> Said {
        let words = [
            self.title.read(cx).value(),
            self.summary.read(cx).value(),
            self.objective.read(cx).value(),
            self.criteria.read(cx).value(),
        ];
        (words, self.due(cx), self.people.read(cx).ids())
    }

    fn due(&self, cx: &App) -> Option<i64> {
        let day = self.day.read(cx).date().start()?;
        let at = day.to_datetime(self.time);
        let at = at.to_zoned_datetime(cx.clock().zone.clone()).ok()?;
        Some(at.timestamp().as_millisecond())
    }

    fn save(&mut self, changed: Changed, window: &mut Window, cx: &mut Context<Self>) {
        let read =
            |words: SharedString, most: usize| words.trim().chars().take(most).collect::<String>();
        let title = read(self.title.read(cx).value(), 240);
        if self.busy {
            return;
        }
        if title.is_empty() {
            return self.title.update(cx, |title, cx| title.focus(window, cx));
        }
        let (objective, criteria) = (
            read(self.objective.read(cx).value(), 1000),
            read(self.criteria.read(cx).value(), 4000),
        );
        let mut input =
            json!({ "title": title, "summary": read(self.summary.read(cx).value(), 4000) });
        let known = self.of.as_ref().and_then(|goal| goal.plan.clone());
        if known.is_some() || !objective.is_empty() || !criteria.is_empty() {
            let mut plan = known.unwrap_or_default();
            (plan.objective, plan.criteria) = (Some(objective), Some(criteria));
            input["plan"] = json!(plan);
        }
        let due = self.due(cx);
        self.busy = true;
        cx.notify();
        let Some(goal) = &self.of else {
            if let Some(due) = due {
                input["deadlineAt"] = stamp(due).into();
            }
            return self.create(input, window, cx);
        };
        if due != goal.deadline() {
            input["deadlineAt"] = due.map_or(Value::Null, |due| stamp(due).into());
        }
        input["projectId"] = goal.id.clone().into();
        input["expectedVersion"] = goal.version.into();
        cx.call_in::<Update>(window, input, move |this, answer, window, cx| {
            this.busy = false;
            match answer {
                Ok(_) => {
                    window.close_dialog(cx);
                    changed(window, cx);
                }
                // Someone else has changed it since. What was written stays, to be taken over by hand.
                Err(CallError::Refused(refused)) if refused.status == 409 => {
                    toast(cx.text("projects.head.changed"), window, cx);
                }
                Err(error) => toast_problem(&error, window, cx),
            }
        });
    }

    fn create(&mut self, mut input: Value, window: &mut Window, cx: &mut Context<Self>) {
        let people = self.people.read(cx).ids();
        input["participants"] = people
            .iter()
            .map(|id| json!({ "userId": id, "role": "contributor" }))
            .collect();
        let workspace = Workspace::of(cx)
            .me
            .workspace
            .clone()
            .unwrap_or_default()
            .id;
        if let Some(earlier) = self.learns.and_then(|at| self.past.get(at)) {
            let (kind, role) = Kind::Reference.resource();
            input["bindings"] = json!([{
                "resource": { "workspace": workspace, "type": kind, "id": earlier.id },
                "bindingRole": role,
            }]);
        }
        let name = input["title"].as_str().unwrap_or_default().to_owned();
        let group = self.group.then(|| groups::Options {
            name: name.chars().take(160).collect::<String>().trim().to_owned(),
            chat: self.chat,
            mail: self.mail,
            address: String::new(),
            every: "each",
            notify: self.notify,
            welcome: cx
                .text_with("projects.team.welcome", &[("name", name.into())])
                .to_string(),
        });
        let work = move |api: ows_client::Api| -> Made {
            let goal = api.call::<Create>(&input)?;
            let missed = group.and_then(|group| groups::create(&api, &goal, &group).err());
            Ok((goal, missed))
        };
        cx.work_in(window, work, |this, made: Made, window, cx| {
            this.busy = false;
            match made {
                Ok((goal, missed)) => {
                    window.close_dialog(cx);
                    open(Route::of(["projects", "p", &goal.id]), window, cx);
                    if let Some(missed) = missed {
                        say(&missed, &goal.title, window, cx);
                    }
                }
                Err(error) => toast_problem(&error, window, cx),
            }
        });
    }

    fn tick(
        &self,
        id: &'static str,
        label: &str,
        on: bool,
        set: fn(&mut Self, bool),
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let tick = Checkbox::new(id)
            .label(cx.text(label))
            .checked(on)
            .disabled(self.busy)
            .on_click(cx.listener(move |this, on: &bool, _, cx| {
                set(this, *on);
                cx.notify();
            }));
        pointed(tick, id)
    }
    fn draw_group(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let chat = Workspace::of(cx).has("chat");
        let group = self.tick(
            "make-group",
            "projects.form.group",
            self.group,
            |this, on| this.group = on,
            cx,
        );
        let chat = chat.then(|| {
            self.tick(
                "group-chat",
                "projects.team.chat",
                self.chat,
                |this, on| this.chat = on,
                cx,
            )
        });
        let mail = self.tick(
            "group-mail",
            "projects.team.mail",
            self.mail,
            |this, on| this.mail = on,
            cx,
        );
        let notify = self.mail.then(|| {
            self.tick(
                "group-notify",
                "projects.team.notify",
                self.notify,
                |this, on| this.notify = on,
                cx,
            )
        });
        let more = self.group.then(|| {
            column()
                .pl(px(24.))
                .gap(px(8.))
                .children(chat)
                .child(mail)
                .children(notify)
        });
        column().gap(px(8.)).child(group).children(more)
    }
    fn draw_past(&self, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        if self.past.is_empty() {
            return None;
        }
        let paint = cx.paint();
        let lines = self.past.iter().enumerate().map(|(at, goal)| {
            let chosen = self.learns == Some(at);
            row()
                .id(("past", at))
                .relative()
                .h(px(32.))
                .px(px(10.))
                .rounded(px(6.))
                .pressed(paint.focus_ring)
                .when(chosen, |line| {
                    line.bg(paint.primary_container)
                        .text_color(paint.on_primary_container)
                })
                .hover(|line| line.bg(paint.surface_container_high))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.learns = (this.learns != Some(at)).then_some(at);
                    cx.notify();
                }))
                .child(div().min_w_0().truncate().child(goal.title.clone()))
                .named(format!("learn from {}", goal.title))
                .into_any_element()
        });
        let list = column()
            .id("past")
            .max_h(px(140.))
            .overflow_y_scroll()
            .children(lines);
        let plan = self
            .learns
            .and_then(|at| self.past.get(at))
            .map(|goal| checklist(&Counts::of(goal), cx));
        Some(field(
            cx.text("projects.form.reference"),
            column().gap(px(8.)).child(list).children(plan),
            cx,
        ))
    }
}

/// Says which step after a group is not done.
pub fn say(missed: &groups::Failure, name: &str, window: &mut Window, cx: &mut App) {
    match missed {
        groups::Failure::Taken => toast(cx.text("projects.team.duplicate"), window, cx),
        groups::Failure::Refused(error) => toast_problem(error, window, cx),
        groups::Failure::After(text) => {
            let words = cx.text_with(text, &[("name", name.to_owned().into())]);
            toast(words, window, cx);
        }
    }
}

/// A line to write in, with the name the tour finds it by.
pub fn written(
    line: &Entity<InputState>,
    name: &'static str,
    busy: bool,
    cx: &App,
) -> impl IntoElement {
    div()
        .relative()
        .child(Input::new(line).off(busy, cx))
        .named(name)
}

/// Fields of several lines, named for the tour.
pub fn long(
    lines: &Entity<TextareaState>,
    name: &'static str,
    busy: bool,
    cx: &App,
) -> impl IntoElement {
    div()
        .relative()
        .child(Textarea::new(lines).off(busy, cx))
        .named(name)
}

impl Render for Form {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity().downgrade();
        let day = self.day.read(cx).date().start().is_some();
        let time = day.then(|| {
            time_button(
                "deadline-time",
                Some(self.time),
                None,
                move |time, _, cx| {
                    let _ = this.update(cx, |this, cx| {
                        this.time = time.unwrap_or(this.time);
                        cx.notify();
                    });
                },
            )
        });
        let deadline = row()
            .gap(px(8.))
            .child(
                div()
                    .relative()
                    .w(px(220.))
                    .child(
                        DatePicker::new(&self.day)
                            .cleanable(true)
                            .disabled(self.busy),
                    )
                    .named("deadline"),
            )
            .children(time);
        let more = self.of.is_none().then(|| {
            let me = Workspace::of(cx).me.user.clone();
            let owner = row()
                .gap(px(8.))
                .child(person(&me.id, me.name.clone(), me.picture.clone(), 22., cx))
                .child(SharedString::from(me.name));
            column()
                .gap(px(14.))
                .children(self.draw_past(cx))
                .child(field(cx.text("projects.team.owner"), owner, cx))
                .child(field(
                    cx.text("projects.nav.people"),
                    div()
                        .relative()
                        .child(self.people.clone())
                        .named("project-people"),
                    cx,
                ))
                .child(quiet(cx.text("projects.form.calendar"), cx))
                .child(self.draw_group(cx))
        });
        let name = written(&self.title, "project-name", self.busy, cx);
        let summary = long(&self.summary, "project-summary", self.busy, cx);
        let objective = written(&self.objective, "project-objective", self.busy, cx);
        let criteria = long(&self.criteria, "project-criteria", self.busy, cx);
        let lines = [
            field(cx.text("projects.name"), name, cx),
            field(cx.text("projects.summary"), summary, cx),
            field(cx.text("projects.plan.objective"), objective, cx),
            field(cx.text("projects.plan.criteria"), criteria, cx),
        ];
        let form = column()
            .id("project-form")
            .max_h(px(560.))
            .overflow_y_scroll()
            .pr(px(6.))
            .gap(px(14.))
            .children(lines)
            .child(field(cx.text("projects.plan.deadline"), deadline, cx))
            .children(more);
        div().relative().child(form).named("project-form")
    }
}
