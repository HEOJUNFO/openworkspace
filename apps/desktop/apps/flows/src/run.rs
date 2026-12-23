//! A run on its flowchart: each card with how its step went, and beside it what went in and out, what failed and why,
//! and what the person can do about it. What went in and out is shown only to the one the run ran as.

use crate::{
    chart::{Act, Chart, Face, State},
    draw::{code, state},
    flow::{Flow, Plain, ended},
    model::tree::{Kind, Node, STARTER, read, walk},
    words,
};
use gpui::{
    AnyElement, App, AppContext, Context, Div, Entity, EventEmitter, FontWeight, IntoElement,
    Render, SharedString, Subscription, Task, Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable,
    button::{Button, ButtonVariants},
};
use ows_api::automation::{
    DecisionAnswer, DecisionAnswerInput, FlowGet, RunCancel, RunCancelInput, RunGet, RunGetInput,
    RunResume, RunResumeInput,
    run_get::{Awaiting, Error, Run, Step},
};
use ows_ui::{
    Answer, Calls, Loaded, Named, Paints, Route, When, Words, Workspace, open,
    parts::{
        column, failed, heading, icon_button, main_head, quiet, row, symbol, toast_problem, waiting,
    },
};
use serde_json::{Value, json};
use std::{collections::HashMap, time::Duration};

/// How each step of a run went, by its place in the definition the run used.
pub fn faces(run: &Run, nodes: &[Node], cx: &App) -> HashMap<String, Face> {
    let over = ended(&run.state);
    let state = |kind: &str| State {
        label: cx.text(&format!("flows.state.{kind}")),
        kind: kind.to_owned(),
    };
    let mut faces: HashMap<String, Face> = walk(nodes)
        .into_iter()
        .map(|node| {
            let recorded = node.recorded();
            let steps = run.steps.iter().filter(|step| step.pointer == recorded);
            // A loop runs a step for each item: the one that failed says more than the last.
            let steps: Vec<_> = steps.collect();
            let failed = steps.iter().find(|step| step.state == "failed");
            let last = failed.or(steps.last());
            let face = Face {
                line: last
                    .map(|step| took(step, node, cx))
                    .unwrap_or_default()
                    .into(),
                state: match last {
                    Some(step) => Some(state(kind_of(step))),
                    None => over.then(|| state("skipped")),
                },
                problem: None,
            };
            (node.pointer.clone(), face)
        })
        .collect();
    faces.insert(
        STARTER.to_owned(),
        Face {
            line: started(run, cx),
            ..Face::default()
        },
    );
    faces
}
fn kind_of(step: &Step) -> &str {
    match step.state.as_str() {
        "done" if step.preview == Some(true) => "preview",
        "waiting" if step.confirm == Some(true) => "confirm",
        state => state,
    }
}
fn started(run: &Run, cx: &App) -> SharedString {
    if run.event.is_some() {
        return cx.text("flows.run.startedByEvent");
    }
    let name = run.actor.as_ref().map(|actor| actor.name.clone());
    cx.text_with(
        "flows.run.startedByPerson",
        &[("name", name.unwrap_or_default().into())],
    )
}
fn took(step: &Step, node: &Node, cx: &App) -> String {
    let mut said = vec![
        cx.text_with("flows.run.attempt", &[("count", step.attempt.into())])
            .to_string(),
    ];
    if let Some(ms) = step.duration_ms {
        let ms = ows_ui::texts::grouped(ms.round() as i64);
        said.push(cx.text_with("flows.run.took", &[("ms", ms.into())]).into());
    }
    if let Some(path) = &step.path {
        let known = match &node.kind {
            Kind::Branch(_, paths) => paths.iter().find(|known| known.case == *path),
            _ => None,
        };
        let name = known.map_or(path.clone(), |known| known.label.clone());
        said.push(
            cx.text_with("flows.run.path", &[("name", name.into())])
                .into(),
        );
    }
    said.join(" \u{b7} ")
}
pub fn failure(error: &Error, cx: &App) -> SharedString {
    if error.code == "forbidden" && cx.language() != ows_ui::Language::English {
        return cx.text("flows.run.forbidden");
    }
    error.message.clone().into()
}

