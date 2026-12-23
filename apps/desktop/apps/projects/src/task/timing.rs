//! A task of the project: its time, its record and the meetings it is talked about in.

use super::{save_place, text};
use crate::{
    bits::place as section,
    extras::Extras,
    goal::{Goal, Record},
    rooms,
    sources::{self, EVENT, Item, Kind, ROOM, ms},
    span::Span,
};
use gpui::{
    AnyElement, App, Context, Entity, FontWeight, IntoElement, Render, SharedString, Subscription,
    Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, Sizable, WindowExt,
    button::{Button, ButtonVariants},
};
use jiff::{civil::DateTime, tz::TimeZone};
use ows_api::projects::project_get::Project;
use ows_client::{Api, CallError};
use ows_ui::{
    Calls, Loaded, Named, Paints, Route, When, Words, open,
    parts::{Ask, Pressed, column, quiet, row, symbol, toast, toast_problem, waiting_rows},
    people::person,
};
use serde_json::{Value, json};

/// What the record writes between the start and the end.
const DASH: &str = " \u{2013} ";

/// One change of a task, as its record keeps it.
#[derive(Clone, Debug, Default)]
struct Change {
    who: String,
    name: String,
    at: i64,
    fields: Vec<String>,
    from: String,
    to: String,
}
fn change(value: &Value) -> Change {
    let text = |name: &str| value[name].as_str().unwrap_or_default().to_owned();
    // The record keeps local times as machines write them.
    let when = |name: &str| {
        let said = text(name);
        let parts = said.split(DASH).map(|part| {
            part.parse::<DateTime>()
                .map(|at| at.strftime("%Y-%m-%d %H:%M").to_string())
                .unwrap_or_else(|_| part.to_owned())
        });
        parts.collect::<Vec<_>>().join(DASH)
    };
    let fields = value["fields"].as_array().into_iter().flatten();
    Change {
        who: text("by"),
        name: text("name"),
        at: ms(&text("at")).unwrap_or_default(),
        fields: fields
            .filter_map(|field| field.as_str().map(str::to_owned))
            .collect(),
        from: when("from"),
        to: when("to"),
    }
}
/// What a change is said to be: what weighs most of it.
pub(super) fn words_of(fields: &[String]) -> &'static str {
    let has = |name: &str| fields.iter().any(|field| field == name);
    if has("created") {
        "projects.plan.added"
    } else if has("done") {
        "projects.plan.doneBy"
    } else if has("reopened") {
        "projects.plan.reopenedBy"
    } else if has("planned") {
        "projects.plan.scheduling"
    } else {
        "projects.plan.changed"
    }
}

