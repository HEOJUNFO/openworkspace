//! The first section of a project: its briefing, the plan, what comes next, how the tasks and requests stand, the
//! next weeks, the files, the chat, and the records of it.

use gpui::{
    AnyElement, App, AppContext, Context, Div, Entity, FontWeight, IntoElement, Render,
    SharedString, Subscription, Window, div, prelude::*, px,
};
use gpui_component::{
    Selectable, Sizable,
    button::{Button, ButtonVariants},
};
use ows_api::projects::{self as api, project_get::Project, project_report_list::Report};
use ows_ui::{
    Calls, Loaded, Named, Paints, Route, When, Words, open, open_link,
    parts::{Pressed, card, column, failed, quiet, row, symbol, waiting_rows},
    people::person,
};

use crate::{
    bits::{head, leads, line, plain_chip, request_chip, small},
    brief::Brief,
    checks::Checks,
    dashboard::change,
    facts::{open_tasks, requests},
    goal::{Goal, Record, Request, name_of, role_text},
    materials::Materials,
    plan,
    reminders::Reminders,
    report,
    sources::{Item, Kind, dated, ms},
    talk::Talk,
};

const DAY: i64 = 86_400_000;

/// The tasks by how they stand, in the order of the band under them.
#[derive(Clone, Copy, Debug, PartialEq)]
enum State {
    Done,
    Pending,
    Late,
}
const STATES: [(State, &str); 3] = [
    (State::Done, "done"),
    (State::Pending, "pending"),
    (State::Late, "late"),
];
fn state_of(task: &Item, now: i64) -> State {
    if task.done() {
        State::Done
    } else if task.due.is_some_and(|due| due < now) {
        State::Late
    } else {
        State::Pending
    }
}

pub struct Overview {
    goal: Entity<Goal>,
    brief: Entity<Brief>,
    checks: Entity<Checks>,
    materials: Entity<Materials>,
    reminders: Entity<Reminders>,
    talk: Entity<Talk>,
    reports: Loaded<Vec<Report>>,
    /// Which tasks are listed under the counts.
    state: Option<State>,
    records: bool,
    _heard: [Subscription; 3],
}
impl Overview {
    pub fn new(goal: Entity<Goal>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let reminders = cx.new(|cx| Reminders::new(goal.clone(), cx));
        let heard = [
            cx.observe(&goal, |_, _, cx| cx.notify()),
            cx.observe(&reminders, |_, _, cx| cx.notify()),
            cx.follow(&["projects."], |this, cx| this.read(cx)),
        ];
        let mut overview = Self {
            brief: cx.new(|cx| Brief::new(goal.clone(), cx)),
            checks: cx.new(|cx| Checks::new(goal.clone(), cx)),
            materials: cx.new(|cx| Materials::new(goal.clone(), cx)),
            talk: cx.new(|cx| Talk::new(goal.clone(), window, cx)),
            reminders,
            goal,
            reports: Loaded::Waiting,
            state: None,
            records: false,
            _heard: heard,
        };
        overview.read(cx);
        overview
    }
    fn read(&mut self, cx: &mut Context<Self>) {
        let input = api::ProjectReportListInput {
            project_id: self.goal.read(cx).id.clone(),
        };
        cx.call::<api::ProjectReportList>(input, |this, answer, _| {
            this.reports.take(answer.map(|answer| answer.reports));
        });
    }

