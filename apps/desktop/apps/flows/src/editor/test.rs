//! Tries the draft once, on values given here or on an event that happened. A step that would act for real waits for
//! the person's word; the chart shows how far the run is.

use super::{Editor, Side};
use crate::{
    chart::Face,
    model::{
        condition, schedule,
        tree::{Kind, Node},
    },
    run::{Moved, Watched},
    start::Fields,
};
use gpui::{
    AppContext, Context, Entity, FontWeight, Render, SharedString, Subscription, WeakEntity,
    Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable,
    button::{Button, ButtonVariants},
};
use ows_api::Capability;
use ows_api::automation::FlowRun;
use ows_ui::{
    Calls, Named, Paints, When, Words,
    parts::{column, quiet, row, symbol},
};
use serde_json::{Map, Value, json};
use std::{collections::HashMap, rc::Rc};

pub struct Test {
    editor: WeakEntity<Editor>,
    flow: String,
    /// The event that starts the flow, and one made up of its fields.
    event: Option<(String, Value)>,
    recent: Vec<Value>,
    /// The recent event it runs on, by its id.
    picked: Option<String>,
    fields: Fields,
    first: Option<Node>,
    watched: Option<Entity<Watched>>,
    problem: Option<SharedString>,
    busy: bool,
    _heard: Vec<Subscription>,
}

/// An event with a value in each of its fields.
fn sample(kind: &str, schema: &Value) -> Value {
    let fields = schema["properties"].as_object().into_iter().flatten();
    let data = fields.map(|(key, field)| {
        let value = match field["type"].as_str() {
            Some("number" | "integer") => json!(1),
            Some("boolean") => json!(true),
            _ => json!(format!("sample {key}")),
        };
        (key.clone(), value)
    });
    let data: Map<String, Value> = data.collect();
    json!({ "id": "sample", "type": kind, "subject": "sample", "data": data })
}

/// The paths the first choices would take with these values. Nothing is guessed past a step or a value that is not
/// given.
pub fn path(first: Option<&Node>, input: &Value) -> Option<String> {
    let Kind::Branch(_, paths) = &first?.kind else {
        return None;
    };
    for path in paths {
        if let Some(when) = &path.when {
            let rules = condition::rules(when).filter(|rules| !rules.always)?;
            if !condition::holds(&rules, input)? {
                continue;
            }
        }
        return Some(match self::path(path.steps.first(), input) {
            Some(further) => format!("{} \u{2192} {further}", path.label),
            None => path.label.clone(),
        });
    }
    None
}

impl Test {
    pub fn open(editor: &Editor, window: &mut Window, cx: &mut Context<Editor>) -> Entity<Self> {
        let definition = &editor.definition;
        let schema = definition.pointer("/input/schema/document").cloned();
        let schema = schema.unwrap_or_default();
        let catalog = editor.catalog.read(cx);
        let event = schedule::event(definition).map(|kind| {
            let known = catalog.event(kind).map(|event| event.data.clone());
            (kind.to_owned(), sample(kind, &known.unwrap_or_default()))
        });
        let (flow, first) = (editor.id.clone(), editor.nodes.first().cloned());
        let view = cx.entity().downgrade();
        let schema = if event.is_some() { Value::Null } else { schema };
        let fields = Fields::new(&schema, window, cx);
        let test = cx.new(|cx| {
            let heard = fields.follow(cx);
            let this = Self {
                editor: view,
                flow,
                recent: vec![],
                picked: None,
                fields,
                first,
                watched: None,
                problem: None,
                busy: false,
                _heard: heard,
                event,
            };
            this.look_back(cx);
            this
        });
        // The chart draws the run, and the run moves by itself.
        let chart = cx.observe(&test, |this, test, cx| {
            if this.side != Side::Test {
                return;
            }
            this.faces(cx);
            let watched = test.read(cx).watched.as_ref();
            if let Some(pointer) = watched.and_then(|watched| watched.read(cx).selected.clone()) {
                this.selected = pointer.clone();
                this.chart
                    .update(cx, |chart, cx| chart.select(Some(pointer), cx));
            }
        });
        test.update(cx, |test, _| test._heard.push(chart));
        test
    }

