//! A task's place in the plan: when it was meant to be done, what comes before it, and the milestones it counts for.

use std::collections::BTreeMap;

use gpui::{
    AnyElement, App, AppContext, Context, Entity, FontWeight, IntoElement, Render, SharedString,
    Subscription, Window, div, prelude::*, px,
};
use gpui_component::{
    Selectable, Sizable,
    button::{Button, ButtonVariants},
    calendar::Date as Chosen,
    date_picker::{DatePicker, DatePickerEvent, DatePickerState},
    input::{Input, InputEvent, InputState},
};
use jiff::civil::Date;
use ows_api::projects::project_get::{Baseline, Dependency, Milestone, Plan, Project};
use ows_ui::{
    Named, Paints, When, Words,
    parts::{Pressed, column, icon_button, quiet, row, symbol},
};

use crate::{form::written, goal::Record, groups::fresh, plan::turns_back, sources::Item};

/// What of the plan belongs to one task.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Place {
    pub start: String,
    pub end: String,
    pub before: Vec<String>,
    pub marks: Vec<String>,
    /// A milestone that is made along with it.
    pub title: String,
    pub date: String,
}
impl Place {
    pub fn of(plan: &Plan, task: &str) -> Self {
        let planned = plan
            .baselines
            .iter()
            .flatten()
            .find(|one| one.task_id == task);
        let before = plan.dependencies.iter().filter(|link| link.after == task);
        let marks = plan
            .milestones
            .iter()
            .filter(|mark| mark.task_ids.iter().any(|id| id == task));
        Self {
            start: planned.map(|one| one.start.clone()).unwrap_or_default(),
            end: planned.map(|one| one.end.clone()).unwrap_or_default(),
            before: before.map(|link| link.before.clone()).collect(),
            marks: marks.map(|mark| mark.id.clone()).collect(),
            ..Self::default()
        }
    }
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
    /// Half a time or half a milestone is none. The days are written year first, so they compare as text.
    pub fn is_wrong(&self) -> bool {
        let half = self.start.is_empty() != self.end.is_empty();
        half || self.end < self.start || self.title.trim().is_empty() != self.date.is_empty()
    }
    pub fn put(&self, plan: &mut Plan, task: &str) {
        let mut planned = plan.baselines.take().unwrap_or_default();
        planned.retain(|one| one.task_id != task);
        if !self.start.is_empty() {
            planned.push(Baseline {
                task_id: task.into(),
                start: self.start.clone(),
                end: self.end.clone(),
            });
        }
        plan.baselines = Some(planned);
        plan.dependencies.retain(|link| link.after != task);
        plan.dependencies
            .extend(self.before.iter().map(|before| Dependency {
                before: before.clone(),
                after: task.into(),
            }));
        for mark in &mut plan.milestones {
            mark.task_ids.retain(|id| id != task);
            if self.marks.contains(&mark.id) {
                mark.task_ids.push(task.into());
            }
        }
        if !self.title.trim().is_empty() {
            plan.milestones.push(Milestone {
                id: fresh(),
                title: self.title.trim().into(),
                date: self.date.clone(),
                done: false,
                task_ids: vec![task.into()],
            });
        }
    }
}