/// A run that is read again until it has ended, and the step of it that is looked at.
pub struct Watched {
    id: String,
    pub run: Loaded<Run>,
    pub nodes: Vec<Node>,
    pub selected: Option<String>,
    busy: bool,
    again: Option<Task<()>>,
    _changed: Subscription,
}
/// The run is another one than it was.
pub struct Moved;
impl EventEmitter<Moved> for Watched {}

impl Watched {
    pub fn new(id: &str, cx: &mut Context<Self>) -> Self {
        let changed = cx.follow(&["automation."], Self::read);
        let mut this = Self {
            id: id.to_owned(),
            run: Loaded::Waiting,
            nodes: vec![],
            selected: None,
            busy: false,
            again: None,
            _changed: changed,
        };
        this.read(cx);
        this
    }
    pub fn read(&mut self, cx: &mut Context<Self>) {
        let input = RunGetInput {
            id: self.id.clone(),
        };
        let name = self.id.clone();
        cx.read::<RunGet>(&name, input, |this, answer, cx| {
            this.run.take(answer);
            let pause = this
                .run
                .ready()
                .filter(|run| !ended(&run.state))
                .map(|run| if run.state == "waiting" { 3000 } else { 900 });
            this.again = pause.map(|pause| {
                cx.spawn(async move |this, cx| {
                    cx.background_executor()
                        .timer(Duration::from_millis(pause))
                        .await;
                    this.update(cx, Self::read).ok();
                })
            });
            cx.emit(Moved);
            cx.notify();
        });
    }
    /// The step to look at first: the one that failed or waits for the person.
    pub fn wanted(&self) -> Option<String> {
        let run = self.run.ready()?;
        let waits = |step: &&Step| {
            step.state == "failed"
                || step.state == "waiting"
                    && (step.confirm == Some(true)
                        || step.waiting.is_some()
                        || step.awaiting.is_some())
        };
        let step = run.steps.iter().find(waits)?;
        let nodes = walk(&self.nodes);
        let node = nodes.iter().find(|node| node.recorded() == step.pointer);
        node.map(|node| node.pointer.clone())
    }
    pub fn is_mine(&self, cx: &App) -> bool {
        let actor = self.run.ready().and_then(|run| run.actor.as_ref());
        actor.is_some_and(|actor| actor.id == Workspace::of(cx).me.user.id)
    }

