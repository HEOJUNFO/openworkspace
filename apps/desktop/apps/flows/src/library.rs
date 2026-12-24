//! Everything a flow can start on or do here, with what each needs, gives and is used by.

use crate::{
    catalog::{Catalog, Choice, Entry, Made},
    draw::code,
    flow::{self, Flow, Plain},
    model::{schedule::Start, tree},
    picker::{Picked, Picker, What},
    words,
};
use gpui::{
    App, AppContext, Context, Div, Entity, FontWeight, IntoElement, Render, SharedString,
    Subscription, Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable,
    button::{Button, ButtonVariants},
};
use ows_api::automation::{FlowList, TemplateList};
use ows_ui::{
    Calls, Named, Paints, Route, Words, open,
    parts::{chip, column, empty, quiet, row, symbol, toast_problem},
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};

/// What uses a capability or an event: `(id, name)` of each flow or template.
type Uses = Vec<(String, SharedString, HashSet<String>)>;

pub struct Library {
    catalog: Entity<Catalog>,
    picker: Entity<Picker>,
    entry: Option<Entry>,
    flows: Option<Uses>,
    templates: Uses,
    /// What the caller's token must hold for each capability.
    scopes: HashMap<String, String>,
    technical: bool,
    busy: bool,
    _subscriptions: [Subscription; 2],
}

impl Library {
    pub fn new(catalog: Entity<Catalog>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let picker = cx.new(|cx| Picker::new(catalog.clone(), What::Library, window, cx));
        let picked = cx.subscribe(&picker, |this, _, picked: &Picked, cx| {
            this.entry = Some(picked.0.clone());
            this.technical = false;
            this.learn(cx);
            cx.notify();
        });
        let again = |this: &mut Self, cx: &mut Context<Self>| {
            if this.flows.is_some() {
                this.read_flows(cx);
            }
        };
        let changed = flow::follow(None, again, cx);
        Self {
            catalog,
            picker,
            entry: None,
            flows: None,
            templates: vec![],
            scopes: HashMap::new(),
            technical: false,
            busy: false,
            _subscriptions: [picked, changed],
        }
    }

    fn read_flows(&mut self, cx: &mut Context<Self>) {
        cx.call::<Plain<FlowList>>(json!({ "format": "document" }), |this, answer, cx| {
            let flows = answer.map(Flow::list).unwrap_or_default();
            let uses = flows.iter().map(|flow| {
                let used = used(&flow.definition, this.catalog.read(cx), cx);
                (flow.id.clone(), flow.name.clone().into(), used)
            });
            this.flows = Some(uses.collect());
            cx.notify();
        });
    }
    /// Reads who uses what and what each asks of a program, once the person looks at one of them.
    fn learn(&mut self, cx: &mut Context<Self>) {
        if self.flows.is_some() {
            return;
        }
        self.flows = Some(vec![]);
        self.read_flows(cx);
        #[derive(Deserialize)]
        struct Known {
            id: String,
            requires: Requires,
        }
        #[derive(Deserialize)]
        struct Requires {
            scopes: Vec<String>,
        }
        cx.work(
            |api| api.get::<Vec<Known>>("/workspace-api/capabilities"),
            |this, answer, cx| {
                let known = answer.unwrap_or_default().into_iter();
                let scopes = known.filter(|one| !one.requires.scopes.is_empty());
                this.scopes = scopes
                    .map(|one| (one.id, one.requires.scopes.join(", ")))
                    .collect();
                cx.notify();
            },
        );
        cx.call::<Plain<TemplateList>>(json!({}), |this, answer, cx| {
            let answer = answer.unwrap_or_default();
            let templates = answer["templates"].as_array().into_iter().flatten();
            let uses = templates.filter_map(|template| {
                let definition = template.get("definition")?;
                let id = template["id"].as_str()?;
                let own = cx.language().text_if(&format!("flows.template.{id}.name"));
                let name = own
                    .unwrap_or_else(|| template["name"].as_str().unwrap_or(id).to_owned().into());
                Some((
                    id.to_owned(),
                    name,
                    used(definition, this.catalog.read(cx), cx),
                ))
            });
            this.templates = uses.collect();
            cx.notify();
        });
    }

