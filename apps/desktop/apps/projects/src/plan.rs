//! The plan of a project: what it is for, its milestones, and which task waits for which.

use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

use gpui::{
    AnyElement, App, AppContext, Context, Div, Entity, FontWeight, IntoElement, Render,
    SharedString, Subscription, Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, Sizable, WindowExt,
    button::{Button, ButtonVariants},
    checkbox::Checkbox,
    date_picker::{DatePicker, DatePickerState},
    input::{Input, InputEvent, InputState},
    progress::Progress,
};
use jiff::civil::Date;
use ows_api::projects::project_get::{Dependency, Milestone, Plan, Project};
use ows_ui::{
    Named, Paints, When, Words,
    parts::{Ask, Pressed, column, field, icon_button, pointed, quiet, row, symbol, toast},
};

use crate::{
    form::written,
    goal::{Goal, Record, zone},
    groups::fresh,
    pick_task::{PickTask, Picked},
    sources::{Item, start_of},
};

fn ordered(plan: &Plan) -> Vec<Milestone> {
    let mut all = plan.milestones.clone();
    all.sort_by(|a, b| a.date.cmp(&b.date));
    all
}

/// The objective, what comes next, and how far it is.
pub fn summary(goal: &Project, tasks: &[Item], edit: Option<Button>, cx: &App) -> Option<Div> {
    let plan = goal.plan();
    let marks = ordered(&plan);
    let next = marks.iter().find(|mark| !mark.done);
    let said = |text: &Option<String>| text.clone().filter(|text| !text.is_empty());
    let (objective, criteria) = (said(&plan.objective), said(&plan.criteria));
    if objective.is_none() && criteria.is_none() && marks.is_empty() && edit.is_none() {
        return None;
    }
    let paint = cx.paint();
    let zone = zone(cx);
    let part = |done: usize, all: usize| (all > 0).then(|| done as f32 / all as f32 * 100.);
    let reached = marks.iter().filter(|mark| mark.done).count();
    let finished = tasks.iter().filter(|task| task.done()).count();
    let share = part(reached, marks.len()).or(part(finished, tasks.len()));
    let title = if objective.is_some() || edit.is_some() {
        "projects.plan.objective"
    } else {
        "projects.plan.milestones"
    };
    let words = column()
        .flex_1()
        .min_w(px(220.))
        .gap(px(4.))
        .child(quiet(cx.text(title), cx))
        .children(objective.map(|text| div().font_weight(FontWeight::BOLD).child(text)))
        .children(criteria.map(|text| {
            quiet(
                format!("{} \u{b7} {text}", cx.text("projects.plan.criteria")),
                cx,
            )
        }))
        .children(edit.map(|edit| row().child(edit)));
    let next = next.map(|mark| {
        let day = mark.date.parse::<Date>().unwrap_or_default();
        let last = tasks
            .iter()
            .filter(|task| !task.done())
            .filter_map(|task| task.end)
            .max();
        let late = last > goal.deadline() && goal.deadline().is_some();
        column()
            .w(px(200.))
            .gap(px(4.))
            .child(quiet(
                format!(
                    "{} \u{b7} {}",
                    cx.text("projects.plan.recent"),
                    cx.clock().date(start_of(day, &zone))
                ),
                cx,
            ))
            .child(
                div()
                    .font_weight(FontWeight::BOLD)
                    .child(mark.title.clone()),
            )
            .children(last.map(|last| {
                let date = cx.clock().date(last);
                quiet(
                    cx.text_with("projects.plan.estimate", &[("date", date.into())]),
                    cx,
                )
                .when(late, |line| line.text_color(paint.error))
            }))
    });
    let bar = share.map(|share| {
        let what = if marks.is_empty() {
            "projects.plan.tasks"
        } else {
            "projects.plan.milestones"
        };
        column()
            .w(px(180.))
            .gap(px(8.))
            .child(quiet(
                format!("{} \u{b7} {}%", cx.text(what), share.round()),
                cx,
            ))
            .child(Progress::new("plan-share").value(share).h(px(6.)))
    });
    Some(
        row()
            .items_start()
            .flex_wrap()
            .gap(px(24.))
            .child(words)
            .children(next)
            .children(bar),
    )
}