    fn did<T>(&mut self, answer: Answer<T>, window: &mut Window, cx: &mut Context<Self>) {
        self.busy = false;
        if let Err(error) = answer {
            toast_problem(&error, window, cx);
        }
        self.read(cx);
        cx.notify();
    }
    fn resume(
        &mut self,
        confirmed: Option<Vec<String>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.busy = true;
        cx.notify();
        let input = RunResumeInput {
            id: self.id.clone(),
            confirmed_tasks: confirmed,
        };
        cx.call_in::<RunResume>(window, input, Self::did);
    }
    fn cancel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.busy = true;
        cx.notify();
        let input = RunCancelInput {
            id: self.id.clone(),
        };
        cx.call_in::<RunCancel>(window, input, Self::did);
    }
    fn answer(&mut self, id: String, approved: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.busy = true;
        cx.notify();
        let input = DecisionAnswerInput {
            id,
            approved,
            note: None,
        };
        cx.call_in::<DecisionAnswer>(window, input, Self::did);
    }

    /// How the whole run stands, in a line.
    pub fn summary(&self, flow: Option<&Flow>, cx: &mut Context<Self>) -> Option<Div> {
        let run = self.run.ready()?;
        let clock = cx.clock();
        let may = self.is_mine(cx) || flow.is_some_and(|flow| flow.can_edit == Some(true));
        let mode = if run.mode == "test" {
            "flows.run.test"
        } else {
            "flows.run.live"
        };
        let mut said = vec![cx.text(mode).to_string(), clock.long(run.at as i64)];
        if let Some(actor) = &run.actor {
            said.push(
                cx.text_with("flows.run.as", &[("name", (&actor.name).into())])
                    .into(),
            );
        }
        if let Some(flow) = flow {
            said.push(if Some(run.revision) == flow.active_revision {
                cx.text("flows.run.activeRevision").into()
            } else {
                let when = clock.long(run.revision);
                cx.text_with("flows.run.revision", &[("when", when.into())])
                    .into()
            });
        }
        let error = run.error.as_ref().map(|error| failure(error, cx));
        let error = error.or_else(|| {
            run.reason
                .clone()
                .filter(|_| run.state == "waiting")
                .map(Into::into)
        });
        Some(
            row()
                .flex_wrap()
                .gap(px(10.))
                .child(
                    state(&run.state, cx)
                        .relative()
                        .named(format!("state {}", run.state)),
                )
                .child(quiet(said.join(" \u{b7} "), cx))
                .children(error.map(|error| div().min_w_0().child(error)))
                .when(may && !ended(&run.state), |line| {
                    line.child(
                        Button::new("cancel-run")
                            .outline()
                            .icon(symbol("close"))
                            .disabled(self.busy)
                            .label(cx.text("flows.run.cancel"))
                            .on_click(cx.listener(|this, _, window, cx| this.cancel(window, cx)))
                            .named("cancel-run"),
                    )
                }),
        )
    }

    /// The step that is looked at: once, or for each item of its loop.
    pub fn detail(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(run) = self.run.ready() else {
            return div().into_any_element();
        };
        let Some(selected) = &self.selected else {
            return quiet(cx.text("flows.run.pick"), cx).into_any_element();
        };
        if selected == STARTER {
            return column()
                .gap(px(8.))
                .child(heading(cx.text("flows.chart.starter")))
                .child(started(run, cx))
                .into_any_element();
        }
        let nodes = walk(&self.nodes);
        let Some(node) = nodes.into_iter().find(|node| node.pointer == *selected) else {
            return div().into_any_element();
        };
        let recorded = node.recorded();
        let steps: Vec<_> = run
            .steps
            .iter()
            .filter(|step| step.pointer == recorded)
            .collect();
        if steps.is_empty() {
            let why = if ended(&run.state) {
                "flows.run.notReached"
            } else {
                "flows.run.notYet"
            };
            return column()
                .gap(px(8.))
                .child(heading(words::node_title(node, cx)))
                .child(quiet(cx.text(why), cx))
                .into_any_element();
        }
        let (more, steps) = (
            steps.len().saturating_sub(20),
            &steps[..steps.len().min(20)],
        );
        column()
            .gap(px(20.))
            .children(steps.iter().map(|step| self.step(run, step, node, cx)))
            .when(more > 0, |list| {
                list.child(quiet(
                    cx.text_with("flows.chart.moreSteps", &[("count", more.into())]),
                    cx,
                ))
            })
            .into_any_element()
    }

    fn step(&self, run: &Run, step: &Step, node: &Node, cx: &Context<Self>) -> Div {
        let paint = cx.paint();
        let mine = self.is_mine(cx);
        let actor = run
            .actor
            .as_ref()
            .map(|actor| actor.name.clone())
            .unwrap_or_default();
        let mut title = words::node_title(node, cx).to_string();
        if let Some(items) = &step.iteration {
            let number = items
                .iter()
                .map(|item| (item + 1).to_string())
                .collect::<Vec<_>>()
                .join(".");
            title += &format!(
                " \u{b7} {}",
                cx.text_with("flows.run.iteration", &[("number", number.into())])
            );
        }
        let box_ = |ground, ink| {
            column()
                .gap(px(8.))
                .p(px(12.))
                .rounded(px(10.))
                .bg(ground)
                .text_color(ink)
        };
        let failure =
            step.error.as_ref().map(|error| {
                box_(paint.error_container, paint.on_error_container)
                    .child(
                        div()
                            .font_weight(FontWeight::MEDIUM)
                            .child(failure(error, cx)),
                    )
                    .child(words::failure(
                        &error.code,
                        error.detail.as_deref(),
                        &actor,
                        cx,
                    ))
                    .when(run.state == "failed" && mine, |box_| {
                        box_.child(
                            row().child(
                                Button::new("resume")
                                    .primary()
                                    .icon(symbol("refresh"))
                                    .disabled(self.busy)
                                    .label(cx.text("flows.run.resume"))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.resume(None, window, cx)
                                    }))
                                    .named("resume"),
                            ),
                        )
                    })
            });
        let waits = step.state == "waiting";
        let asks = (step.confirm == Some(true) && waits && mine).then(|| {
            let pointer = step.pointer.clone();
            box_(paint.warning_container, paint.on_warning_container)
                .child(cx.text("flows.run.confirmLead"))
                .child(
                    row().child(
                        Button::new("confirm-step")
                            .primary()
                            .icon(symbol("play_arrow"))
                            .disabled(self.busy)
                            .label(cx.text("flows.run.confirm"))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.resume(Some(vec![pointer.clone()]), window, cx);
                            }))
                            .named("confirm-step"),
                    ),
                )
        });
        let waiting = step.waiting.as_ref().filter(|_| waits).map(|waiting| {
            let until = waiting
                .until
                .map(|until| cx.clock().long(until as i64))
                .unwrap_or_default();
            box_(paint.warning_container, paint.on_warning_container)
                .child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .child(waiting.reason.clone()),
                )
                .child(if waiting.r#for == "approval" {
                    cx.text("flows.run.waitsApproval")
                } else {
                    cx.text_with("flows.run.waitsCallback", &[("when", until.into())])
                })
        });
        let awaiting = step.awaiting.as_ref().filter(|_| waits);
        let awaiting = awaiting.map(|awaiting| {
            self.awaits(
                run,
                awaiting,
                box_(paint.warning_container, paint.on_warning_container),
                cx,
            )
        });
        let decided = step
            .output_value
            .as_ref()
            .filter(|_| mine)
            .and_then(|output| {
                let reason = output["reason"].as_str()?;
                let id = if output["decision"].as_bool()? {
                    "flows.run.decidedYes"
                } else {
                    "flows.run.decidedNo"
                };
                Some(
                    box_(paint.surface_container, paint.on_surface)
                        .child(div().font_weight(FontWeight::MEDIUM).child(cx.text(id)))
                        .child(reason.to_owned()),
                )
            });
        let value = |label: &str, name: &str, value: &Option<Value>| {
            let value = value.as_ref().filter(|_| mine)?;
            let text = serde_json::to_string_pretty(value).unwrap_or_default();
            Some(
                column()
                    .relative()
                    .gap(px(4.))
                    .child(quiet(cx.text(label), cx))
                    .child(code(text, cx))
                    .named(name.to_owned()),
            )
        };
        let table = step
            .output_value
            .as_ref()
            .filter(|_| mine)
            .and_then(|output| rows(output, cx));
        column()
            .gap(px(10.))
            .child(
                row()
                    .gap(px(8.))
                    .child(div().flex_1().min_w_0().child(heading(title)))
                    .child(state(kind_of(step), cx)),
            )
            .child(quiet(took(step, node, cx), cx))
            .children(failure)
            .children(asks)
            .children(waiting)
            .children(awaiting)
            .children(decided)
            .children(table)
            .children(value("flows.run.input", "step-input", &step.input_value))
            .children(value("flows.run.output", "step-output", &step.output_value))
            .when(
                !mine && (step.input.is_some() || step.output.is_some()),
                |step| {
                    step.child(quiet(
                        cx.text_with("flows.run.notYours", &[("name", actor.into())]),
                        cx,
                    ))
                },
            )
    }

    /// What a step waits for: a time, an event, or people. One it names answers here.
    fn awaits(&self, run: &Run, awaiting: &Awaiting, box_: Div, cx: &Context<Self>) -> Div {
        let until = awaiting
            .until
            .map(|until| cx.clock().long(until as i64))
            .unwrap_or_default();
        let approvers = awaiting.approvers.clone().unwrap_or_default();
        let line = match awaiting.r#for.as_str() {
            "time" => cx.text_with("flows.run.waitsTime", &[("when", until.into())]),
            "event" => {
                let event = awaiting
                    .event
                    .as_deref()
                    .map(|event| words::of_event(event, None, cx));
                let event = event.unwrap_or_default();
                cx.text_with(
                    "flows.run.waitsEvent",
                    &[("event", event.into()), ("when", until.into())],
                )
            }
            _ => {
                let names = approvers
                    .iter()
                    .map(|one| one.name.clone().unwrap_or(one.id.clone()));
                let names = names.collect::<Vec<_>>().join(", ");
                cx.text_with(
                    "flows.run.waitsDecision",
                    &[("names", names.into()), ("when", until.into())],
                )
            }
        };
        let me = &Workspace::of(cx).me.user.id;
        let asked = awaiting.decision.clone().filter(|_| {
            run.state == "waiting" && approvers.iter().any(|approver| approver.id == *me)
        });
        let title = cx.text(&format!("flows.run.awaiting.{}", awaiting.r#for));
        box_.child(div().font_weight(FontWeight::MEDIUM).child(title))
            .child(line)
            .children(asked.map(|id| {
                let button = |key: &'static str, yes: bool| {
                    let id = id.clone();
                    let button = Button::new(key)
                        .label(cx.text(&format!("flows.decision.{key}")))
                        .disabled(self.busy)
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.answer(id.clone(), yes, window, cx);
                        }));
                    let button = if yes {
                        button.primary()
                    } else {
                        button.outline()
                    };
                    button.named(key)
                };
                row()
                    .gap(px(8.))
                    .child(button("approve", true))
                    .child(button("decline", false))
            }))
    }
}