/// An open task: when it is worked on and its place in the plan.
struct Timing {
    goal: Entity<Goal>,
    task: Item,
    edits: bool,
    zone: TimeZone,
    original: Option<(DateTime, DateTime)>,
    span: Entity<Span>,
    extras: Entity<Extras>,
    related: Vec<Item>,
    more: bool,
    history: Option<Loaded<Vec<Change>>>,
    busy: bool,
    _heard: [Subscription; 2],
}
/// The events and rooms a task is talked about in: what goes on, then what comes, then what was.
pub(super) fn related(goal: &Project, task: &Item, dated: &[Item], now: i64) -> Vec<Item> {
    let plan = goal.plan();
    let links = plan
        .discussions
        .iter()
        .flatten()
        .filter(|link| link.task_id == task.id);
    let links = links.collect::<Vec<_>>();
    let has = |kind: &str, id: &str| {
        links
            .iter()
            .any(|link| link.r#type == kind && link.id == id)
    };
    let mut all = dated
        .iter()
        .filter(|item| item.kind == Kind::Event && has(EVENT, &item.id))
        .cloned()
        .collect::<Vec<_>>();
    all.extend(
        goal.bindings
            .iter()
            .filter(|one| one.resource.r#type == ROOM && has(ROOM, &one.resource.id))
            .map(|one| Item {
                kind: Kind::Meeting,
                id: one.resource.id.clone(),
                title: one.title.clone().unwrap_or_else(|| task.title.clone()),
                start: ms(&one.added_at),
                ..Item::default()
            }),
    );
    let group = |item: &Item| match (item.start, item.end) {
        _ if item.kind == Kind::Meeting => 2,
        (Some(start), Some(end)) if start <= now && end > now => 0,
        (Some(start), _) if start > now => 1,
        _ => 2,
    };
    all.sort_by_key(|item| {
        let at = item.start.unwrap_or_default();
        (group(item), if group(item) == 1 { at } else { -at })
    });
    all
}
pub fn show(goal: &Entity<Goal>, task: Item, window: &mut Window, cx: &mut App) {
    let Some(record) = goal.read(cx).ready() else {
        return;
    };
    let clock = cx.clock();
    let zone = task.zone.as_ref().and_then(|zone| TimeZone::get(zone).ok());
    let zone = zone.unwrap_or_else(|| clock.zone.clone());
    let now = clock.now().timestamp().as_millisecond();
    let local = |at: i64| {
        let at = jiff::Timestamp::from_millisecond(at).ok()?;
        Some(at.to_zoned_datetime(zone.clone()).datetime())
    };
    let original = task
        .end
        .and_then(|end| Some((local(task.start?)?, local(end)?)));
    let edits = record.editable() && task.editable && task.status == "open";
    let dated = sources::dated(&goal.read(cx).all());
    let tasks = goal.read(cx).tasks(cx);
    let mut about = related(&record, &task, &dated, now);
    let rows = goal.read(cx).all();
    for item in about.iter_mut().filter(|item| item.route.is_none()) {
        let row = rows.iter().find(|row| row.binding.resource.id == item.id);
        item.route = row.and_then(|row| row.item.as_ref()?.route.clone());
    }
    let timing = cx.new(|cx| {
        let span = cx.new(|cx| Span::new("task", original, 1, window, cx));
        let extras = cx.new(|cx| Extras::new(&record, tasks, &task.id, window, cx));
        extras.update(cx, |extras, _| {
            extras.days = original.map(|(start, end)| (start.date(), end.date()));
        });
        let heard = [
            cx.observe(&span, |_, _, cx| cx.notify()),
            cx.observe(&extras, |_, _, cx| cx.notify()),
        ];
        Timing {
            goal: goal.clone(),
            related: about,
            task,
            edits,
            zone,
            original,
            span,
            extras,
            more: false,
            history: None,
            busy: false,
            _heard: heard,
        }
    });
    let shown = timing.clone();
    let action = if edits {
        "projects.save"
    } else {
        "projects.panel.close"
    };
    Ask::new(cx.text("projects.plan.timing"), cx.text(action))
        .width(560.)
        .open(
            move |_, _| shown.clone().into_any_element(),
            move |window, cx| {
                if edits {
                    timing.update(cx, |timing, cx| timing.save(window, cx));
                }
                !edits
            },
            window,
            cx,
        );
}
impl Timing {
    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let extras = self.extras.read(cx);
        let place = extras.is_changed().then(|| extras.value().clone());
        let wrong = extras.value().is_wrong() || self.span.read(cx).is_wrong(cx);
        if self.busy || wrong {
            return;
        }
        let value = self.span.read(cx).value(cx);
        let moved = value != self.original;
        if !moved && place.is_none() {
            return window.close_dialog(cx);
        }
        self.busy = true;
        cx.notify();
        let mut input = json!({ "item": self.task.id, "expectedVersion": self.task.version });
        if let Some((start, end)) = value {
            input["start"] = text(start).into();
            input["end"] = text(end).into();
            input["timeZone"] = self.zone.iana_name().map(str::to_owned).into();
        }
        let (project, task) = (self.goal.read(cx).id.clone(), self.task.id.clone());
        let save = move |api: Api| -> Result<(), CallError> {
            if let Some(place) = place {
                save_place(&api, &project, &task, &place)?;
            }
            if moved {
                let act = if value.is_some() {
                    "todos.item.schedule"
                } else {
                    "todos.item.unschedule"
                };
                api.call_value(act, &input)?;
            }
            Ok(())
        };
        cx.work_in(window, save, |this, answer, window, cx| {
            this.busy = false;
            match answer {
                Ok(()) => {
                    window.close_dialog(cx);
                    toast(cx.text("projects.plan.saved"), window, cx);
                }
                Err(error) => toast_problem(&error, window, cx),
            }
            this.goal.update(cx, |goal, cx| goal.read(cx));
            cx.notify();
        });
    }
    fn read_history(&mut self, cx: &mut Context<Self>) {
        self.history = match self.history {
            Some(_) => None,
            None => {
                let input = json!({ "item": self.task.id });
                cx.work(
                    move |api| api.call_value("todos.item.get", &input),
                    |this, answer, _| {
                        let read = answer.map(|task| {
                            let all = task["scheduleChanges"].as_array().into_iter().flatten();
                            all.map(change).rev().collect()
                        });
                        if let Some(history) = &mut this.history {
                            history.take(read);
                        }
                    },
                );
                Some(Loaded::Waiting)
            }
        };
        cx.notify();
    }

    fn draw_acts(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let act = |name: &'static str, icon: &str, label: &str, cx: &App| {
            Button::new(name)
                .outline()
                .small()
                .icon(symbol(icon).size(px(16.)))
                .label(cx.text(label))
                .disabled(self.busy)
        };
        let talks = rooms::may(cx)
            && self
                .goal
                .read(cx)
                .ready()
                .is_some_and(|goal| goal.editable());
        let (now, later) = (self.goal.clone(), self.goal.clone());
        let (task, planned) = (self.task.clone(), self.task.clone());
        let talk = talks.then(|| {
            act("task-meet", "videocam", "projects.plan.instant", cx)
                .on_click(move |_, window, cx| {
                    window.close_dialog(cx);
                    rooms::begin(&now, Some(&task), window, cx);
                })
                .named("task-meet")
        });
        let plan = talks.then(|| {
            act(
                "task-schedule-meeting",
                "calendar_month",
                "projects.plan.scheduleMeeting",
                cx,
            )
            .on_click(move |_, window, cx| {
                window.close_dialog(cx);
                rooms::schedule(&later, Some(&planned), None, window, cx);
            })
            .named("task-schedule-meeting")
        });
        let connections = section(&self.goal.read(cx).id, "graph")
            .with("focus", json!([sources::TASK, self.task.id]).to_string());
        let place = Route::of(["tasks", "item", self.task.id.as_str()]);
        let leave = |to: Route| {
            move |_: &gpui::ClickEvent, window: &mut Window, cx: &mut App| {
                window.close_dialog(cx);
                open(to.clone(), window, cx);
            }
        };
        row()
            .flex_wrap()
            .gap(px(6.))
            .children(talk)
            .children(plan)
            .child(
                act("task-connections", "hub", "projects.plan.relations", cx)
                    .on_click(leave(connections))
                    .named("task-connections"),
            )
            .child(
                act("task-open", "open_in_new", "projects.plan.taskOpen", cx)
                    .on_click(leave(place))
                    .named("task-open"),
            )
    }
    fn draw_related(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.related.is_empty() {
            return None;
        }
        let paint = cx.paint();
        let count = if self.more { self.related.len() } else { 1 };
        let lines = self.related.iter().take(count).map(|item| {
            let to = item.route.clone();
            let event = Route::of(["calendar", "event", item.id.as_str()]);
            let when = match item.kind {
                Kind::Meeting => cx.text("projects.plan.roomReady").to_string(),
                _ => item
                    .start
                    .map(|at| cx.long(at).to_string())
                    .unwrap_or_default(),
            };
            row()
                .id(SharedString::from(format!("about {}", item.key())))
                .relative()
                .h(px(32.))
                .gap(px(8.))
                .px(px(8.))
                .rounded(px(6.))
                .pressed(paint.focus_ring)
                .hover(|line| line.bg(paint.surface_hover))
                .on_click(move |_, window, cx| {
                    window.close_dialog(cx);
                    open(to.clone().unwrap_or(event.clone()), window, cx);
                })
                .child(symbol("videocam").size(px(16.)))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .child(item.title.clone()),
                )
                .child(quiet(when, cx))
                .named(format!("about {}", item.title))
        });
        let lines = lines.collect::<Vec<_>>();
        let rest = self.related.len() - 1;
        let more = (rest > 0).then(|| {
            let label = if self.more {
                cx.text("projects.plan.fewerMeetings")
            } else {
                cx.text_with("projects.plan.moreMeetings", &[("count", rest.into())])
            };
            row().child(
                Button::new("more-meetings")
                    .ghost()
                    .small()
                    .label(label)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.more = !this.more;
                        cx.notify();
                    }))
                    .named("more-meetings"),
            )
        });
        Some(column().children(lines).children(more).into_any_element())
    }
    fn draw_history(&self, cx: &mut Context<Self>) -> gpui::Div {
        let open = self.history.is_some();
        let toggle = Button::new("task-history")
            .ghost()
            .small()
            .icon(
                symbol(if open {
                    "keyboard_arrow_down"
                } else {
                    "chevron_right"
                })
                .size(px(16.)),
            )
            .label(cx.text("projects.plan.history"))
            .on_click(cx.listener(|this, _, _, cx| this.read_history(cx)))
            .named("task-history");
        let said = |id: &str, name: &str, words: &str, cx: &App| {
            row()
                .gap(px(6.))
                .child(person(id, name.to_owned(), None, 20., cx))
                .child(cx.text_with(words, &[("name", name.to_owned().into())]))
        };
        // The record of an older task does not begin with its making, which the task itself still knows.
        let all = self.history.as_ref().and_then(Loaded::ready);
        let told = |one: &Change| one.fields.iter().any(|field| field == "created");
        let untold = all.is_some_and(|all| !all.iter().any(told));
        let creator = self.task.creator.as_ref().filter(|_| untold);
        let creator = creator.map(|who| said(&who.id, &who.name, "projects.plan.author", cx));
        let body = self.history.as_ref().map(|history| match history {
            Loaded::Waiting => waiting_rows(2),
            Loaded::Failed(error) => quiet(cx.problem(error), cx),
            Loaded::Ready(all) => column().gap(px(10.)).children(all.iter().map(|one| {
                let span = [&one.from, &one.to]
                    .into_iter()
                    .filter(|text| !text.is_empty());
                let span = span.cloned().collect::<Vec<_>>().join(" \u{2192} ");
                let name = if one.name.is_empty() {
                    &one.who
                } else {
                    &one.name
                };
                column()
                    .gap(px(2.))
                    .child(
                        row()
                            .gap(px(8.))
                            .child(said(&one.who, name, words_of(&one.fields), cx))
                            .child(quiet(cx.long(one.at), cx)),
                    )
                    .children((!span.is_empty()).then(|| quiet(span, cx).pl(px(26.))))
            })),
        });
        column()
            .gap(px(8.))
            .child(row().child(toggle))
            .children(creator)
            .children(body.map(|body| {
                div()
                    .id("changes of the task")
                    .relative()
                    .max_h(px(200.))
                    .overflow_y_scroll()
                    .child(body)
                    .named("task-changes")
            }))
    }
}
impl Render for Timing {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let edit = self.edits.then(|| {
            let wrong = self.span.read(cx).is_wrong(cx).then(|| {
                div()
                    .text_color(paint.error)
                    .child(cx.text("projects.plan.rangeError"))
            });
            column()
                .gap(px(14.))
                .child(self.span.clone())
                .children(wrong)
                .child(self.extras.clone())
        });
        // Whoever cannot change it still sees when it is.
        let fixed = (!self.edits).then(|| {
            let span = self.original.map(|(start, end)| {
                let days = |at: DateTime| at.strftime("%Y-%m-%d %H:%M").to_string();
                format!("{} \u{2013} {}", days(start), days(end))
            });
            let words = span.or(self.task.due_date.clone().map(|due| {
                cx.text_with("projects.plan.due", &[("date", due.into())])
                    .to_string()
            }));
            quiet(
                words.unwrap_or_else(|| cx.text("projects.plan.unscheduled").to_string()),
                cx,
            )
        });
        let acts = self.draw_acts(cx).into_any_element();
        let about = self.draw_related(cx);
        let history = self.draw_history(cx);
        column()
            .gap(px(14.))
            .child(
                div()
                    .text_size(px(15.))
                    .font_weight(FontWeight::BOLD)
                    .child(self.task.title.clone()),
            )
            .child(acts)
            .children(about)
            .children(fixed)
            .children(edit)
            .child(history)
            .child(quiet(
                self.zone.iana_name().unwrap_or_default().to_owned(),
                cx,
            ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ows_api::projects::project_get::{Binding, Discussion, Plan};

    #[test]
    fn what_goes_on_comes_first_and_what_was_last() {
        let event = |id: &str, start: i64, end: i64| Item {
            kind: Kind::Event,
            id: id.into(),
            start: Some(start),
            end: Some(end),
            ..Item::default()
        };
        let link = |kind: &str, id: &str| Discussion {
            task_id: "t".into(),
            r#type: kind.into(),
            id: id.into(),
        };
        let mut goal = Project::default();
        let ids = ["past", "older", "now", "next", "later"];
        let mut all = ids.map(|id| link(EVENT, id)).to_vec();
        all.push(link(ROOM, "room"));
        goal.plan = Some(Plan {
            discussions: Some(all),
            ..Plan::default()
        });
        let mut room = Binding::default();
        room.resource.r#type = ROOM.into();
        room.resource.id = "room".into();
        room.added_at = "1970-01-01T00:00:00Z".into();
        goal.bindings.push(room);
        let dated = [
            event("older", 10, 20),
            event("past", 50, 60),
            event("now", 90, 120),
            event("next", 200, 210),
            event("later", 300, 310),
            event("elsewhere", 95, 130),
        ];
        let task = Item {
            id: "t".into(),
            ..Item::default()
        };
        let order = related(&goal, &task, &dated, 100);
        let order = order
            .iter()
            .map(|item| item.id.as_str())
            .collect::<Vec<_>>();
        assert_eq!(order, ["now", "next", "later", "past", "older", "room"]);
    }

    #[test]
    fn a_change_says_what_weighs_most() {
        let fields = |names: &[&str]| {
            names
                .iter()
                .map(|name| (*name).to_owned())
                .collect::<Vec<_>>()
        };
        assert_eq!(
            words_of(&fields(&["planned", "done"])),
            "projects.plan.doneBy"
        );
        assert_eq!(words_of(&fields(&["title"])), "projects.plan.changed");
        let one = change(
            &json!({ "by": "ada", "at": "2026-03-02T09:00:00Z", "fields": ["planned"], "from": "2026-03-02T09:00:00 \u{2013} 2026-03-02T10:00:00" }),
        );
        assert_eq!(one.from, "2026-03-02 09:00 \u{2013} 2026-03-02 10:00");
    }
}