/// Whether a milestone is behind: it is past its day, or a task of it is planned to end after it.
fn behind(mark: &Milestone, tasks: &[Item], today: Date, cx: &App) -> Option<&'static str> {
    let day = mark.date.parse::<Date>().ok()?;
    if mark.done {
        return None;
    }
    if day < today {
        return Some("projects.plan.late");
    }
    let end = start_of(day.tomorrow().ok()?, &zone(cx));
    tasks
        .iter()
        .filter(|task| mark.task_ids.contains(&task.id) && !task.done())
        .any(|task| task.overdue || task.end.is_some_and(|at| at > end))
        .then_some("projects.plan.risk")
}

/// The milestones in a row, each a button that opens it, and what waits for what.
pub fn track(
    goal: &Entity<Goal>,
    record: &Arc<Project>,
    tasks: &[Item],
    cx: &mut App,
) -> Option<Div> {
    let plan = record.plan();
    let edits = record.editable();
    if !edits && plan.milestones.is_empty() && plan.dependencies.is_empty() {
        return None;
    }
    let paint = cx.paint();
    let today = cx.clock().now().date();
    let marks = ordered(&plan).into_iter().map(|mark| {
        let known = |id: &String| tasks.iter().find(|task| task.id == *id);
        let there = mark.task_ids.iter().filter_map(known).collect::<Vec<_>>();
        let done = there.iter().filter(|task| task.done()).count();
        let warns = behind(&mark, tasks, today, cx);
        let day = mark.date.parse::<Date>().unwrap_or_default();
        let mut words = cx.clock().date(start_of(day, &zone(cx)));
        if !there.is_empty() {
            words.push_str(&format!(" \u{b7} {done}/{}", there.len()));
        }
        if let Some(warns) = warns {
            words.push_str(&format!(" \u{b7} {}", cx.text(warns)));
        }
        let (icon, color) = match (mark.done, warns) {
            (true, _) => ("check_circle", paint.success),
            (_, Some(_)) => ("error", paint.error),
            _ => ("flag", paint.primary),
        };
        let (goal, title) = (goal.clone(), mark.title.clone());
        row()
            .id(SharedString::from(format!("mark {}", mark.id)))
            .relative()
            .gap(px(8.))
            .px(px(10.))
            .py(px(6.))
            .max_w(px(260.))
            .border_1()
            .border_color(paint.outline_variant)
            .rounded(px(8.))
            .when(edits, |line| {
                line.pressed(paint.focus_ring)
                    .hover(|line| line.bg(paint.surface_hover))
                    .on_click(move |_, window, cx| milestone(&goal, Some(mark.clone()), window, cx))
            })
            .child(symbol(icon).size(px(18.)).text_color(color))
            .child(
                column()
                    .min_w_0()
                    .child(div().truncate().child(title.clone()))
                    .child(quiet(words, cx).text_size(px(12.))),
            )
            .named(format!("milestone {title}"))
            .into_any_element()
    });
    let marks = marks.collect::<Vec<_>>();
    let add = edits.then(|| {
        let goal = goal.clone();
        Button::new("new-milestone")
            .ghost()
            .icon(symbol("add").size(px(16.)))
            .label(cx.text("projects.plan.new"))
            .on_click(move |_, window, cx| milestone(&goal, None, window, cx))
            .named("new-milestone")
    });
    let shown = goal.clone();
    let links = Button::new("dependencies")
        .ghost()
        .icon(symbol("link").size(px(16.)))
        .label(format!(
            "{} \u{b7} {}",
            cx.text("projects.plan.links"),
            plan.dependencies.len()
        ))
        .on_click(move |_, window, cx| dependencies(&shown, window, cx))
        .named("dependencies");
    Some(
        row()
            .flex_wrap()
            .gap(px(8.))
            .children(marks)
            .children(add)
            .child(links),
    )
}