/// The rows a step that read data shows of them: how many there are, and the first.
fn rows(output: &Value, cx: &App) -> Option<Div> {
    let paint = cx.paint();
    let columns: Vec<_> = output["columnNames"]
        .as_array()?
        .iter()
        .filter_map(Value::as_str)
        .collect();
    let rows = output["sampleRows"].as_array()?;
    let total = output["rowCount"].as_i64()?;
    let counts = [("total", total.into()), ("sample", rows.len().into())];
    let line = |cells: Vec<String>, head: bool| {
        row()
            .border_b_1()
            .border_color(paint.outline_variant)
            .when(head, |line| line.font_weight(FontWeight::MEDIUM))
            .children(cells.into_iter().map(|cell| {
                div()
                    .w(px(120.))
                    .flex_none()
                    .p(px(6.))
                    .truncate()
                    .child(cell)
            }))
    };
    let shown = |row: &Value| {
        let cells = columns.iter().map(|column| match &row[*column] {
            Value::Null => String::new(),
            Value::String(text) => text.clone(),
            other => other.to_string(),
        });
        cells.collect::<Vec<_>>()
    };
    let head = columns.iter().map(|column| (*column).to_owned()).collect();
    Some(
        column()
            .gap(px(6.))
            .child(cx.text_with("flows.datasync.runCounts", &counts))
            .child(
                div()
                    .id("rows")
                    .w_full()
                    .overflow_x_scroll()
                    .text_size(px(12.))
                    .child(
                        column()
                            .child(line(head, true))
                            .children(rows.iter().take(20).map(|row| line(shown(row), false))),
                    ),
            ),
    )
}