pub struct Extras {
    task: String,
    plan: Plan,
    tasks: Vec<Item>,
    original: Place,
    value: Place,
    first: Entity<DatePickerState>,
    last: Entity<DatePickerState>,
    find: Entity<InputState>,
    title: Entity<InputState>,
    day: Entity<DatePickerState>,
    /// The parts that are unfolded: the plan, what comes before, the milestones.
    shown: [bool; 3],
    making: bool,
    /// The days the task itself is planned on, to be taken over.
    pub days: Option<(Date, Date)>,
    _heard: Vec<Subscription>,
}
impl Extras {
    pub fn new(
        goal: &Project,
        tasks: Vec<Item>,
        task: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let plan = goal.plan();
        let value = Place::of(&plan, task);
        let day = |text: &str, window: &mut Window, cx: &mut Context<Self>| {
            let value = text.parse::<Date>().ok();
            cx.new(|cx| {
                let mut state = DatePickerState::new(window, cx);
                state.set_date(Chosen::Single(value), window, cx);
                state
            })
        };
        let (first, last) = (day(&value.start, window, cx), day(&value.end, window, cx));
        let mark = day("", window, cx);
        let hint = cx.text("projects.plan.find");
        let find = cx.new(|cx| InputState::new(window, cx).placeholder(hint));
        let title = cx.new(|cx| InputState::new(window, cx));
        let heard = vec![
            cx.subscribe(&first, |this, _, _: &DatePickerEvent, cx| this.take(cx)),
            cx.subscribe(&last, |this, _, _: &DatePickerEvent, cx| this.take(cx)),
            cx.subscribe(&mark, |this, _, _: &DatePickerEvent, cx| this.take(cx)),
            cx.subscribe(&find, |_, _, _: &InputEvent, cx| cx.notify()),
            cx.subscribe(&title, |this, _, _: &InputEvent, cx| this.take(cx)),
        ];
        Self {
            task: task.into(),
            tasks: tasks.into_iter().filter(|one| one.id != task).collect(),
            plan,
            original: value.clone(),
            value,
            first,
            last,
            find,
            title,
            day: mark,
            shown: [false; 3],
            making: false,
            days: None,
            _heard: heard,
        }
    }
    pub fn value(&self) -> &Place {
        &self.value
    }
    pub fn is_changed(&self) -> bool {
        self.value != self.original
    }
    fn take(&mut self, cx: &mut Context<Self>) {
        let text = |state: &Entity<DatePickerState>, cx: &App| {
            state
                .read(cx)
                .date()
                .start()
                .map(|day| day.to_string())
                .unwrap_or_default()
        };
        self.value.start = text(&self.first, cx);
        self.value.end = text(&self.last, cx);
        self.value.title = self.title.read(cx).value().chars().take(240).collect();
        self.value.date = text(&self.day, cx);
        cx.notify();
    }
    fn plan_on(&mut self, first: Date, last: Date, window: &mut Window, cx: &mut Context<Self>) {
        for (state, day) in [(&self.first, first), (&self.last, last)] {
            state.update(cx, |state, cx| state.set_date(day, window, cx));
        }
        self.take(cx);
    }

