//! A new task of the project, and an open one: when it is worked on, who does it, and its place in the plan.

mod timing;

use crate::{
    extras::{Extras, Place},
    form::written,
    goal::{Goal, Record, bound, me, name_of, role_text, zone_name},
    sources::{self, Kind, PROJECT},
    span::{Moved, Span},
};
use gpui::{
    App, Context, Entity, IntoElement, Render, SharedString, Subscription, Window, div, prelude::*,
    px,
};
use gpui_component::{
    Disableable, Selectable, Sizable, WindowExt,
    button::Button,
    checkbox::Checkbox,
    date_picker::{DatePicker, DatePickerState},
    input::InputState,
};
use jiff::civil::{Date, DateTime};
use ows_api::projects::project_get::Project;
use ows_client::{Api, CallError};
use ows_ui::{
    Calls, Named, Paints, When, Words,
    parts::{Ask, column, field, quiet, row, toast, toast_problem},
    pick::choice_button,
};
use serde_json::json;
use std::sync::Arc;
pub use timing::show;

/// What is known of a task before it is written.
#[derive(Clone, Debug, Default)]
pub struct Draft {
    pub title: String,
    pub days: Option<(Date, Date)>,
}

fn text(at: DateTime) -> String {
    at.strftime("%Y-%m-%dT%H:%M").to_string()
}
/// Puts a task where it belongs in the plan. Making the task may have changed the project, so it is read again first.
fn save_place(api: &Api, project: &str, task: &str, place: &Place) -> Result<(), CallError> {
    let now = sources::record(api, project)?;
    let mut plan = now.plan();
    place.put(&mut plan, task);
    let input = json!({ "projectId": project, "expectedVersion": now.version, "plan": plan });
    api.call_value(&format!("{PROJECT}.update"), &input)
        .map(|_| ())
}