struct Mark {
    goal: Entity<Goal>,
    of: Milestone,
    fresh: bool,
    title: Entity<InputState>,
    day: Entity<DatePickerState>,
    find: Entity<InputState>,
    _heard: Subscription,
}
/// Opens a milestone to change it, or a new one.
pub fn milestone(goal: &Entity<Goal>, of: Option<Milestone>, window: &mut Window, cx: &mut App) {
    let new = of.is_none();
    let today = cx.clock().now().date();
    let of = of.unwrap_or_else(|| Milestone {
        id: fresh(),
        date: today.to_string(),
        ..Milestone::default()
    });
    let mark = cx.new(|cx| {
        let title = cx.new(|cx| InputState::new(window, cx).default_value(of.title.clone()));
        let day = cx.new(|cx| {
            let mut day = DatePickerState::new(window, cx);
            day.set_date(of.date.parse::<Date>().unwrap_or(today), window, cx);
            day
        });
        let hint = cx.text("projects.plan.find");
        let find = cx.new(|cx| InputState::new(window, cx).placeholder(hint));
        title.update(cx, |title, cx| title.focus(window, cx));
        let heard = cx.subscribe(&find, |_, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        });
        Mark {
            goal: goal.clone(),
            of,
            fresh: new,
            title,
            day,
            find,
            _heard: heard,
        }
    });
    let shown = mark.clone();
    let title = if new {
        "projects.plan.new"
    } else {
        "projects.plan.edit"
    };
    Ask::new(cx.text(title), cx.text("projects.save")).open(
        move |_, _| shown.clone().into_any_element(),
        move |window, cx| mark.update(cx, |mark, cx| mark.save(window, cx)),
        window,
        cx,
    );
}
impl Mark {
    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let title = self.title.read(cx).value().trim().to_owned();
        let day = self.day.read(cx).date().start();
        let Some(day) = day.filter(|_| !title.is_empty()) else {
            return false;
        };
        self.of.title = title.chars().take(240).collect();
        self.of.date = day.to_string();
        let mark = self.of.clone();
        self.goal.update(cx, |goal, cx| {
            let change = |plan: &mut Plan| {
                plan.milestones.retain(|one| one.id != mark.id);
                plan.milestones.push(mark);
            };
            goal.save_plan(change, window, cx, |_, _, _| {});
        });
        true
    }
    fn remove(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let id = self.of.id.clone();
        window.close_dialog(cx);
        self.goal.update(cx, |goal, cx| {
            let change = |plan: &mut Plan| plan.milestones.retain(|one| one.id != id);
            goal.save_plan(change, window, cx, |_, _, _| {});
        });
    }
}
impl Render for Mark {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tasks = self.goal.read(cx).tasks(cx);
        let wanted = self.find.read(cx).value().trim().to_lowercase();
        let reached = Checkbox::new("reached")
            .label(cx.text("projects.plan.reached"))
            .checked(self.of.done)
            .on_click(cx.listener(|this, on: &bool, _, cx| {
                this.of.done = *on;
                cx.notify();
            }));
        let lines = tasks
            .iter()
            .filter(|task| task.title.to_lowercase().contains(&wanted))
            .take(100)
            .map(|task| {
                let id = task.id.clone();
                let tick = Checkbox::new(SharedString::from(id.clone()))
                    .label(task.title.clone())
                    .checked(self.of.task_ids.contains(&id))
                    .on_click(cx.listener(move |this, on: &bool, _, cx| {
                        this.of.task_ids.retain(|one| *one != id);
                        if *on {
                            this.of.task_ids.push(id.clone());
                        }
                        cx.notify();
                    }));
                pointed(tick, format!("of the milestone {}", task.title)).into_any_element()
            })
            .collect::<Vec<_>>();
        let linked = (!tasks.is_empty()).then(|| {
            let label = format!(
                "{} \u{b7} {}",
                cx.text("projects.plan.tasks"),
                self.of.task_ids.len()
            );
            field(
                label,
                column()
                    .gap(px(8.))
                    .child(Input::new(&self.find).small())
                    .child(
                        column()
                            .id("tasks of the milestone")
                            .max_h(px(180.))
                            .overflow_y_scroll()
                            .gap(px(8.))
                            .children(lines),
                    ),
                cx,
            )
        });
        let remove = (!self.fresh).then(|| {
            row().child(
                Button::new("remove-milestone")
                    .ghost()
                    .icon(symbol("delete").size(px(16.)))
                    .label(cx.text("projects.plan.remove"))
                    .on_click(cx.listener(|this, _, window, cx| this.remove(window, cx)))
                    .named("remove-milestone"),
            )
        });
        column()
            .gap(px(14.))
            .child(field(
                cx.text("projects.plan.name"),
                written(&self.title, "milestone-name", false, cx),
                cx,
            ))
            .child(field(
                cx.text("projects.plan.date"),
                div()
                    .relative()
                    .w(px(220.))
                    .child(DatePicker::new(&self.day))
                    .named("milestone-day"),
                cx,
            ))
            .child(pointed(reached, "milestone-reached"))
            .children(linked)
            .children(remove)
    }
}