    /// The one thing to do now: a request that came back, the next task, or a request that waits.
    fn draw_next(&self, goal: &Project, tasks: &[Item], asked: &[&Request], cx: &App) -> Div {
        let paint = cx.paint();
        let now = cx.clock().now().timestamp().as_millisecond();
        let back = asked.iter().find(|one| one.status == "returned");
        let open_ones = open_tasks(tasks);
        let waits = asked.iter().find(|one| one.status == "pending");
        let request = back.or(if open_ones.is_empty() { waits } else { None });
        let next = if let Some(request) = request {
            let status = cx.text(&format!("projects.approval.state.{}", request.status));
            let who = (request.requester_id.clone(), request.requester_name.clone());
            let to = Route::of(["approvals", request.id.as_str()]);
            Some((
                request.title.clone(),
                status,
                back.is_some(),
                Some(who),
                Some(to),
                None,
            ))
        } else {
            open_ones.first().map(|task| {
                let late = task.due.is_some_and(|due| due < now);
                let status = match task.due {
                    None => cx.text("projects.summary.openTask"),
                    Some(due) if late => format!(
                        "{} \u{b7} {}",
                        cx.text("projects.summary.overdue"),
                        cx.short(due)
                    )
                    .into(),
                    Some(due) => cx.short(due),
                };
                let who = task
                    .assignee
                    .as_ref()
                    .map(|one| (one.id.clone(), one.name.clone()));
                (
                    task.title.clone(),
                    status,
                    late,
                    who,
                    task.route.clone(),
                    task.notes.clone(),
                )
            })
        };
        let body = match next {
            Some((title, status, urgent, who, to, notes)) => {
                let face = who.map(|(id, name)| {
                    row()
                        .gap(px(6.))
                        .child(person(&id, name.clone(), None, 22., cx))
                        .child(small(name, false, cx))
                });
                let notes = notes
                    .filter(|notes| !notes.trim().is_empty())
                    .map(|notes| div().line_clamp(2).child(quiet(notes, cx)));
                column()
                    .id("next-up")
                    .relative()
                    .gap(px(6.))
                    .pressed(paint.focus_ring)
                    .on_click(move |_, window, cx| {
                        if let Some(to) = &to {
                            open(to.clone(), window, cx);
                        }
                    })
                    .child(
                        row()
                            .justify_between()
                            .gap(px(8.))
                            .child(small(cx.text("projects.summary.next"), false, cx))
                            .child(small(status, urgent, cx)),
                    )
                    .child(
                        div()
                            .text_size(px(16.))
                            .font_weight(FontWeight::BOLD)
                            .child(title),
                    )
                    .children(notes)
                    .children(face)
                    .named("next-up")
                    .into_any_element()
            }
            None => column()
                .gap(px(6.))
                .child(small(cx.text("projects.summary.next"), false, cx))
                .child(quiet(cx.text("projects.summary.noAction"), cx))
                .into_any_element(),
        };
        let schedule = if goal.editable() && tasks.is_empty() {
            "projects.summary.start"
        } else {
            "projects.summary.allTasks"
        };
        card(cx)
            .p(px(16.))
            .gap(px(12.))
            .border_color(paint.primary)
            .child(body)
            .child(
                row()
                    .flex_wrap()
                    .gap(px(6.))
                    .child(leads(&goal.id, "progress", schedule, cx))
                    .child(leads(
                        &goal.id,
                        "communication",
                        "projects.summary.activity",
                        cx,
                    )),
            )
    }