    /// The events that happened lately, to run on one of them.
    fn look_back(&self, cx: &mut Context<Self>) {
        let Some((kind, _)) = &self.event else { return };
        let ask = json!({ "types": [kind], "newestFirst": true, "limit": 20 });
        cx.work(
            move |api| api.call_value(ows_api::workspace::EventList::ID, &ask),
            |this, answer, cx| {
                let answer = answer.unwrap_or_default();
                this.recent = answer["events"].as_array().cloned().unwrap_or_default();
                cx.notify();
            },
        );
    }

    /// Each card with what the run did there, once there is one.
    pub fn faces(&self, nodes: &[Node], cx: &gpui::App) -> Option<HashMap<String, Face>> {
        let watched = self.watched.as_ref()?.read(cx);
        Some(crate::run::faces(watched.run.ready()?, nodes, cx))
    }

    pub fn look(&mut self, pointer: &str, cx: &mut Context<Self>) {
        if let Some(watched) = &self.watched {
            let pointer = pointer.to_owned();
            watched.update(cx, |watched, cx| {
                watched.selected = Some(pointer);
                cx.notify();
            });
        }
    }

    fn start(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let ready = self.editor.read_with(cx, |editor, _| {
            editor
                .may_run()
                .then(|| (editor.revision, editor.nodes.clone()))
        });
        let Some((revision, nodes)) = ready.ok().flatten() else {
            return;
        };
        if self.busy {
            return;
        }
        self.busy = true;
        self.problem = None;
        let input = match &self.event {
            Some((_, sample)) => {
                let picked = self
                    .recent
                    .iter()
                    .find(|one| one["id"].as_str() == self.picked.as_deref());
                json!([picked.unwrap_or(sample)])
            }
            None => self.fields.values(cx),
        };
        let ask = json!({
            "id": self.flow,
            "mode": "test",
            "revision": revision,
            "input": input,
        });
        cx.notify();
        cx.call_in::<crate::flow::Plain<FlowRun>>(window, ask, move |this, answer, _, cx| {
            this.busy = false;
            match answer {
                Ok(answer) => this.watch(&answer, nodes, cx),
                Err(error) => this.problem = Some(cx.problem(&error)),
            }
            cx.notify();
        });
    }

    fn watch(&mut self, answer: &Value, nodes: Vec<Node>, cx: &mut Context<Self>) {
        let id = answer["run"].as_str().unwrap_or_default().to_owned();
        let watched = cx.new(|cx| {
            let mut watched = Watched::new(&id, cx);
            watched.nodes = nodes;
            watched
        });
        self._heard
            .push(cx.subscribe(&watched, |this, watched, _: &Moved, cx| {
                // The step that waits or failed is looked at first.
                watched.update(cx, |watched, _| {
                    if let Some(next) = watched.next() {
                        watched.selected = Some(next);
                    }
                });
                this.busy = false;
                cx.notify();
            }));
        self.watched = Some(watched);
    }
}

