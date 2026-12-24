//! `#/flows/f/<flow>`: the flow as a chart, and beside it the panel of the step that is chosen. Every change is kept as
//! a new draft and checked; what runs stays as it is until the draft is turned on.

mod add;
mod call;
mod checks;
mod condition;
mod data;
mod event;
mod faces;
mod fields;
mod files;
mod form;
mod frame;
mod guide;
mod message;
mod outside;
mod person;
mod schedule;
mod sheet;
mod sides;
mod starter;
mod step;
mod test;
mod text;
mod webhook;

use crate::{
    activity::Activity,
    catalog::Catalog,
    chart::{Act, Chart},
    flow::{self, Flow, Plain},
    model::{
        put,
        tree::{self, Node, STARTER, Slot},
        variables::Variable,
    },
};
use gpui::{
    AnyView, AppContext, Context, Entity, KeyDownEvent, SharedString, Subscription, Task, Window,
};
use gpui_component::input::{InputEvent, InputState};
use ows_api::Capability;
use ows_api::automation::{
    DatasyncSchemaAcknowledge, FlowDelete, FlowGet, FlowTurnoff, FlowTurnon, FlowUpdate, FlowVerify,
};
use ows_ui::{
    CallError, Calls, Loaded, Route, Words, Workspace, open,
    parts::{toast, toast_problem},
};
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    rc::Rc,
    time::{Duration, Instant},
};

pub use sides::export;

/// What is shown beside the chart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    Step,
    Activity,
    Checks,
    Versions,
    Test,
}

/// How the draft stands to the server.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Status {
    Saving,
    Checking,
    Saved,
    Failed,
}

#[derive(Clone, Debug)]
pub struct Finding {
    pub error: bool,
    pub pointer: String,
    pub message: SharedString,
    pub fix: SharedString,
}

/// How long typing rests before it is saved, and within what time it is one change to undo.
const REST: Duration = Duration::from_millis(500);
const ONE_CHANGE: Duration = Duration::from_millis(1500);

pub struct Editor {
    id: String,
    catalog: Entity<Catalog>,
    chart: Entity<Chart>,
    flow: Loaded<Flow>,
    definition: Value,
    nodes: Vec<Node>,
    /// What the chosen step may read.
    variables: Rc<Vec<Variable>>,
    selected: String,
    side: Side,
    adding: Option<Entity<add::Add>>,
    /// The side that keeps a state of its own: the test, the versions, the runs.
    aside: Option<AnyView>,
    test: Option<Entity<test::Test>>,
    webhook: Option<Entity<webhook::Webhook>>,
    name: Entity<InputState>,
    /// The name the field above was last filled with.
    named: String,
    past: Vec<Value>,
    future: Vec<Value>,
    last: Option<(String, Instant)>,
    /// Every change counts one up: the newest, and the one the server has.
    edit: u64,
    saved: u64,
    revision: i64,
    sending: bool,
    waiting: Option<Task<()>>,
    status: Status,
    findings: Option<Vec<Finding>>,
    problem: Option<SharedString>,
    busy: bool,
    /// The fields of the panel, each by what it writes.
    typed: HashMap<String, text::Typed>,
    turn: u64,
    /// What fields read from the server, by the call.
    facts: HashMap<String, Loaded<Rc<Value>>>,
    people: HashMap<String, person::Chosen>,
    /// Choices of the form that the definition does not keep, such as an address typed by hand.
    manual: HashMap<String, String>,
    message: Option<message::Draft>,
    _subscriptions: Vec<Subscription>,
}

impl Editor {
    pub fn new(
        id: &str,
        catalog: Entity<Catalog>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let chart = cx.new(Chart::new);
        let name = cx.new(|cx| InputState::new(window, cx));
        let subscriptions = vec![
            cx.subscribe_in(&chart, window, |this, _, act: &Act, window, cx| {
                this.acted(act, window, cx);
            }),
            cx.subscribe_in(&name, window, |this, _, event, window, cx| {
                if matches!(event, InputEvent::Blur | InputEvent::PressEnter { .. }) {
                    this.rename(window, cx);
                }
            }),
            cx.observe(&catalog, |this, _, cx| this.draw(cx)),
            cx.follow(&["automation.flow."], Self::read),
            flow::follow(Some(id.to_owned()), Self::read, cx),
            cx.on_release(Self::keep_rest),
        ];
        let mut this = Self {
            id: id.to_owned(),
            catalog,
            chart,
            flow: Loaded::Waiting,
            definition: Value::Null,
            nodes: vec![],
            variables: Rc::default(),
            selected: STARTER.to_owned(),
            side: Side::Step,
            adding: None,
            aside: None,
            test: None,
            webhook: None,
            name,
            named: String::new(),
            past: vec![],
            future: vec![],
            last: None,
            edit: 0,
            saved: 0,
            revision: 0,
            sending: false,
            waiting: None,
            status: Status::Checking,
            findings: None,
            problem: None,
            busy: false,
            typed: HashMap::new(),
            turn: 0,
            facts: HashMap::new(),
            people: HashMap::new(),
            manual: HashMap::new(),
            message: None,
            _subscriptions: subscriptions,
        };
        this.read(cx);
        this
    }