    fn draw_tasks(&self, goal: &Project, tasks: &[Item], cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let now = cx.clock().now().timestamp().as_millisecond();
        let color = |state: State| match state {
            State::Done => paint.success,
            State::Pending => paint.primary,
            State::Late => paint.error,
        };
        let of = |state: State| {
            tasks
                .iter()
                .filter(move |task| state_of(task, now) == state)
        };
        let counts = STATES.map(|(state, name)| {
            let count = of(state).count();
            let on = self.state == Some(state);
            column()
                .id(name)
                .relative()
                .flex_1()
                .px(px(10.))
                .py(px(8.))
                .rounded(px(8.))
                .border_1()
                .border_color(if on {
                    paint.primary
                } else {
                    paint.outline_variant
                })
                .when(on, |one| {
                    one.bg(paint.primary_container)
                        .text_color(paint.on_primary_container)
                })
                .when(count > 0 || on, |one| {
                    one.pressed(paint.focus_ring)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.state = Some(state).filter(|state| this.state != Some(*state));
                            cx.notify();
                        }))
                })
                .child(
                    div()
                        .text_size(px(20.))
                        .font_weight(FontWeight::BOLD)
                        .child(count.to_string()),
                )
                .child(
                    row()
                        .gap(px(6.))
                        .child(div().size(px(8.)).rounded_full().bg(color(state)))
                        .child(cx.text(&format!("projects.summary.{name}"))),
                )
                .named(format!("tasks {name}"))
        });
        let band = (!tasks.is_empty()).then(|| {
            let parts = STATES.map(|(state, _)| {
                let share = of(state).count() as f32 / tasks.len() as f32;
                div().h_full().w(gpui::relative(share)).bg(color(state))
            });
            row()
                .h(px(6.))
                .rounded_full()
                .overflow_hidden()
                .children(parts)
        });
        let left = tasks.iter().filter(|task| !task.done()).count();
        let words = (!tasks.is_empty()).then(|| {
            let words = cx.text_with("projects.summary.taskCount", &[("count", left.into())]);
            small(words, false, cx)
        });
        let listed = self.state.map(|state| {
            let lines = of(state).map(|task| {
                let late = state == State::Late;
                let due = task
                    .due
                    .map(|due| small(cx.short(due), late, cx).into_any_element());
                let face = task
                    .assignee
                    .as_ref()
                    .map(|one| small(one.name.clone(), false, cx).into_any_element());
                line(
                    format!("task {}", task.title),
                    symbol("checklist").size(px(16.)),
                    task.title.clone(),
                    face,
                    due,
                    task.route.clone(),
                    cx,
                )
            });
            column().children(lines.collect::<Vec<_>>())
        });
        card(cx)
            .p(px(16.))
            .gap(px(12.))
            .child(head(
                cx.text("projects.summary.tasks"),
                leads(&goal.id, "progress", "projects.summary.manage", cx),
            ))
            .child(row().gap(px(8.)).children(counts))
            .children(band)
            .children(words)
            .children(listed)
    }

    fn draw_requests(&self, goal: &Project, asked: &[&Request], cx: &App) -> Option<Div> {
        let known = self.goal.read(cx).asked.ready()?;
        if known.is_empty() {
            return None;
        }
        let of = |status: &str| asked.iter().filter(|one| one.status == status).count();
        let words = if asked.is_empty() {
            cx.text("projects.panel.unavailable").to_string()
        } else {
            let approved = cx.text_with(
                "projects.summary.approvalCount",
                &[("count", of("approved").into())],
            );
            let waits = cx.text("projects.summary.approvals");
            format!("{waits} \u{b7} {} \u{b7} {approved}", of("pending"))
        };
        let lines = asked.iter().take(4).map(|one| {
            let who = format!("{} \u{b7} {}", one.requester_name, cx.short(one.updated_at));
            line(
                format!("request {}", one.title),
                person(&one.requester_id, one.requester_name.clone(), None, 24., cx),
                one.title.clone(),
                Some(small(who, false, cx).into_any_element()),
                Some(request_chip(&one.status, cx).into_any_element()),
                Some(Route::of(["approvals", one.id.as_str()])),
                cx,
            )
        });
        Some(
            card(cx)
                .p(px(16.))
                .gap(px(8.))
                .child(head(
                    cx.text("projects.summary.approvalProgress"),
                    leads(&goal.id, "approvals", "projects.summary.openApprovals", cx),
                ))
                .child(small(words, false, cx))
                .children(lines.collect::<Vec<_>>()),
        )
    }

    fn draw_weeks(&self, goal: &Project, cx: &App) -> Option<Div> {
        let due = self.reminders.read(cx).due();
        let events = self.coming(cx);
        if due.is_empty() && events.is_empty() {
            return None;
        }
        let reminders = due.iter().take(2).map(|watch| {
            line(
                format!("due {}", watch.condition_summary),
                symbol("schedule").size(px(18.)),
                watch.condition_summary.clone(),
                None,
                Some(small(cx.text("projects.summary.reminder"), true, cx).into_any_element()),
                None,
                cx,
            )
        });
        let lines = events.iter().take(3).map(|event| {
            let at = event.start.unwrap_or_default();
            let when = if event.all_day {
                cx.clock().date(at)
            } else {
                cx.long(at).to_string()
            };
            line(
                format!("event {}", event.title),
                symbol(event.kind.icon()).size(px(18.)),
                event.title.clone(),
                Some(small(when, false, cx).into_any_element()),
                None,
                event.route.clone(),
                cx,
            )
        });
        let booked = events
            .iter()
            .filter(|event| !event.booked.is_empty())
            .count();
        let words = cx.text_with("projects.summary.booked", &[("count", booked.into())]);
        Some(
            card(cx)
                .p(px(16.))
                .gap(px(8.))
                .child(head(
                    cx.text("projects.summary.schedule"),
                    leads(&goal.id, "progress", "projects.summary.manageSchedule", cx),
                ))
                .children((!events.is_empty()).then(|| small(words, false, cx)))
                .children(reminders.collect::<Vec<_>>())
                .children(lines.collect::<Vec<_>>()),
        )
    }
    /// What the calendars hold in the next thirty days.
    fn coming(&self, cx: &App) -> Vec<Item> {
        let now = cx.clock().now().timestamp().as_millisecond();
        let mut all = dated(&self.goal.read(cx).all());
        all.retain(|item| {
            let start = item.start.unwrap_or_default();
            item.kind != Kind::Task && item.end.unwrap_or(start) >= now && start < now + 30 * DAY
        });
        all.sort_by_key(|item| item.start);
        all
    }

    fn draw_reports(&self, goal: &Project, cx: &mut Context<Self>) -> Div {
        let add = goal.editable().then(|| {
            Button::new("new-report")
                .outline()
                .small()
                .icon(symbol("add").size(px(16.)))
                .label(cx.text("projects.workspace.generateReportShort"))
                .on_click(cx.listener(|this, _, window, cx| report::open(&this.goal, window, cx)))
                .named("new-report")
        });
        let count = self.reports.ready().map_or(0, Vec::len);
        let title = cx.text_with(
            "projects.workspace.briefingsRailHeading",
            &[("count", count.into())],
        );
        let body = match &self.reports {
            Loaded::Waiting => waiting_rows(1),
            Loaded::Failed(error) => failed(error, cx.listener(|this, _, _, cx| this.read(cx)), cx),
            Loaded::Ready(all) => column().children(
                all.iter()
                    .map(|one| draw_report(one, cx))
                    .collect::<Vec<_>>(),
            ),
        };
        card(cx)
            .p(px(16.))
            .gap(px(8.))
            .child(head(title, row().children(add)))
            .child(body)
    }

    fn draw_records(&self, goal: &Project, cx: &mut Context<Self>) -> Div {
        let toggle = Button::new("records")
            .ghost()
            .icon(
                symbol(if self.records {
                    "keyboard_arrow_down"
                } else {
                    "chevron_right"
                })
                .size(px(18.)),
            )
            .label(cx.text("projects.summary.records"))
            .selected(self.records)
            .on_click(cx.listener(|this, _, _, cx| {
                this.records = !this.records;
                cx.notify();
            }))
            .named("records");
        let whole = column().gap(px(12.)).child(row().child(toggle));
        if !self.records {
            return whole;
        }
        let checks = (goal.open_findings_count == 0).then(|| self.checks.clone());
        let owner = goal
            .participants
            .iter()
            .filter(|one| one.user_id == goal.owner_id);
        let others = goal
            .participants
            .iter()
            .filter(|one| one.user_id != goal.owner_id);
        let people = owner.chain(others).take(4).map(|one| {
            let name = name_of(one);
            let mut words = role_text(&one.role, cx).to_string();
            if let Some(duty) = one.responsibility.as_ref().filter(|duty| !duty.is_empty()) {
                words.push_str(&format!(" \u{b7} {duty}"));
            }
            line(
                format!("member {name}"),
                person(&one.user_id, name.clone(), None, 24., cx),
                name,
                Some(small(words, false, cx).into_any_element()),
                None,
                None,
                cx,
            )
        });
        let title = format!(
            "{} \u{b7} {}",
            cx.text("projects.summary.people"),
            goal.participants.len()
        );
        let people = card(cx)
            .p(px(16.))
            .gap(px(4.))
            .child(head(
                title,
                leads(&goal.id, "people", "projects.summary.roles", cx),
            ))
            .children(people.collect::<Vec<_>>());
        let rows = self.goal.read(cx).all();
        let past = rows.iter().filter(|row| row.kind == Kind::Reference);
        let past = past.filter_map(|row| row.item.as_ref()).map(|item| {
            line(
                format!("past {}", item.title),
                symbol("folder_special").size(px(18.)),
                item.title.clone(),
                None,
                None,
                item.route.clone(),
                cx,
            )
        });
        let past = past.collect::<Vec<_>>();
        let past = (!past.is_empty()).then(|| {
            card(cx)
                .p(px(16.))
                .gap(px(4.))
                .child(head(cx.text("projects.nav.reference"), div()))
                .children(past)
        });
        whole
            .children(checks)
            .children(self.draw_changes(goal, cx))
            .child(people)
            .children(past)
    }
    /// What was linked last, and by whom.
    fn draw_changes(&self, goal: &Project, cx: &App) -> Option<Div> {
        let shown = self.goal.read(cx);
        let (rows, files) = (
            shown.all(),
            shown.files.ready().cloned().unwrap_or_default(),
        );
        let mut all = goal.bindings.iter().filter_map(|binding| {
            let item = rows.iter().find(|row| row.binding.id == binding.id);
            let title = item
                .and_then(|row| row.item.as_ref().map(|item| item.title.clone()))
                .or_else(|| {
                    files
                        .get(&binding.resource.id)
                        .map(|file| file.name.clone())
                })?;
            Some((title, binding, ms(&binding.added_at)?))
        });
        let mut all = all.by_ref().collect::<Vec<_>>();
        all.sort_by_key(|one| std::cmp::Reverse(one.2));
        let lines = all.iter().take(3).map(|(title, binding, at)| {
            let who = goal.person(&binding.added_by).map(name_of);
            let who = who.unwrap_or_else(|| cx.text("projects.summary.member").to_string());
            let words = cx.text_with(
                "projects.summary.linked",
                &[
                    ("name", who.clone().into()),
                    ("title", title.clone().into()),
                ],
            );
            line(
                format!("change {title}"),
                person(&binding.added_by, who, None, 24., cx),
                words,
                None,
                Some(small(cx.short(*at), false, cx).into_any_element()),
                None,
                cx,
            )
        });
        let lines = lines.collect::<Vec<_>>();
        (!lines.is_empty()).then(|| {
            card(cx)
                .p(px(16.))
                .gap(px(4.))
                .child(head(cx.text("projects.summary.recent"), div()))
                .children(lines)
        })
    }
}