    fn create(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(entry) = self.entry.clone().filter(|_| !self.busy) else {
            return;
        };
        self.busy = true;
        let mut definition = flow::empty(&entry.label);
        begin(&mut definition, &entry, cx);
        self.catalog
            .update(cx, |catalog, cx| catalog.used(&entry.id, cx));
        flow::create(
            &definition,
            &entry.label,
            window,
            cx,
            |this: &mut Self, error, window, cx| {
                this.busy = false;
                toast_problem(&error, window, cx);
                cx.notify();
            },
        );
    }

    fn detail(&self, entry: &Entry, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let (function, event) = match &entry.choice {
            Choice::Call(function) => (Some(function.clone()), None),
            Choice::Event(event) => (None, Some(event.clone())),
            Choice::Control(..) => (None, None),
        };
        let (lead, in_english) = match (&function, &event) {
            (Some(function), _) => (
                words::description(&entry.id, &function.description, cx),
                None,
            ),
            (_, Some(event)) => words::event_details(&event.r#type, &event.description, cx),
            _ => (entry.hint.clone(), None),
        };
        let kinds = [
            Some(entry.app.clone()).filter(|app| !app.is_empty()),
            Some(cx.text(entry.sort.label())),
            function
                .as_ref()
                .map(|function| cx.text(&format!("flows.add.effect.{}", function.effect))),
        ];
        let chips = kinds
            .into_iter()
            .flatten()
            .map(|kind| chip(kind, paint.surface_container_high, paint.on_surface_variant));
        let head = |id: &str| div().font_weight(FontWeight::BOLD).child(cx.text(id));
        let refused = function
            .as_ref()
            .filter(|_| !entry.is_ready())
            .map(|function| {
                let why = &function.availability;
                row()
                    .gap(px(8.))
                    .items_start()
                    .text_color(paint.on_surface_variant)
                    .child(symbol("info").size(px(18.)))
                    .child(div().min_w_0().child(words::unavailable(
                        &why.state,
                        why.reason.as_deref(),
                        cx,
                    )))
            });
        let shape =
            |value: &Value| code(serde_json::to_string_pretty(value).unwrap_or_default(), cx);
        let output = function
            .as_ref()
            .map(|one| &one.output)
            .or(event.as_ref().map(|one| &one.data));
        let technical = self.technical.then(|| {
            column()
                .gap(px(8.))
                .child(code(entry.id.clone(), cx))
                .children(in_english.map(|words| quiet(words, cx)))
                .children(function.as_ref().map(|function| {
                    column()
                        .gap(px(4.))
                        .child(head("flows.panel.inputs"))
                        .child(shape(&function.input))
                }))
                .children(output.map(|output| {
                    column()
                        .gap(px(4.))
                        .child(head("flows.panel.availableOutputs"))
                        .child(shape(output))
                }))
        });
        let uses = |of: &Uses| -> Vec<(String, SharedString)> {
            let of = of.iter().filter(|(_, _, used)| used.contains(&entry.id));
            of.map(|(id, name, _)| (id.clone(), name.clone())).collect()
        };
        let flows = self.flows.as_ref().map(uses).unwrap_or_default();
        let templates = uses(&self.templates);
        let count = cx.text_with("flows.catalog.used", &[("count", flows.len().into())]);
        let links = flows.into_iter().map(|(id, name)| {
            let route = Route::of(["flows", "f", &id]);
            div()
                .id(SharedString::from(format!("user {id}")))
                .text_color(paint.primary)
                .cursor_pointer()
                .child(name)
                .on_click(move |_, window, cx| open(route.clone(), window, cx))
        });
        column()
            .gap(px(14.))
            .child(
                row()
                    .gap(px(10.))
                    .child(symbol(entry.icon()).size(px(24.)))
                    .child(
                        div()
                            .min_w_0()
                            .text_size(px(18.))
                            .font_weight(FontWeight::BOLD)
                            .child(entry.label.clone()),
                    ),
            )
            .child(row().flex_wrap().gap(px(6.)).children(chips))
            .child(lead)
            .when(function.is_some(), |detail| {
                let scopes = self.scopes.get(&entry.id).cloned();
                let scopes = scopes.unwrap_or_else(|| cx.text("flows.catalog.accessCheck").into());
                detail.child(quiet(
                    cx.text_with("flows.catalog.access", &[("scopes", scopes.into())]),
                    cx,
                ))
            })
            .children(refused)
            .child(
                row().child(
                    Button::new("create-with")
                        .primary()
                        .loading(self.busy)
                        .disabled(!entry.is_ready())
                        .label(cx.text("flows.catalog.create"))
                        .on_click(cx.listener(|this, _, window, cx| this.create(window, cx)))
                        .named("create-with"),
                ),
            )
            .child(
                column()
                    .gap(px(4.))
                    .child(div().font_weight(FontWeight::BOLD).child(count))
                    .children(links),
            )
            .when(!templates.is_empty(), |detail| {
                let names = templates.into_iter().map(|(_, name)| div().child(name));
                detail.child(
                    column()
                        .gap(px(4.))
                        .child(head("flows.catalog.examples"))
                        .children(names),
                )
            })
            .child(
                row().child(
                    Button::new("technical")
                        .ghost()
                        .icon(symbol(if self.technical {
                            "keyboard_arrow_up"
                        } else {
                            "keyboard_arrow_down"
                        }))
                        .label(cx.text("flows.panel.technicalDetails"))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.technical = !this.technical;
                            cx.notify();
                        }))
                        .named("technical"),
                ),
            )
            .children(technical)
    }
}