    fn read(&mut self, cx: &mut Context<Self>) {
        cx.call::<Plain<FlowGet>>(json!({ "id": self.id }), |this, answer, cx| {
            let answer = answer.map(Flow::read);
            match answer {
                Ok(Some(flow)) => this.took(flow, cx),
                Ok(None) => {}
                Err(error) if this.flow.ready().is_none() => this.flow = Loaded::Failed(error),
                Err(_) => {}
            }
            cx.notify();
        });
    }

    /// Takes the flow as the server has it. Its draft replaces the one here only where nothing here is unsaved.
    fn took(&mut self, flow: Flow, cx: &mut Context<Self>) {
        let first = self.flow.ready().is_none();
        let newer = flow.draft_revision > self.revision && self.edit == self.saved;
        if first || newer {
            self.definition = flow.definition.clone();
            self.revision = flow.draft_revision;
            if !first && tree::task(&self.definition, &self.selected).is_none() {
                self.selected = STARTER.to_owned();
            }
        }
        let editable = flow.can_edit == Some(true);
        self.chart.update(cx, |chart, _| chart.editable = editable);
        self.flow = Loaded::Ready(flow);
        if first || newer {
            self.draw(cx);
            self.check(cx);
        }
    }

    fn is_editable(&self) -> bool {
        let flow = self.flow.ready();
        flow.is_some_and(|flow| flow.can_edit == Some(true))
    }

    /// Draws what follows from the definition: the steps, what they may read, and the chart.
    fn draw(&mut self, cx: &mut Context<Self>) {
        if self.flow.ready().is_none() {
            return;
        }
        self.nodes = tree::read(&self.definition);
        let slot = match self.selected.as_str() {
            STARTER => tree::slot(""),
            pointer => tree::slot(pointer),
        };
        self.variables = Rc::new(self.catalog.read(cx).variables(&self.definition, &slot));
        self.faces(cx);
        cx.notify();
    }
    fn faces(&mut self, cx: &mut Context<Self>) {
        let tested = self.test.as_ref().filter(|_| self.side == Side::Test);
        let faces = tested.and_then(|test| test.read(cx).faces(&self.nodes, cx));
        let faces = faces.unwrap_or_else(|| self.lines(cx));
        self.chart.update(cx, |chart, cx| {
            chart.show(&self.definition, faces, cx);
        });
    }

    fn node(&self) -> Option<&Node> {
        let found = tree::walk(&self.nodes);
        found.into_iter().find(|node| node.pointer == self.selected)
    }

    // Changes.

    /// Changes the definition. What is typed into one field is one change to undo: `what` names it, and is empty for
    /// a change that stands alone.
    fn change(&mut self, what: &str, change: impl FnOnce(&mut Value), cx: &mut Context<Self>) {
        if !self.is_editable() {
            return;
        }
        let before = self.definition.clone();
        change(&mut self.definition);
        if self.definition == before {
            return;
        }
        let goes_on = !what.is_empty()
            && self.last.as_ref().is_some_and(|(last, when)| {
                last == what && when.elapsed() < ONE_CHANGE && !self.past.is_empty()
            });
        if !goes_on {
            self.past.push(before);
        }
        self.last = Some((what.to_owned(), Instant::now()));
        self.future.clear();
        self.changed(cx);
    }
    fn put(&mut self, pointer: &str, value: Option<Value>, cx: &mut Context<Self>) {
        self.change(pointer, |definition| put(definition, pointer, value), cx);
    }
    fn at(&self, pointer: &str) -> Value {
        let value = self.definition.pointer(pointer);
        value.cloned().unwrap_or_default()
    }