/// `#/flows/r/<run>`: a run on a page of its own.
pub struct RunPage {
    watched: Entity<Watched>,
    chart: Entity<Chart>,
    flow: Option<Flow>,
    /// The definition the run used, once it is read.
    definition: Option<Value>,
    _subscriptions: Vec<Subscription>,
}
impl RunPage {
    pub fn new(id: &str, cx: &mut Context<Self>) -> Self {
        let watched = cx.new(|cx| Watched::new(id, cx));
        let chart = cx.new(Chart::new);
        let subscriptions = vec![
            cx.subscribe(&watched, |this, _, _: &Moved, cx| this.moved(cx)),
            cx.subscribe(&chart, |this, _, act, cx| {
                if let Act::Select(pointer) = act {
                    this.look(Some(pointer.clone()), cx);
                }
            }),
        ];
        Self {
            watched,
            chart,
            flow: None,
            definition: None,
            _subscriptions: subscriptions,
        }
    }
    fn look(&mut self, pointer: Option<String>, cx: &mut Context<Self>) {
        self.chart
            .update(cx, |chart, cx| chart.select(pointer.clone(), cx));
        self.watched.update(cx, |watched, cx| {
            watched.selected = pointer;
            cx.notify();
        });
        cx.notify();
    }
    fn moved(&mut self, cx: &mut Context<Self>) {
        let Some(run) = self.watched.read(cx).run.ready().cloned() else {
            return cx.notify();
        };
        if self.definition.is_none() {
            self.definition = Some(Value::Null);
            let input = json!({ "id": run.flow, "revision": run.revision });
            cx.call::<Plain<FlowGet>>(input, |this, answer, cx| {
                if let Some(flow) = answer.ok().and_then(Flow::read) {
                    let nodes = read(&flow.definition);
                    this.watched.update(cx, |watched, _| watched.nodes = nodes);
                    this.definition = Some(flow.definition);
                    this.moved(cx);
                }
            });
            cx.call::<Plain<FlowGet>>(json!({ "id": run.flow }), |this, answer, cx| {
                this.flow = answer.ok().and_then(Flow::read);
                cx.notify();
            });
        }
        if let Some(definition) = self.definition.clone().filter(Value::is_object) {
            let faces = faces(&run, &self.watched.read(cx).nodes, cx);
            self.chart
                .update(cx, |chart, cx| chart.show(&definition, faces, cx));
        }
        let watched = self.watched.read(cx);
        if watched.selected.is_none()
            && let Some(wanted) = watched.wanted()
        {
            self.look(Some(wanted), cx);
        }
        cx.notify();
    }
}

