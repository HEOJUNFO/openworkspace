//! Puts a step in: the library beside the chart, with what fits the place on top, or what a model suggests for a goal
//! said in words. The model reads the goal and the names of the steps before, and nothing a step was given.

use super::Editor;
use crate::{
    catalog::{Catalog, Suggested},
    draw::typed,
    library::step_of,
    model::{
        expression::Part,
        schedule::{self, Start},
        tree::{self, Kind, Slot},
    },
    picker::{Picked, Picker, What},
};
use gpui::{
    AppContext, Context, Entity, EventEmitter, Focusable, FontWeight, Render, SharedString,
    Subscription, Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable,
    button::Button,
    input::{InputEvent, InputState},
};
use ows_api::automation::StepSuggest;
use ows_ui::{
    Calls, Named, Paints, Words,
    parts::{column, icon_button, quiet, row},
};
use serde_json::{Value, json};
use std::collections::HashSet;

/// A step was chosen, or none.
pub struct Closed(Option<crate::catalog::Entry>);

pub struct Add {
    picker: Entity<Picker>,
    goal: Entity<InputState>,
    /// What a model is told beside the goal.
    starter: String,
    previous: Vec<String>,
    /// What fits the place, without a model.
    usual: Vec<Suggested>,
    catalog: Entity<Catalog>,
    /// Whether a model can be asked here, and whether it is.
    may_ask: bool,
    asks: bool,
    busy: bool,
    none: bool,
    _subscriptions: [Subscription; 2],
}
impl EventEmitter<Closed> for Add {}

/// What starts the flow, by the name the server knows it by.
fn starter(definition: &Value) -> String {
    let name = match Start::of(definition) {
        Start::Event => return schedule::event(definition).unwrap_or_default().to_owned(),
        Start::ByHand => "manual",
        Start::Timed => "schedule",
        Start::Webhook => "incoming_webhook",
        Start::Agent => "agent",
    };
    name.to_owned()
}

impl Add {
    pub fn open(
        editor: &Editor,
        slot: Slot,
        window: &mut Window,
        cx: &mut Context<Editor>,
    ) -> Entity<Self> {
        let catalog = editor.catalog.clone();
        let definition = editor.definition.clone();
        let known = catalog.read(cx);
        let usual = known.suggested(&definition, &slot, cx);
        // Only steps whose results can be read here: what stands on another path is none of the model's business.
        let visible = known.variables(&definition, &slot);
        let visible: HashSet<String> = visible
            .into_iter()
            .filter(|one| one.reference.variable == "context")
            .filter_map(|one| match one.reference.path.into_iter().next()? {
                Part::Name(name) => Some(name),
                Part::At(_) => None,
            })
            .collect();
        let calls = tree::walk(&editor.nodes).into_iter();
        let calls = calls.filter(|node| visible.contains(&node.name));
        let mut previous: Vec<String> = calls
            .filter(|node| matches!(node.kind, Kind::Call(_)))
            .filter_map(|node| node.capability().map(str::to_owned))
            .collect();
        previous.drain(..previous.len().saturating_sub(3));
        let starter = starter(&definition);
        let add = cx.new(|cx| {
            let picker = cx.new(|cx| Picker::new(catalog.clone(), What::Steps, window, cx));
            picker.update(cx, |picker, cx| picker.suggest(usual.clone(), cx));
            picker.focus_handle(cx).focus(window, cx);
            let hint = cx.text("flows.suggest.goal");
            let goal = cx.new(|cx| InputState::new(window, cx).placeholder(hint));
            let subscriptions = [
                cx.subscribe(&picker, |_, _, picked: &Picked, cx| {
                    cx.emit(Closed(Some(picked.0.clone())));
                }),
                cx.subscribe(&goal, |this: &mut Self, _, event, cx| match event {
                    InputEvent::PressEnter { .. } => this.ask(cx),
                    InputEvent::Change => cx.notify(),
                    _ => {}
                }),
            ];
            cx.work(
                |api| {
                    let path = "/workspace-api/capabilities?availability=automation.step.suggest";
                    api.get::<Value>(path)
                },
                |this, answer, cx| {
                    let state = answer.unwrap_or_default();
                    this.may_ask = state[0]["availability"]["state"] == "ready";
                    cx.notify();
                },
            );
            Self {
                picker,
                goal,
                starter,
                previous,
                usual,
                catalog,
                may_ask: false,
                asks: false,
                busy: false,
                none: false,
                _subscriptions: subscriptions,
            }
        });
        let heard = cx.subscribe_in(&add, window, move |this, _, closed: &Closed, window, cx| {
            let slot = slot.clone();
            this.chosen(closed.0.clone(), slot, window, cx);
        });
        // As long as the picker itself.
        add.update(cx, |_, cx| cx.on_release(move |_, _| drop(heard)).detach());
        add
    }