/// A report as a line that opens it.
pub fn draw_report(report: &Report, cx: &App) -> AnyElement {
    let sources = cx.text_with(
        "projects.workspace.evidenceRefsCount",
        &[("count", report.evidence_refs.len().into())],
    );
    let when = ms(&report.created_at)
        .map(|at| cx.short(at))
        .unwrap_or_default();
    let format = cx.text(&format!(
        "projects.workspace.reportFormat.{}",
        report.format
    ));
    let link = report.href.clone();
    div()
        .id(SharedString::from(format!("open report {}", report.id)))
        .pressed(cx.paint().focus_ring)
        .on_click(move |_, window, cx| open_link(&link, window, cx))
        .child(line(
            format!("report {}", report.title),
            symbol(report::format_icon(&report.format)).size(px(18.)),
            report.title.clone(),
            Some(small(format!("{sources} \u{b7} {when}"), false, cx).into_any_element()),
            Some(plain_chip(format, cx).into_any_element()),
            None,
            cx,
        ))
        .into_any_element()
}

impl Render for Overview {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let shown = self.goal.read(cx);
        let Some(goal) = shown.ready() else {
            return column();
        };
        let tasks = shown.tasks(cx);
        let asked = shown.asked.ready().cloned().unwrap_or_default();
        let asked = requests(&asked);
        let hidden = shown.all().iter().any(|row| row.item.is_none())
            || shown
                .asked
                .ready()
                .is_some_and(|all| all.iter().any(|one| one.request.is_none()));
        let hidden = hidden.then(|| quiet(cx.text("projects.summary.unavailable"), cx));
        let edit = goal.manages() && goal.active() && goal.plan().objective.is_none();
        let edit = edit.then(|| {
            let entity = self.goal.clone();
            Button::new("write-objective")
                .outline()
                .small()
                .label(cx.text("projects.edit"))
                .on_click(move |_, window, cx| change(&entity, window, cx))
        });
        let checks = (goal.open_findings_count > 0).then(|| self.checks.clone());
        let left = column()
            .flex_1()
            .min_w(px(360.))
            .gap(px(16.))
            .children(checks)
            .child(self.draw_next(&goal, &tasks, &asked, cx))
            .child(self.draw_tasks(&goal, &tasks, cx))
            .children(self.draw_requests(&goal, &asked, cx))
            .children(self.draw_weeks(&goal, cx))
            .child(self.materials.clone())
            .child(self.draw_records(&goal, cx));
        let right = column()
            .w(px(330.))
            .flex_none()
            .gap(px(16.))
            .child(self.talk.clone())
            .child(self.draw_reports(&goal, cx))
            .child(self.reminders.clone());
        column()
            .gap(px(16.))
            .child(self.brief.clone())
            .children(hidden)
            .children(plan::summary(&goal, &tasks, edit, cx))
            .child(row().items_start().gap(px(16.)).child(left).child(right))
    }
}