    fn changed(&mut self, cx: &mut Context<Self>) {
        self.edit += 1;
        self.findings = None;
        self.status = Status::Saving;
        self.test = None;
        if self.side == Side::Test {
            self.side = Side::Step;
        }
        self.draw(cx);
        self.waiting = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(REST).await;
            this.update(cx, Self::save).ok();
        }));
    }

    /// Keeps the definition as a draft made from the last one, then checks it. One is on its way at a time.
    fn save(&mut self, cx: &mut Context<Self>) {
        if self.sending || self.edit == self.saved {
            return;
        }
        self.sending = true;
        let edit = self.edit;
        cx.call::<Plain<FlowUpdate>>(self.draft(), move |this, answer, cx| {
            this.sending = false;
            match answer.map(Flow::read) {
                Ok(Some(flow)) => {
                    this.saved = edit;
                    this.revision = flow.draft_revision;
                    this.flow = Loaded::Ready(flow);
                    this.problem = None;
                    if this.edit == edit {
                        this.check(cx);
                    } else {
                        this.save(cx);
                    }
                }
                Ok(None) => {}
                Err(error) if this.edit != edit && error.code() != "conflict" => {
                    this.save(cx);
                }
                Err(error) => {
                    this.status = Status::Failed;
                    this.problem = Some(match error.code() {
                        "conflict" => cx.text("flows.editor.changedElsewhere"),
                        _ => cx.problem(&error),
                    });
                }
            }
            cx.notify();
        });
    }
    fn draft(&self) -> Value {
        json!({ "id": self.id, "expectedRevision": self.revision, "definition": self.definition })
    }
    /// What was typed in the last moment is kept although the screen has gone.
    fn keep_rest(&mut self, cx: &mut gpui::App) {
        if self.edit != self.saved && !self.sending && self.status != Status::Failed {
            let (api, draft) = (Workspace::of(cx).api.clone(), self.draft());
            drop(ows_ui::work::aside(move || {
                api.call_value(ows_api::automation::FlowUpdate::ID, &draft)
            }));
        }
    }

    fn check(&mut self, cx: &mut Context<Self>) {
        self.status = Status::Checking;
        let (edit, revision) = (self.edit, self.revision);
        let input = json!({ "id": self.id, "revision": revision });
        cx.call::<Plain<FlowVerify>>(input, move |this, answer, cx| {
            if this.edit != edit || this.revision != revision {
                return;
            }
            match answer {
                Ok(answer) => {
                    let found = answer["findings"].as_array().into_iter().flatten();
                    let found = found.map(|finding| this.explained(finding, cx)).collect();
                    this.findings = Some(found);
                    this.status = Status::Saved;
                }
                Err(error) => {
                    this.status = Status::Failed;
                    this.problem = Some(cx.problem(&error));
                }
            }
            this.faces(cx);
            cx.notify();
        });
    }
    fn errors(&self) -> usize {
        let found = self.findings.iter().flatten();
        found.filter(|finding| finding.error).count()
    }
    /// Whether the draft may run: it is saved, checked, and nothing in it is wrong.
    fn may_run(&self) -> bool {
        self.status == Status::Saved && self.findings.is_some() && self.errors() == 0
    }

    fn restore(&mut self, back: bool, window: &mut Window, cx: &mut Context<Self>) {
        if !self.is_editable() {
            return;
        }
        let (from, to) = match back {
            true => (&mut self.past, &mut self.future),
            false => (&mut self.future, &mut self.past),
        };
        let Some(before) = from.pop() else { return };
        to.push(std::mem::replace(&mut self.definition, before));
        self.last = None;
        self.show(Side::Step, window, cx);
        self.selected = STARTER.to_owned();
        self.changed(cx);
        self.chart
            .update(cx, |chart, cx| chart.select(Some(STARTER.to_owned()), cx));
    }

    // What is chosen, and what is beside the chart.

    fn acted(&mut self, act: &Act, window: &mut Window, cx: &mut Context<Self>) {
        match act {
            Act::Select(pointer) if self.side == Side::Test => {
                self.selected = pointer.clone();
                self.chart
                    .update(cx, |chart, cx| chart.select(Some(pointer.clone()), cx));
                if let Some(test) = &self.test {
                    test.update(cx, |test, cx| test.look(pointer, cx));
                }
                cx.notify();
            }
            Act::Select(pointer) => self.reveal(pointer, window, cx),
            Act::Insert(slot) => self.add(slot.clone(), window, cx),
            Act::Move(pointer, slot) => self.shift(&pointer.clone(), slot, window, cx),
            Act::Copy(pointer) => self.duplicate(&pointer.clone(), window, cx),
            Act::Remove(pointer) => self.remove(&pointer.clone(), window, cx),
        }
    }
    fn reveal(&mut self, pointer: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.selected = pointer.to_owned();
        self.chart
            .update(cx, |chart, cx| chart.select(Some(pointer.to_owned()), cx));
        self.facts
            .retain(|_, fact| !matches!(fact, Loaded::Failed(_)));
        self.manual.clear();
        self.show(Side::Step, window, cx);
        self.draw(cx);
    }
    fn show(&mut self, side: Side, window: &mut Window, cx: &mut Context<Self>) {
        self.adding = None;
        self.chart.update(cx, |chart, cx| chart.insert_at(None, cx));
        let was = std::mem::replace(&mut self.side, side);
        self.aside = match side {
            Side::Activity => Some(cx.new(|cx| Activity::new(Some(self.id.clone()), cx)).into()),
            Side::Versions => Some(cx.new(|cx| sides::Versions::new(&self.id, cx)).into()),
            _ => None,
        };
        if side == Side::Test && self.test.is_none() {
            self.test = Some(test::Test::open(self, window, cx));
        }
        let shown = matches!(side, Side::Step | Side::Test).then(|| self.selected.clone());
        self.chart.update(cx, |chart, cx| {
            chart.editable = side != Side::Test && self.is_editable();
            chart.select(shown, cx);
        });
        if was == Side::Test || side == Side::Test {
            self.faces(cx);
        }
        cx.notify();
    }
    fn add(&mut self, slot: Slot, window: &mut Window, cx: &mut Context<Self>) {
        if !self.is_editable() {
            return;
        }
        self.show(Side::Step, window, cx);
        self.chart
            .update(cx, |chart, cx| chart.insert_at(Some(slot.clone()), cx));
        self.adding = Some(add::Add::open(self, slot, window, cx));
        cx.notify();
    }
    fn shift(&mut self, pointer: &str, slot: &Slot, window: &mut Window, cx: &mut Context<Self>) {
        let mut moved = None;
        self.change(
            "",
            |definition| moved = tree::shift(definition, pointer, slot),
            cx,
        );
        if let Some(moved) = moved {
            self.reveal(&moved, window, cx);
        }
    }
    fn duplicate(&mut self, pointer: &str, window: &mut Window, cx: &mut Context<Self>) {
        let mut copied = None;
        self.change(
            "",
            |definition| copied = tree::copy(definition, pointer),
            cx,
        );
        if let Some(copied) = copied {
            self.reveal(&copied, window, cx);
        }
    }
    fn remove(&mut self, pointer: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.selected = STARTER.to_owned();
        self.change("", |definition| drop(tree::remove(definition, pointer)), cx);
        self.reveal(STARTER, window, cx);
    }

    // The flow itself.

    fn rename(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(flow) = self.flow.ready() else {
            return;
        };
        let (before, name) = (
            flow.name.clone(),
            self.name.read(cx).value().trim().to_owned(),
        );
        if name == before {
            return;
        }
        if name.is_empty() || !self.is_editable() {
            self.name
                .update(cx, |state, cx| state.set_value(before, window, cx));
            return;
        }
        let input = json!({ "id": self.id, "name": name });
        // The name is the file's, and Drive keeps it.
        cx.work_in(
            window,
            move |api| api.call_value(ows_api::drive::FileUpdate::ID, &input),
            move |this, answer, window, cx| {
                if let Err(error) = answer {
                    toast_problem(&error, window, cx);
                    this.name
                        .update(cx, |state, cx| state.set_value(before, window, cx));
                } else if let Some(flow) = this.flow.ready_mut() {
                    this.named = name.clone();
                    flow.set_name(name);
                    cx.notify();
                }
            },
        );
    }
    /// Fills the field with the name the flow has, also where it was changed elsewhere.
    fn name_shown(&mut self, flow: &Flow, window: &mut Window, cx: &mut Context<Self>) {
        if self.named != flow.name {
            self.named = flow.name.clone();
            let name = flow.name.clone();
            self.name
                .update(cx, |state, cx| state.set_value(name, window, cx));
        }
    }
    fn turn(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(on) = self.flow.ready().map(|flow| flow.enabled) else {
            return;
        };
        if self.busy || !on && !self.may_run() {
            return;
        }
        self.busy = true;
        self.problem = None;
        cx.notify();
        let answered = move |this: &mut Self,
                             answer: Result<Value, CallError>,
                             window: &mut Window,
                             cx: &mut Context<Self>| {
            this.busy = false;
            match answer {
                Ok(flow) => {
                    if let Some(flow) = Flow::read(flow) {
                        this.flow = Loaded::Ready(flow);
                    }
                    let id = if on {
                        "flows.editor.off"
                    } else {
                        "flows.editor.on"
                    };
                    toast(cx.text(id), window, cx);
                }
                Err(error) => {
                    this.problem = Some(cx.problem(&error));
                    if !on {
                        this.check(cx);
                    }
                    this.show(Side::Checks, window, cx);
                }
            }
            cx.notify();
        };
        if on {
            cx.call_in::<Plain<FlowTurnoff>>(window, json!({ "id": self.id }), answered);
        } else {
            let input = json!({ "id": self.id, "revision": self.revision });
            cx.call_in::<Plain<FlowTurnon>>(window, input, answered);
        }
    }
    fn trash(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let input = json!({ "id": self.id });
        cx.call_in::<Plain<FlowDelete>>(window, input, |this, answer, window, cx| match answer {
            Ok(_) => {
                this.saved = this.edit;
                open(Route::of(["flows", "mine"]), window, cx);
            }
            Err(error) => toast_problem(&error, window, cx),
        });
    }
    fn copy(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(flow) = self.flow.ready() else {
            return;
        };
        let name = [("name", flow.name.clone().into())];
        let name = cx.text_with("flows.editor.copyName", &name);
        crate::flow::create(
            &self.definition.clone(),
            &name,
            window,
            cx,
            |_, error, window, cx| toast_problem(&error, window, cx),
        );
    }
    fn accept_columns(&mut self, step: String, window: &mut Window, cx: &mut Context<Self>) {
        self.busy = true;
        let input = json!({ "flowId": self.id, "stepKey": step, "resume": true });
        cx.call_in::<Plain<DatasyncSchemaAcknowledge>>(
            window,
            input,
            |this, answer, window, cx| {
                this.busy = false;
                if let Err(error) = answer {
                    toast_problem(&error, window, cx);
                }
                this.facts.clear();
                this.read(cx);
            },
        );
    }

    fn pressed(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let keys = &event.keystroke;
        let secondary = keys.modifiers.secondary(cx);
        let plain = !secondary && !keys.modifiers.alt;
        match keys.key.as_str() {
            "z" if secondary => self.restore(!keys.modifiers.shift, window, cx),
            "y" if secondary => self.restore(false, window, cx),
            "escape" if plain && self.adding.is_some() => self.show(Side::Step, window, cx),
            "escape" if plain && self.side != Side::Step => self.show(Side::Step, window, cx),
            _ => return,
        }
        cx.stop_propagation();
    }

    /// Something a field reads from the server: asked once, when the field is first drawn.
    fn fact(&mut self, id: &'static str, input: Value, cx: &mut Context<Self>) -> Fact {
        let name = format!("{id} {input}");
        if let Some(fact) = self.facts.get(&name) {
            return match fact {
                Loaded::Waiting => Fact::Waiting,
                Loaded::Ready(value) => Fact::Ready(value.clone()),
                Loaded::Failed(_) => Fact::Failed,
            };
        }
        self.facts.insert(name.clone(), Loaded::Waiting);
        cx.work(
            move |api| api.call_value(id, &input),
            move |this, answer, cx| {
                let fact = match answer {
                    Ok(value) => Loaded::Ready(Rc::new(value)),
                    Err(error) => Loaded::Failed(error),
                };
                this.facts.insert(name, fact);
                this.faces(cx);
            },
        );
        Fact::Waiting
    }
    fn forget(&mut self, id: &str) {
        self.facts.retain(|name, _| !name.starts_with(id));
    }
}

#[derive(Clone, Debug)]
enum Fact {
    Waiting,
    Ready(Rc<Value>),
    Failed,
}
impl Fact {
    fn ready(self) -> Option<Rc<Value>> {
        match self {
            Self::Ready(value) => Some(value),
            _ => None,
        }
    }
}