    /// A thing that is chosen, with a cross that lets go of it.
    fn draw_taken(
        &self,
        name: String,
        title: String,
        let_go: impl Fn(&mut Self) + 'static,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let paint = cx.paint();
        row()
            .h(px(28.))
            .max_w(px(260.))
            .gap(px(4.))
            .pl(px(10.))
            .pr(px(4.))
            .rounded_full()
            .bg(paint.primary_container)
            .text_color(paint.on_primary_container)
            .child(div().min_w_0().truncate().child(title))
            .child(
                icon_button(
                    SharedString::from(name.clone()),
                    "close",
                    cx.text("projects.plan.remove"),
                )
                .xsmall()
                .on_click(cx.listener(move |this, _, _, cx| {
                    let_go(this);
                    cx.notify();
                }))
                .named(name),
            )
            .into_any_element()
    }
    fn draw_before(&self, cx: &mut Context<Self>) -> gpui::Div {
        let names: BTreeMap<_, _> = self
            .tasks
            .iter()
            .map(|task| (&task.id, &task.title))
            .collect();
        let taken = self.value.before.iter().map(|id| {
            let title = names.get(id).map_or_else(
                || cx.text("projects.team.restricted").to_string(),
                |title| (*title).clone(),
            );
            let gone = id.clone();
            let let_go = move |this: &mut Self| this.value.before.retain(|one| *one != gone);
            self.draw_taken(format!("not after {title}"), title, let_go, cx)
        });
        let taken = taken.collect::<Vec<_>>();
        let wanted = self.find.read(cx).value().trim().to_lowercase();
        let paint = cx.paint();
        let mut links = self.plan.dependencies.clone();
        links.retain(|link| link.after != self.task);
        let offered = self
            .tasks
            .iter()
            .filter(|task| !self.value.before.contains(&task.id))
            .filter(|task| task.title.to_lowercase().contains(&wanted))
            // A task that waits for this one cannot come before it.
            .filter(|task| !turns_back(&links, &task.id, &self.task))
            .take(20)
            .map(|task| {
                let (id, title) = (task.id.clone(), task.title.clone());
                row()
                    .id(SharedString::from(format!("after {id}")))
                    .relative()
                    .gap(px(6.))
                    .h(px(28.))
                    .px(px(6.))
                    .rounded(px(6.))
                    .pressed(paint.focus_ring)
                    .hover(|line| line.bg(paint.surface_hover))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.value.before.push(id.clone());
                        this.find
                            .update(cx, |find, cx| find.set_value("", window, cx));
                        cx.notify();
                    }))
                    .child(symbol("add").size(px(14.)))
                    .child(div().min_w_0().truncate().child(title.clone()))
                    .named(format!("after {title}"))
                    .into_any_element()
            })
            .collect::<Vec<_>>();
        let none = offered.is_empty().then(|| {
            let words = if self.tasks.is_empty() {
                "projects.plan.need"
            } else {
                "projects.plan.noResults"
            };
            quiet(cx.text(words), cx)
        });
        let find = div()
            .relative()
            .child(Input::new(&self.find).small())
            .named("find-before");
        column()
            .gap(px(8.))
            .child(row().flex_wrap().gap(px(6.)).children(taken))
            .children((!self.tasks.is_empty()).then_some(find))
            .child(
                column()
                    .id("offered before")
                    .max_h(px(140.))
                    .overflow_y_scroll()
                    .children(offered),
            )
            .children(none)
    }
    fn draw_marks(&self, cx: &mut Context<Self>) -> gpui::Div {
        let marks = self.plan.milestones.iter().map(|mark| {
            let on = self.value.marks.contains(&mark.id);
            let id = mark.id.clone();
            let day = mark.date.parse::<Date>();
            let day = day.map_or_else(|_| mark.date.clone(), |day| cx.clock().date_of(day));
            Button::new(SharedString::from(format!("mark {}", mark.id)))
                .small()
                .selected(on)
                .icon(symbol(if on { "check" } else { "flag" }).size(px(14.)))
                .label(format!("{} \u{b7} {day}", mark.title))
                .on_click(cx.listener(move |this, _, _, cx| {
                    if on {
                        this.value.marks.retain(|one| *one != id);
                    } else {
                        this.value.marks.push(id.clone());
                    }
                    cx.notify();
                }))
                .named(format!("mark {}", mark.title))
        });
        let marks = marks.collect::<Vec<_>>();
        let make = Button::new("new-mark")
            .ghost()
            .small()
            .icon(symbol(if self.making { "close" } else { "add" }).size(px(14.)))
            .label(cx.text("projects.plan.createMark"))
            .on_click(cx.listener(|this, _, window, cx| {
                this.making = !this.making;
                if !this.making {
                    this.title
                        .update(cx, |title, cx| title.set_value("", window, cx));
                    this.day.update(cx, |day, cx| {
                        day.set_date(Chosen::Single(None), window, cx);
                    });
                    this.take(cx);
                }
                cx.notify();
            }))
            .named("new-mark");
        let new = self.making.then(|| {
            row()
                .items_end()
                .gap(px(8.))
                .child(
                    column()
                        .flex_1()
                        .gap(px(4.))
                        .child(quiet(cx.text("projects.plan.name"), cx))
                        .child(written(&self.title, "mark-title", false, cx)),
                )
                .child(
                    column()
                        .gap(px(4.))
                        .child(quiet(cx.text("projects.plan.date"), cx))
                        .child(
                            div()
                                .relative()
                                .w(px(170.))
                                .child(DatePicker::new(&self.day))
                                .named("mark-day"),
                        ),
                )
        });
        column()
            .gap(px(8.))
            .child(row().flex_wrap().gap(px(6.)).children(marks).child(make))
            .children(new)
    }
    fn draw_plan(&self, cx: &mut Context<Self>) -> gpui::Div {
        let copy = self
            .days
            .filter(|_| self.value.start.is_empty() && self.value.end.is_empty());
        let copy = copy.map(|(first, last)| {
            Button::new("copy-days")
                .ghost()
                .small()
                .label(cx.text("projects.plan.copy"))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.plan_on(first, last, window, cx);
                }))
                .named("copy-days")
        });
        let day = |state: &Entity<DatePickerState>, name: &'static str, label: &str, cx: &App| {
            column().gap(px(4.)).child(quiet(cx.text(label), cx)).child(
                div()
                    .relative()
                    .w(px(180.))
                    .child(DatePicker::new(state).cleanable(true))
                    .named(name),
            )
        };
        column()
            .gap(px(8.))
            .child(
                row()
                    .justify_between()
                    .child(quiet(cx.text("projects.plan.onlyGantt"), cx))
                    .children(copy),
            )
            .child(
                row()
                    .gap(px(12.))
                    .child(day(
                        &self.first,
                        "plan-first",
                        "projects.plan.baseStart",
                        cx,
                    ))
                    .child(day(&self.last, "plan-last", "projects.plan.baseEnd", cx)),
            )
    }
}
impl Render for Extras {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let filled = [
            !self.value.start.is_empty(),
            !self.value.before.is_empty(),
            !self.value.marks.is_empty() || !self.value.title.is_empty(),
        ];
        let parts = [
            ("extra-plan", "projects.plan.baseline"),
            ("extra-before", "projects.plan.depends"),
            ("extra-marks", "projects.plan.mark"),
        ];
        let toggles = parts.iter().enumerate().map(|(at, (name, label))| {
            Button::new(*name)
                .small()
                .selected(self.shown[at])
                .icon(symbol(if filled[at] { "check" } else { "add" }).size(px(14.)))
                .label(cx.text(label))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.shown[at] = !this.shown[at];
                    cx.notify();
                }))
                .named(*name)
        });
        let toggles = toggles.collect::<Vec<_>>();
        let part = |at: usize, body: gpui::Div, cx: &App| {
            column()
                .gap(px(8.))
                .p(px(12.))
                .rounded(px(8.))
                .bg(paint.surface_container)
                .child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .child(cx.text(match at {
                            0 => "projects.plan.baseline",
                            1 => "projects.plan.before",
                            _ => "projects.plan.chooseMark",
                        })),
                )
                .child(body)
        };
        let plan = self.shown[0].then(|| self.draw_plan(cx));
        let before = self.shown[1].then(|| self.draw_before(cx));
        let marks = self.shown[2].then(|| self.draw_marks(cx));
        let wrong = self.value.is_wrong().then(|| {
            div()
                .text_color(paint.error)
                .child(cx.text("projects.plan.incomplete"))
        });
        column()
            .gap(px(10.))
            .child(row().gap(px(8.)).children(toggles))
            .children(plan.map(|body| part(0, body, cx)))
            .children(before.map(|body| part(1, body, cx)))
            .children(marks.map(|body| part(2, body, cx)))
            .children(wrong)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_task_finds_its_place_in_the_plan_again() {
        let mut plan = Plan {
            milestones: vec![Milestone {
                id: "m".into(),
                title: "Launch".into(),
                date: "2026-04-01".into(),
                ..Milestone::default()
            }],
            ..Plan::default()
        };
        let place = Place {
            start: "2026-03-02".into(),
            end: "2026-03-04".into(),
            before: vec!["a".into()],
            marks: vec!["m".into()],
            ..Place::default()
        };
        place.put(&mut plan, "b");
        assert_eq!(Place::of(&plan, "b"), place);
        assert!(Place::of(&plan, "a").is_empty());
        Place::default().put(&mut plan, "b");
        assert!(Place::of(&plan, "b").is_empty());
        assert_eq!(plan.milestones.len(), 1);
    }

    #[test]
    fn half_an_answer_is_wrong() {
        let place = |start: &str, end: &str, title: &str, date: &str| Place {
            start: start.into(),
            end: end.into(),
            title: title.into(),
            date: date.into(),
            ..Place::default()
        };
        assert!(place("2026-03-02", "", "", "").is_wrong());
        assert!(place("2026-03-02", "2026-03-01", "", "").is_wrong());
        assert!(place("", "", "Launch", "").is_wrong());
        assert!(!place("2026-03-02", "2026-03-02", "", "").is_wrong());
    }
}