impl Render for RunPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let back = icon_button("back", "arrow_back", cx.text("flows.nav.activity"))
            .on_click(|_, window, cx| open(Route::of(["flows", "activity"]), window, cx));
        match &self.watched.read(cx).run {
            Loaded::Waiting => return div().size_full().child(waiting(cx)),
            Loaded::Failed(error) => {
                let error = error.clone();
                let again = cx.listener(|this, _, _, cx| {
                    this.watched.update(cx, |watched, cx| watched.read(cx));
                });
                return column()
                    .size_full()
                    .child(main_head(cx).child(back))
                    .child(failed(&error, again, cx));
            }
            Loaded::Ready(_) => {}
        }
        let watched = self
            .watched
            .read(cx)
            .run
            .ready()
            .cloned()
            .unwrap_or_default();
        let name = self
            .flow
            .as_ref()
            .map(|flow| flow.name.clone())
            .or(watched.name);
        let name = name.map_or_else(|| cx.text("flows.run.title"), SharedString::from);
        let flow = self.flow.clone();
        let (summary, detail) = self.watched.update(cx, |watched, cx| {
            (watched.summary(flow.as_ref(), cx), watched.detail(cx))
        });
        let route = flow.map(|flow| Route::of(["flows", "f", &flow.id]));
        let trace = Route::of(["flows", "traces"]).with("run", watched.id);
        column()
            .size_full()
            .child(
                main_head(cx)
                    .child(back.named("back"))
                    .child(heading(name))
                    .child(div().flex_1())
                    .child(
                        Button::new("open-trace")
                            .ghost()
                            .icon(symbol("route"))
                            .label(cx.text("flows.nav.traces"))
                            .on_click(move |_, window, cx| open(trace.clone(), window, cx))
                            .named("open-trace"),
                    )
                    .children(route.map(|route| {
                        Button::new("open-flow")
                            .outline()
                            .label(cx.text("flows.run.openFlow"))
                            .on_click(move |_, window, cx| open(route.clone(), window, cx))
                            .named("open-flow")
                    })),
            )
            .child(
                div()
                    .px(px(16.))
                    .py(px(10.))
                    .border_b_1()
                    .border_color(paint.outline_variant)
                    .children(summary),
            )
            .child(
                row()
                    .items_stretch()
                    .flex_1()
                    .min_h_0()
                    .child(div().flex_1().min_w_0().h_full().child(self.chart.clone()))
                    .child(
                        div()
                            .id("details")
                            .w(px(400.))
                            .flex_none()
                            .h_full()
                            .overflow_y_scroll()
                            .p(px(16.))
                            .border_l_1()
                            .border_color(paint.outline_variant)
                            .child(detail),
                    ),
            )
    }
}