impl Render for Test {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let clock = cx.clock();
        let head = |text: SharedString| {
            div()
                .text_size(px(12.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(paint.on_surface_variant)
                .child(text)
        };
        let ready = self.editor.read_with(cx, |editor, _| editor.may_run());
        let ready = ready.unwrap_or_default();
        let events = self.event.as_ref().map(|_| {
            let mut lines = vec![(None, cx.text("flows.test.sample"))];
            lines.extend(self.recent.iter().map(|event| {
                let data = &event["data"];
                let known = [
                    &data["subject"],
                    &data["name"],
                    &event["subject"],
                    &event["id"],
                ];
                let name = known
                    .into_iter()
                    .find_map(Value::as_str)
                    .unwrap_or_default();
                let when = event["time"]
                    .as_str()
                    .and_then(|at| at.parse::<jiff::Timestamp>().ok());
                let when = when
                    .map(|at| clock.long(at.as_millisecond()))
                    .unwrap_or_default();
                let id = event["id"].as_str().map(str::to_owned);
                (id, format!("{name} \u{b7} {when}").into())
            }));
            let lines = lines.into_iter().enumerate().map(|(at, (id, label))| {
                let on = self.picked == id;
                let name = format!("event {at}");
                row().child(crate::draw::pill(name, label, on, cx).on_click(cx.listener(
                    move |this, _, _, cx| {
                        this.picked = id.clone();
                        cx.notify();
                    },
                )))
            });
            column()
                .gap(px(6.))
                .child(head(cx.text("flows.test.event")))
                .children(lines)
        });
        let given = self.fields.values(cx);
        let any = given.as_object().is_some_and(|given| !given.is_empty());
        let way = (any && self.watched.is_none())
            .then(|| path(self.first.as_ref(), &given))
            .flatten();
        let way = way.map(|way| {
            quiet(
                cx.text_with("flows.condition.preview", &[("path", way.into())]),
                cx,
            )
        });
        let values = (self.event.is_none() && !self.fields.is_empty()).then(|| {
            column()
                .gap(px(10.))
                .child(head(cx.text("flows.test.values")))
                .child(self.fields.draw(cx))
                .children(way)
        });
        let start = Button::new("start-test")
            .primary()
            .icon(symbol("science"))
            .loading(self.busy)
            .disabled(!ready || self.busy)
            .label(cx.text("flows.test.start"))
            .on_click(cx.listener(|this, _, window, cx| this.start(window, cx)));
        let why = (!ready).then(|| quiet(cx.text("flows.test.fixFirst"), cx));
        let flow = self
            .editor
            .read_with(cx, |editor, _| editor.flow.ready().cloned());
        let flow = Rc::new(flow.ok().flatten());
        let run = self.watched.clone().map(|watched| {
            let (summary, detail) = watched.update(cx, |watched, cx| {
                (
                    watched.summary(flow.as_ref().as_ref(), cx),
                    watched.detail(cx),
                )
            });
            column()
                .gap(px(12.))
                .children(summary)
                .child(quiet(cx.text("flows.test.pick"), cx))
                .child(detail)
        });
        column()
            .w_full()
            .gap(px(16.))
            .p(px(16.))
            .child(super::step::heading(
                "science",
                cx.text("flows.test.title"),
                cx,
            ))
            .child(quiet(cx.text("flows.test.lead"), cx))
            .children(events)
            .children(values)
            .child(
                row()
                    .gap(px(10.))
                    .child(start.named("start-test"))
                    .children(why),
            )
            .children(
                self.problem
                    .clone()
                    .map(|problem| super::form::wrong(problem, cx)),
            )
            .children(run)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::tree;

    #[test]
    fn the_first_choice_is_followed_with_the_values_given() {
        let mut definition = json!({ "do": [] });
        let (name, task) = tree::control(
            &definition,
            tree::Control::Choice,
            None,
            ("Large", "Otherwise"),
        );
        let block = tree::insert(&mut definition, &tree::slot(""), &name, task).unwrap();
        let nodes = tree::read(&definition);
        let Kind::Branch(_, paths) = &nodes[0].kind else {
            panic!("no choice");
        };
        let first = paths[0].name.clone();
        let when = "${ $workflow.input.amount > 100 }";
        tree::set_condition(&mut definition, &block, &first, when);
        let nodes = tree::read(&definition);
        let taken = |input: Value| path(nodes.first(), &input);
        assert_eq!(taken(json!({ "amount": 150 })).as_deref(), Some("Large"));
        assert_eq!(taken(json!({ "amount": 50 })).as_deref(), Some("Otherwise"));
        assert_eq!(taken(json!({ "other": 50 })), None);
    }
}