    fn ask(&mut self, cx: &mut Context<Self>) {
        let goal = self.goal.read(cx).value().trim().to_owned();
        if goal.is_empty() || self.busy {
            return;
        }
        self.busy = true;
        self.none = false;
        cx.notify();
        let ask = json!({
            "goal": goal.chars().take(500).collect::<String>(),
            "starter": self.starter,
            "previous": self.previous,
        });
        cx.call::<crate::flow::Plain<StepSuggest>>(ask, |this, answer, cx| {
            this.busy = false;
            let answer = answer.unwrap_or_default();
            let found = answer["suggestions"].as_array().into_iter().flatten();
            let entries = this.catalog.read(cx).entries.clone();
            let found = found.filter_map(|one| {
                let id = one["id"].as_str()?;
                let known = entries.iter().find(|entry| entry.id == id)?;
                known.is_ready().then(|| Suggested {
                    id: id.to_owned(),
                    reason: one["reason"].as_str().unwrap_or_default().to_owned().into(),
                    list: None,
                })
            });
            let found: Vec<_> = found.collect();
            this.none = found.is_empty();
            let shown = if this.none { this.usual.clone() } else { found };
            this.picker
                .update(cx, |picker, cx| picker.suggest(shown, cx));
            cx.notify();
        });
    }

    fn turn(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.asks = !self.asks;
        self.none = false;
        if self.asks {
            self.goal.focus_handle(cx).focus(window, cx);
        } else {
            let usual = self.usual.clone();
            self.picker
                .update(cx, |picker, cx| picker.suggest(usual, cx));
            self.picker.focus_handle(cx).focus(window, cx);
        }
        cx.notify();
    }
}

impl Editor {
    fn chosen(
        &mut self,
        entry: Option<crate::catalog::Entry>,
        slot: Slot,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.adding = None;
        self.chart.update(cx, |chart, cx| chart.insert_at(None, cx));
        let step = entry
            .as_ref()
            .and_then(|entry| step_of(&self.definition, entry, cx));
        let Some((entry, (name, task))) = entry.zip(step) else {
            return cx.notify();
        };
        self.catalog
            .update(cx, |catalog, cx| catalog.used(&entry.id, cx));
        let mut added = None;
        self.change(
            "",
            |definition| added = tree::insert(definition, &slot, &name, task),
            cx,
        );
        if let Some(added) = added {
            self.reveal(&added, window, cx);
        }
    }
}

impl Render for Add {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let ask = self.may_ask.then(|| {
            let label = if self.asks {
                "flows.suggest.browse"
            } else {
                "flows.suggest.ask"
            };
            Button::new("suggest")
                .outline()
                .label(cx.text(label))
                .on_click(cx.listener(|this, _, window, cx| this.turn(window, cx)))
                .named("suggest")
        });
        let close = icon_button("close-add", "close", cx.text("flows.add.close"))
            .on_click(cx.listener(|_, _, _, cx| cx.emit(Closed(None))));
        let empty = self.goal.read(cx).value().trim().is_empty();
        let goal = self.asks.then(|| {
            let send = Button::new("send-goal")
                .outline()
                .loading(self.busy)
                .disabled(empty || self.busy)
                .label(cx.text(if self.busy {
                    "flows.suggest.pending"
                } else {
                    "flows.suggest.send"
                }))
                .on_click(cx.listener(|this, _, _, cx| this.ask(cx)));
            column()
                .flex_none()
                .gap(px(6.))
                .px(px(16.))
                .pb(px(10.))
                .child(
                    row()
                        .gap(px(6.))
                        .child(typed("goal", &self.goal).flex_1())
                        .child(send.named("send-goal")),
                )
                .child(quiet(cx.text("flows.suggest.notice"), cx))
                .when(self.none, |form| {
                    form.child(div().child(cx.text("flows.suggest.fallback")))
                })
        });
        column()
            .size_full()
            .on_key_down(cx.listener(|_, event: &gpui::KeyDownEvent, _, cx| {
                if event.keystroke.key == "escape" {
                    cx.stop_propagation();
                    cx.emit(Closed(None));
                }
            }))
            .child(
                row()
                    .flex_none()
                    .h(px(56.))
                    .px(px(16.))
                    .gap(px(8.))
                    .border_b_1()
                    .border_color(paint.outline_variant)
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(16.))
                            .font_weight(FontWeight::MEDIUM)
                            .child(cx.text("flows.add.title")),
                    )
                    .children(ask)
                    .child(div().relative().child(close).named("close-add")),
            )
            .children(goal)
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .px(px(12.))
                    .pt(px(10.))
                    .child(self.picker.clone()),
            )
            .named(SharedString::from("add-step"))
    }
}