/// Whether one task after the other would lead back to the first.
pub fn turns_back(links: &[Dependency], before: &str, after: &str) -> bool {
    let mut next: HashMap<&str, Vec<&str>> = HashMap::new();
    for link in links {
        next.entry(&link.before).or_default().push(&link.after);
    }
    let mut reached = HashSet::from([after]);
    let mut open = vec![after];
    while let Some(task) = open.pop() {
        for after in next.get(task).into_iter().flatten() {
            if reached.insert(after) {
                open.push(after);
            }
        }
    }
    reached.contains(before)
}

/// From how many connections on they can be searched.
const MANY: usize = 50;

struct Links {
    goal: Entity<Goal>,
    find: Entity<InputState>,
    before: Entity<PickTask>,
    after: Entity<PickTask>,
    _heard: Vec<Subscription>,
}
fn dependencies(goal: &Entity<Goal>, window: &mut Window, cx: &mut App) {
    let editable = goal.read(cx).ready().is_some_and(|goal| goal.editable());
    let links = cx.new(|cx| {
        let tasks = goal.read(cx).tasks(cx);
        let mut pick = |label: &str, cx: &mut Context<Links>| {
            let (label, tasks) = (cx.text(label), tasks.clone());
            cx.new(|cx| PickTask::new(label, tasks, window, cx))
        };
        let (before, after) = (
            pick("projects.plan.before", cx),
            pick("projects.plan.after", cx),
        );
        let hint = cx.text("projects.plan.findLink");
        let find = cx.new(|cx| InputState::new(window, cx).placeholder(hint));
        let heard = vec![
            cx.observe(goal, |_, _, cx| cx.notify()),
            cx.subscribe(&find, |_, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            }),
            cx.subscribe(&before, |_, _, _: &Picked, cx| cx.notify()),
            cx.subscribe(&after, |_, _, _: &Picked, cx| cx.notify()),
        ];
        Links {
            goal: goal.clone(),
            find,
            before,
            after,
            _heard: heard,
        }
    });
    let (shown, asked) = (links.clone(), links.clone());
    let action = if editable {
        "projects.plan.add"
    } else {
        "projects.workspace.done"
    };
    Ask::new(cx.text("projects.plan.links"), cx.text(action))
        .width(620.)
        .ready(move |cx| !editable || asked.read(cx).chosen(cx).is_some())
        .open(
            move |_, _| shown.clone().into_any_element(),
            move |window, cx| !editable || links.update(cx, |links, cx| links.add(window, cx)),
            window,
            cx,
        );
}
impl Links {
    /// The two tasks to connect, once both are chosen.
    fn chosen(&self, cx: &App) -> Option<(Item, Item)> {
        let before = self.before.read(cx).chosen.clone();
        before.zip(self.after.read(cx).chosen.clone())
    }
    fn add(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some((before, after)) = self.chosen(cx) else {
            return false;
        };
        let Some(goal) = self.goal.read(cx).ready() else {
            return false;
        };
        let known = goal.plan().dependencies;
        let there = known
            .iter()
            .any(|link| link.before == before.id && link.after == after.id);
        if there || turns_back(&known, &before.id, &after.id) {
            toast(cx.text("projects.plan.cycle"), window, cx);
            return false;
        }
        for pick in [&self.before, &self.after] {
            pick.update(cx, |pick, cx| pick.clear(cx));
        }
        self.goal.update(cx, |goal, cx| {
            let link = Dependency {
                before: before.id,
                after: after.id,
            };
            goal.save_plan(
                |plan| plan.dependencies.push(link),
                window,
                cx,
                |_, _, _| {},
            );
        });
        false
    }
    fn draw_link(
        &self,
        link: &Dependency,
        tasks: &[Item],
        edits: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let title = |id: &str| {
            let title = title_of(tasks, id).map(|title| SharedString::from(title.to_owned()));
            title.unwrap_or_else(|| cx.text("projects.panel.unavailable"))
        };
        let (before, after) = (title(&link.before), title(&link.after));
        let name = format!("unlink {before} {after}");
        let gone = link.clone();
        let paint = cx.paint();
        let remove = edits.then(|| {
            icon_button(
                SharedString::from(name.clone()),
                "close",
                cx.text("projects.plan.remove"),
            )
            .small()
            .disabled(self.goal.read(cx).busy)
            .on_click(cx.listener(move |this, _, window, cx| {
                let gone = gone.clone();
                this.goal.update(cx, |goal, cx| {
                    let change = |plan: &mut Plan| plan.dependencies.retain(|one| *one != gone);
                    goal.save_plan(change, window, cx, |_, _, _| {});
                });
            }))
            .named(name)
        });
        row()
            .h(px(36.))
            .gap(px(8.))
            .border_b_1()
            .border_color(paint.outline_variant)
            .child(div().flex_1().min_w_0().truncate().child(before))
            .child(symbol("arrow_forward").size(px(16.)))
            .child(div().flex_1().min_w_0().truncate().child(after))
            .children(remove)
            .into_any_element()
    }
}
impl Render for Links {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(goal) = self.goal.read(cx).ready() else {
            return column();
        };
        let tasks = self.goal.read(cx).tasks(cx);
        let (links, edits) = (goal.plan().dependencies, goal.editable());
        let wanted = self.find.read(cx).value().trim().to_lowercase();
        let find = (links.len() > MANY).then(|| {
            div()
                .relative()
                .child(Input::new(&self.find))
                .named("find-link")
        });
        let lines = links
            .iter()
            .filter(|link| mentions(link, &tasks, &wanted))
            .map(|link| self.draw_link(link, &tasks, edits, cx))
            .collect::<Vec<_>>();
        let fields = (edits && tasks.len() > 1).then(|| {
            row()
                .items_start()
                .gap(px(12.))
                .child(
                    div()
                        .relative()
                        .flex_1()
                        .min_w_0()
                        .child(self.before.clone())
                        .named("before"),
                )
                .child(
                    div()
                        .relative()
                        .flex_1()
                        .min_w_0()
                        .child(self.after.clone())
                        .named("after"),
                )
        });
        let needs = (tasks.len() < 2).then(|| quiet(cx.text("projects.plan.need"), cx));
        column()
            .gap(px(14.))
            .children(find)
            .child(
                column()
                    .id("links")
                    .max_h(px(260.))
                    .overflow_y_scroll()
                    .children(lines),
            )
            .children(fields)
            .children(needs)
    }
}

fn title_of<'a>(tasks: &'a [Item], id: &str) -> Option<&'a str> {
    let task = tasks.iter().find(|task| task.id == id);
    task.map(|task| task.title.as_str())
}
/// Whether one of the two tasks is called what is looked for.
fn mentions(link: &Dependency, tasks: &[Item], wanted: &str) -> bool {
    let named = |id| title_of(tasks, id).is_some_and(|it| it.to_lowercase().contains(wanted));
    wanted.is_empty() || named(&link.before) || named(&link.after)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_task_never_waits_for_itself() {
        let link = |before: &str, after: &str| Dependency {
            before: before.into(),
            after: after.into(),
        };
        let links = [link("a", "b"), link("b", "c")];
        assert!(turns_back(&links, "c", "a"));
        assert!(turns_back(&links, "a", "a"));
        assert!(!turns_back(&links, "a", "c"));
    }
}