/// The capabilities, events and blocks a definition is made of, by their ids.
fn used(definition: &Value, catalog: &Catalog, cx: &App) -> HashSet<String> {
    let mut used = Made::of(definition, catalog, cx).calls;
    if let Some(event) = crate::model::schedule::event(definition) {
        used.insert(event.to_owned());
    }
    let nodes = tree::read(definition);
    for node in tree::walk(&nodes) {
        let block = match &node.kind {
            tree::Kind::Branch(..) => "checkIf",
            tree::Kind::Loop(_) => "loop",
            tree::Kind::Wait => "wait",
            tree::Kind::Listen(event) => {
                used.extend(event.clone());
                "listen"
            }
            tree::Kind::Try(..) => "try",
            tree::Kind::Set if tree::Filter::of(&node.task).is_some() => "filter",
            _ => continue,
        };
        used.insert(block.to_owned());
    }
    used
}

/// The step an entry stands for, with the name it takes in a definition.
pub fn step_of(definition: &Value, entry: &Entry, cx: &App) -> Option<(String, Value)> {
    match &entry.choice {
        Choice::Call(function) => Some(tree::call(definition, &function.name)),
        Choice::Control(control, list) => {
            let (yes, no) = (
                cx.text("flows.panel.yesPath"),
                cx.text("flows.panel.otherwisePath"),
            );
            Some(tree::control(
                definition,
                *control,
                list.as_deref(),
                (&yes, &no),
            ))
        }
        Choice::Event(_) => None,
    }
}

/// Puts what was chosen into an empty flow: its start, or its first step.
fn begin(definition: &mut Value, entry: &Entry, cx: &App) {
    if let Choice::Event(event) = &entry.choice {
        let zone = cx.time_zone();
        crate::model::schedule::choose(definition, Start::Event, Some(&event.r#type), &zone);
    } else if let Some((name, task)) = step_of(definition, entry, cx) {
        tree::insert(definition, &tree::slot(""), &name, task);
    }
}

/// The person's time zone, by its name.
pub trait Zone {
    fn time_zone(&self) -> String;
}
impl Zone for App {
    fn time_zone(&self) -> String {
        use ows_ui::When;
        let name = self.clock().zone.iana_name().map(str::to_owned);
        name.unwrap_or_else(|| "UTC".into())
    }
}

impl Render for Library {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let detail = match self.entry.clone() {
            Some(entry) => self.detail(&entry, cx).into_any_element(),
            None => empty(
                "apps",
                cx.text("flows.catalog.title"),
                Some(cx.text("flows.catalog.search")),
                cx,
            )
            .into_any_element(),
        };
        row()
            .items_stretch()
            .size_full()
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .p(px(20.))
                    .gap(px(14.))
                    .child(
                        div()
                            .text_size(px(22.))
                            .font_weight(FontWeight::BOLD)
                            .child(cx.text("flows.catalog.title")),
                    )
                    .child(div().flex_1().min_h_0().child(self.picker.clone())),
            )
            .child(
                div()
                    .id("entry-details")
                    .w(px(400.))
                    .flex_none()
                    .h_full()
                    .overflow_y_scroll()
                    .p(px(20.))
                    .border_l_1()
                    .border_color(paint.outline_variant)
                    .child(detail),
            )
    }
}