struct Compose {
    goal: Entity<Goal>,
    record: Arc<Project>,
    title: Entity<InputState>,
    span: Entity<Span>,
    extras: Entity<Extras>,
    due: Entity<DatePickerState>,
    owner: String,
    occupied: bool,
    /// The task that was made, when only its place in the plan is missing.
    made: Option<String>,
    busy: bool,
    _heard: [Subscription; 2],
}
pub fn create(goal: &Entity<Goal>, draft: Draft, window: &mut Window, cx: &mut App) {
    let Some(record) = goal.read(cx).ready() else {
        return;
    };
    let tasks = goal.read(cx).tasks(cx);
    let value = draft
        .days
        .map(|(first, last)| (first.at(9, 0, 0, 0), last.at(18, 0, 0, 0)));
    let compose = cx.new(|cx| {
        let title = cx.new(|cx| InputState::new(window, cx).default_value(draft.title));
        title.update(cx, |title, cx| title.focus(window, cx));
        let span = cx.new(|cx| Span::new("task", value, 9, window, cx));
        let extras = cx.new(|cx| Extras::new(&record, tasks, "", window, cx));
        extras.update(cx, |extras, _| extras.days = draft.days);
        let heard = [
            cx.subscribe(&span, |this: &mut Compose, span, _: &Moved, cx| {
                let days = span
                    .read(cx)
                    .value(cx)
                    .map(|(start, end)| (start.date(), end.date()));
                this.extras.update(cx, |extras, cx| {
                    extras.days = days;
                    cx.notify();
                });
                cx.notify();
            }),
            cx.observe(&extras, |_, _, cx| cx.notify()),
        ];
        Compose {
            goal: goal.clone(),
            record,
            title,
            span,
            extras,
            due: cx.new(|cx| DatePickerState::new(window, cx)),
            owner: me(cx),
            occupied: false,
            made: None,
            busy: false,
            _heard: heard,
        }
    });
    let shown = compose.clone();
    Ask::new(
        cx.text("projects.panel.createTask"),
        cx.text("projects.panel.createTask"),
    )
    .width(560.)
    .open(
        move |_, _| shown.clone().into_any_element(),
        move |window, cx| {
            compose.update(cx, |compose, cx| compose.save(window, cx));
            false
        },
        window,
        cx,
    );
}
impl Compose {
    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let title = self
            .title
            .read(cx)
            .value()
            .trim()
            .chars()
            .take(1024)
            .collect::<String>();
        let place = self.extras.read(cx).value().clone();
        let wrong = place.is_wrong() || self.span.read(cx).is_wrong(cx);
        if self.busy || title.is_empty() || wrong {
            return;
        }
        let mut input = json!({ "title": title, "busy": self.occupied });
        if let Some(list) = &self.record.schedule_id {
            input["list"] = list.clone().into();
        }
        if self.owner != me(cx) {
            input["projectAssignee"] = self.owner.clone().into();
        }
        if let Some(due) = self.due.read(cx).date().start() {
            input["due"] = due.to_string().into();
        }
        if let Some((start, end)) = self.span.read(cx).value(cx) {
            input["planned"] =
                json!({ "start": text(start), "end": text(end), "timeZone": zone_name(cx) });
        }
        self.busy = true;
        cx.notify();
        let project = self.record.id.clone();
        let workspace = self.record.workspace_id.clone();
        let (listed, made) = (self.record.schedule_id.is_some(), self.made.clone());
        let make = move |api: Api| {
            let id = match made {
                Some(id) => id,
                None => {
                    let made = api
                        .call_value("todos.item.create", &input)
                        .map_err(|error| (None, error))?;
                    made["id"].as_str().unwrap_or_default().to_owned()
                }
            };
            let finish = || -> Result<(), CallError> {
                if !listed {
                    let input = bound(&project, &workspace, Kind::Task.resource(), &id);
                    api.call_value(&format!("{PROJECT}.bind"), &input)?;
                }
                if !place.is_empty() {
                    save_place(&api, &project, &id, &place)?;
                }
                Ok(())
            };
            finish().map_err(|error| (Some(id.clone()), error))
        };
        cx.work_in(window, make, move |this, answer, window, cx| {
            this.busy = false;
            match answer {
                Ok(()) => {
                    window.close_dialog(cx);
                    toast(title.clone(), window, cx);
                }
                Err((made, error)) => {
                    this.made = made;
                    toast_problem(&error, window, cx);
                }
            }
            this.goal.update(cx, |goal, cx| goal.read(cx));
            cx.notify();
        });
    }
    fn draw_presets(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let today = cx.clock().now().date();
        let tomorrow = today.tomorrow().unwrap_or(today);
        let chosen = self.span.read(cx).value(cx).map(|(start, _)| start.date());
        let none = self.span.read(cx).is_empty(cx);
        let preset =
            |name: &'static str, label: &str, day: Option<Date>, cx: &mut Context<Self>| {
                Button::new(name)
                    .outline()
                    .small()
                    .selected(day.map_or(none, |day| chosen == Some(day)))
                    .label(cx.text(label))
                    .disabled(self.busy || self.made.is_some())
                    .on_click(cx.listener(move |this, _, window, cx| {
                        let start = day.map(|day| day.at(9, 0, 0, 0));
                        this.span
                            .update(cx, |span, cx| span.begin(start, window, cx));
                    }))
                    .named(name)
            };
        row()
            .gap(px(6.))
            .child(preset(
                "task-today",
                "projects.month.today",
                Some(today),
                cx,
            ))
            .child(preset(
                "task-tomorrow",
                "projects.plan.tomorrow",
                Some(tomorrow),
                cx,
            ))
            .child(preset("task-untimed", "projects.plan.noBlock", None, cx))
    }
}
impl Render for Compose {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let busy = self.busy || self.made.is_some();
        let mine = me(cx);
        let mut people = vec![(mine.clone(), cx.text("projects.plan.me"))];
        let others = self
            .record
            .participants
            .iter()
            .filter(|one| one.user_id != mine);
        people.extend(others.map(|one| (one.user_id.clone(), SharedString::from(name_of(one)))));
        let this = cx.entity().downgrade();
        let owner = choice_button("task-owner", &self.owner, people, move |id, _, cx| {
            let _ = this.update(cx, |this, cx| {
                this.owner = id;
                cx.notify();
            });
        });
        let due = div()
            .relative()
            .w(px(200.))
            .child(DatePicker::new(&self.due).cleanable(true).disabled(busy))
            .named("task-due");
        let presets = self.draw_presets(cx);
        let span = self.span.read(cx);
        let (timed, wrong) = (span.value(cx).is_some(), span.is_wrong(cx));
        let occupied = timed.then(|| {
            let tick = Checkbox::new("task-occupied")
                .label(cx.text("projects.plan.occupied"))
                .checked(self.occupied)
                .disabled(busy)
                .on_click(cx.listener(|this, on: &bool, _, cx| {
                    this.occupied = *on;
                    cx.notify();
                }));
            ows_ui::parts::pointed(tick, "task-occupied")
        });
        let wrong = wrong.then(|| {
            div()
                .text_color(paint.error)
                .child(cx.text("projects.plan.rangeError"))
        });
        let made = self
            .made
            .is_some()
            .then(|| quiet(cx.text("projects.plan.created"), cx));
        let zone = zone_name(cx).unwrap_or_default();
        column()
            .gap(px(14.))
            .child(field(
                cx.text("projects.panel.taskTitle"),
                written(&self.title, "task-title", busy),
                cx,
            ))
            .child(presets)
            .child(self.span.clone())
            .children(wrong)
            .child(
                row()
                    .gap(px(16.))
                    .child(field(role_text("owner", cx), row().child(owner), cx))
                    .child(field(cx.text("projects.panel.taskDue"), due, cx)),
            )
            .children(occupied)
            .child(self.extras.clone())
            .children(made)
            .child(quiet(format!("{} \u{b7} {zone}", self.record.title), cx))
    }
}
