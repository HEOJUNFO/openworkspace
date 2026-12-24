//! What starts the flow: a person with the values it asks for, a schedule, an event, a webhook, or the agent of the
//! flow's owner.

use super::{
    Editor,
    form::{hint, labeled, link, wrong},
    text::{Kind, Line},
};
use crate::{
    library::Zone,
    model::schedule::{self, CHAT_MESSAGE, OCCURRENCE_DUE, OWN_MENTION, Start, TABLE_RECORD},
    picker::{Picked, Picker, What},
    words,
};
use gpui::{AppContext, Context, Div, SharedString, Window, div, prelude::*, px};
use gpui_component::{Disableable, WindowExt, checkbox::Checkbox};
use ows_ui::{
    Named, Words,
    parts::{column, icon_button, row},
};
use serde_json::{Map, Value, json};

/// Where the agent's condition is kept beside the events it watches.
pub const AGENT: &str = "agentStarter";
/// The document of the values a person is asked for.
const ASKED: &str = "/input/schema/document";
const KINDS: [&str; 3] = ["string", "number", "boolean"];

impl Editor {
    pub(super) fn starter_panel(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let start = Start::of(&self.definition);
        let event = schedule::event(&self.definition).map(str::to_owned);
        let place = |start: Start| {
            let at = Start::ALL.iter().position(|one| *one == start);
            at.unwrap_or_default().to_string()
        };
        let options = Start::ALL.map(|one| (place(one), cx.text(one.label())));
        let choice = self.select(
            "starter-kind",
            options.to_vec(),
            &place(start),
            cx,
            |this, chosen, window, cx| {
                let at: usize = chosen.parse().unwrap_or_default();
                let next = Start::ALL.get(at).copied().unwrap_or(Start::ByHand);
                if next == Start::Event {
                    return this.choose_event(window, cx, |this, event, cx| {
                        this.start_on(event, cx);
                    });
                }
                if next == Start::of(&this.definition) {
                    return;
                }
                let zone = cx.time_zone();
                this.change(
                    "",
                    |definition| schedule::choose(definition, next, None, &zone),
                    cx,
                );
                this.webhook = None;
            },
        );
        let mut field = labeled(cx.text("flows.panel.starterKind"), choice, cx);
        if let Some(event) = &event {
            let known = self.catalog.read(cx).event(event).cloned();
            let description = known.as_ref().map(|known| known.description.as_str());
            let name = words::of_event(event, description, cx);
            let change = link("change-event", "edit", cx.text("flows.catalog.changeEvent"));
            let change = change.on_click(cx.listener(|this, _, window, cx| {
                this.choose_event(window, cx, |this, event, cx| this.start_on(event, cx));
            }));
            field = field.child(div().child(name)).children(
                self.is_editable()
                    .then(|| row().child(change.named("change-event"))),
            );
            if let Some(known) = &known {
                let label = cx.text("flows.panel.eventDetails");
                let (head, open) = self.disclosure("details", label, cx);
                let (summary, in_english) =
                    words::event_details(&known.r#type, &known.description, cx);
                field = field.child(head).when(open, |field| {
                    field
                        .child(hint(summary, cx))
                        .child(crate::draw::code(known.r#type.clone(), cx))
                });
                if let Some(words) = in_english.filter(|_| open) {
                    let label = cx.text("flows.panel.technicalDetails");
                    let (head, open) = self.disclosure("technical", label, cx);
                    field = field.child(head).children(open.then(|| hint(words, cx)));
                }
            }
        }
        if start == Start::Timed {
            field = field.child(hint(words::schedule(&self.definition, cx), cx));
        }
        let problem = self.starts_wrong();
        let field = field.children(problem.map(|problem| wrong(problem, cx)));
        let form = column().w_full().gap(px(16.)).child(field);
        match (start, event.as_deref()) {
            (Start::ByHand, _) => form
                .child(self.asked(window, cx))
                .child(self.offer(window, cx)),
            (Start::Timed, _) => form.child(self.timing(window, cx)),
            (Start::Agent, _) => form.child(self.judged(window, cx)),
            (Start::Webhook, _) => form.child(self.webhook_panel(window, cx)),
            (Start::Event, Some(TABLE_RECORD)) => form.child(self.on_table(window, cx)),
            (Start::Event, Some(CHAT_MESSAGE)) => form.child(self.on_message(window, cx)),
            (Start::Event, Some(OWN_MENTION)) => form.child(self.on_mention(window, cx)),
            (Start::Event, Some(OCCURRENCE_DUE)) => form.child(self.on_meeting(window, cx)),
            (Start::Event, Some(kind)) if crate::catalog::is_sheet_range(kind) => {
                form.child(self.on_range(window, cx))
            }
            (Start::Event, Some(kind)) if crate::catalog::is_folder_item(kind) => {
                form.child(self.on_folder(window, cx))
            }
            (Start::Event, Some(kind)) if crate::catalog::is_reaction(kind) => {
                form.child(self.on_reaction(window, cx))
            }
            (Start::Event, Some(kind)) => form.child(self.event_fields(kind, window, cx)),
            (Start::Event, None) => form,
        }
    }

    /// The first problem of what starts the flow.
    fn starts_wrong(&self) -> Option<SharedString> {
        let places = [
            "/schedule",
            "/input",
            "/document/metadata/schedule",
            "/document/metadata/agentStarter",
            "/document/metadata/incomingWebhook",
            "/document/metadata/chatMessage",
            "/document/metadata/ownMention",
        ];
        let findings = self.findings.iter().flatten();
        let mut findings = findings.filter(|finding| {
            let mut places = places.iter();
            places.any(|place| finding.pointer.starts_with(place))
        });
        let finding = findings.next()?;
        Some(format!("{} {}", finding.message, finding.fix).into())
    }

    fn start_on(&mut self, event: String, cx: &mut Context<Self>) {
        if schedule::event(&self.definition) == Some(event.as_str()) {
            return;
        }
        let zone = cx.time_zone();
        self.change(
            "",
            |definition| schedule::choose(definition, Start::Event, Some(&event), &zone),
            cx,
        );
        self.webhook = None;
    }

    /// Chooses an event out of the workspace's own list, in a dialog.
    pub(super) fn choose_event(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        chosen: impl Fn(&mut Self, String, &mut Context<Self>) + 'static,
    ) {
        let catalog = self.catalog.clone();
        let picker = cx.new(|cx| Picker::new(catalog, What::Events, window, cx));
        let heard = cx.subscribe_in(
            &picker,
            window,
            move |this, _, picked: &Picked, window, cx| {
                window.close_dialog(cx);
                chosen(this, picked.0.id.clone(), cx);
            },
        );
        // Listened to for as long as the dialog is open.
        let heard = std::rc::Rc::new(heard);
        window.open_dialog(cx, move |dialog, _, cx| {
            let _heard = heard.clone();
            dialog
                .w(px(720.))
                .title(cx.text("flows.catalog.event"))
                .child(div().h(px(520.)).child(picker.clone()))
        });
    }

    /// A box to tick, named by its label for a tour.
    pub(super) fn tick(
        &self,
        name: impl Into<SharedString>,
        label: SharedString,
        on: bool,
        cx: &mut Context<Self>,
        change: impl Fn(&mut Self, bool, &mut Context<Self>) + 'static,
    ) -> Div {
        let name = name.into();
        let tick = Checkbox::new(name.clone())
            .checked(on)
            .label(label)
            .disabled(!self.is_editable())
            .on_click(cx.listener(move |this, on: &bool, _, cx| change(this, *on, cx)));
        div().relative().child(tick).named(name)
    }

    /// A line of plain text that is kept somewhere of its own. Nothing is what an empty line says.
    pub(super) fn plain(
        &mut self,
        line: Line,
        window: &mut Window,
        cx: &mut Context<Self>,
        write: impl Fn(&mut Self, String, &mut Context<Self>) + 'static,
    ) -> Div {
        self.typed(
            line,
            move |this, value, cx| {
                let text = match value {
                    Some(Value::String(text)) => text,
                    Some(value) => value.to_string(),
                    None => String::new(),
                };
                write(this, text, cx);
            },
            window,
            cx,
        )
    }

    /// The values the flow asks for, and which of them it needs.
    fn questions(&self) -> (Map<String, Value>, Vec<String>) {
        let document = self.at(ASKED);
        let fields = document["properties"].as_object().cloned();
        let required = document["required"].as_array().into_iter().flatten();
        let required = required.filter_map(|name| name.as_str().map(str::to_owned));
        (fields.unwrap_or_default(), required.collect())
    }

    /// The form of those values. What it changes is found by its place: a name that is still typed is written when
    /// the field is left, which opening a menu does.
    fn asked(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let (fields, required) = self.questions();
        let editable = self.is_editable();
        let mut form = column()
            .w_full()
            .gap(px(12.))
            .child(hint(cx.text("flows.panel.valuesLead"), cx));
        for (at, (name, schema)) in fields.iter().enumerate() {
            let key = format!("value {at}");
            let doubled = format!("double {key}");
            let is_double = self.manual.contains_key(&doubled);
            let (all, needed, before) = (fields.clone(), required.clone(), name.clone());
            let named = self.typed(
                Line::new(&key, Kind::Name, name.clone().into())
                    .hint(cx.text("flows.panel.valueName")),
                move |this, next, cx| {
                    let next = next.as_ref().and_then(Value::as_str).unwrap_or_default();
                    let next = next.trim().to_owned();
                    if next.is_empty() || all.contains_key(&next) {
                        this.manual.insert(doubled.clone(), String::new());
                        return cx.notify();
                    }
                    this.manual.remove(&doubled);
                    let rename = |name: &String| match *name == before {
                        true => next.clone(),
                        false => name.clone(),
                    };
                    let renamed = all.iter().map(|(name, kept)| (rename(name), kept.clone()));
                    let needed: Vec<_> = needed.iter().map(rename).collect();
                    this.ask(renamed.collect(), &needed, cx);
                },
                window,
                cx,
            );
            let kinds = KINDS.map(|kind| {
                let label = cx.text(&format!("flows.type.{kind}"));
                (kind.to_owned(), label)
            });
            let kind = crate::model::variables::types(schema);
            let kind = kind.first().copied().unwrap_or("string").to_owned();
            let kind = self.select(
                format!("kind {at}"),
                kinds.to_vec(),
                &kind,
                cx,
                move |this, kind, _, cx| {
                    let (mut all, needed) = this.questions();
                    let Some(field) = all.values_mut().nth(at) else {
                        return;
                    };
                    if !field.is_object() {
                        *field = json!({});
                    }
                    field["type"] = kind.into();
                    this.ask(all, &needed, cx);
                },
            );
            let must = self.tick(
                format!("required {at}"),
                cx.text("flows.panel.required"),
                required.contains(name),
                cx,
                move |this, on, cx| {
                    let (all, mut needed) = this.questions();
                    let Some(of) = all.keys().nth(at).cloned() else {
                        return;
                    };
                    needed.retain(|name| *name != of);
                    needed.extend(on.then_some(of));
                    this.ask(all, &needed, cx);
                },
            );
            let words = [("name", name.clone().into())];
            let label = cx.text_with("flows.panel.removeField", &words);
            let drop = icon_button(SharedString::from(format!("drop {at}")), "close", label);
            let drop = drop.on_click(cx.listener(move |this, _, _, cx| {
                let (mut all, needed) = this.questions();
                if let Some(of) = all.keys().nth(at).cloned() {
                    all.shift_remove(&of);
                    this.ask(all, &needed, cx);
                }
            }));
            form = form.child(
                column()
                    .gap(px(6.))
                    .child(
                        row()
                            .gap(px(6.))
                            .child(named.flex_1())
                            .child(kind)
                            .children(
                                editable.then(|| {
                                    div().relative().child(drop).named(format!("drop {at}"))
                                }),
                            ),
                    )
                    .child(must)
                    .children(is_double.then(|| wrong(cx.text("flows.panel.duplicateName"), cx))),
            );
        }
        if !editable {
            return form;
        }
        let add = link("add-value", "add", cx.text("flows.panel.addValue"));
        let add = add.on_click(cx.listener(|this, _, _, cx| {
            let (mut all, required) = this.questions();
            let mut number = all.len() + 1;
            while all.contains_key(&format!("value{number}")) {
                number += 1;
            }
            all.insert(format!("value{number}"), json!({ "type": "string" }));
            this.ask(all, &required, cx);
        }));
        form.child(row().child(add.named("add-value")))
    }

    fn ask(&mut self, fields: Map<String, Value>, required: &[String], cx: &mut Context<Self>) {
        let input = schedule::fields(fields, required);
        self.put("/input", Some(input), cx);
    }

    /// Whether other agents may start it, and what they are told it does.
    fn offer(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        const OFFER: &str = "/document/metadata/agent";
        const SAID: &str = "/document/metadata/agent/description";
        let offered = self.at(OFFER);
        let on = offered["offered"] == true;
        let said = offered["description"].clone();
        let tick = {
            let said = said.clone();
            self.tick(
                "offer",
                cx.text("flows.agent.offer"),
                on,
                cx,
                move |this, on, cx| {
                    // What was written about it stays for the day it is offered again.
                    let mut next = json!({ "offered": on });
                    let said = said.as_str().filter(|said| !said.is_empty());
                    if let Some(said) = said {
                        next["description"] = said.into();
                    }
                    this.put(OFFER, (on || said.is_some()).then_some(next), cx);
                },
            )
        };
        let form = column()
            .w_full()
            .gap(px(8.))
            .child(tick)
            .child(hint(cx.text("flows.agent.offerHint"), cx));
        if !on {
            return form;
        }
        let line = Line::new("offer-description", Kind::Plain, said);
        let typed = self.plain(line, window, cx, |this, text, cx| {
            let text: String = text.chars().take(1000).collect();
            this.put(SAID, (!text.is_empty()).then(|| text.into()), cx);
        });
        form.child(labeled(cx.text("flows.agent.description"), typed, cx))
    }

    /// The agent decides: the condition in words, what makes it look, and how long it may take to choose a time.
    fn judged(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        const CONDITION: &str = "/document/metadata/agentStarter/condition";
        const WINDOW: &str = "/document/metadata/agentStarter/window";
        const WATCHED: &str = "/schedule/on/any";
        let editable = self.is_editable();
        let line = Line::new("condition", Kind::Plain, self.at(CONDITION))
            .hint(cx.text("flows.agentStarter.conditionPlaceholder"));
        let condition = self.plain(line, window, cx, |this, text, cx| {
            this.put(CONDITION, Some(text.into()), cx);
        });
        let mut form = column()
            .w_full()
            .gap(px(16.))
            .child(hint(cx.text("flows.agentStarter.lead"), cx))
            .child(labeled(
                cx.text("flows.agentStarter.condition"),
                condition,
                cx,
            ));
        let watched = self.at(WATCHED).as_array().cloned().unwrap_or_default();
        let mut watches = column().gap(px(10.));
        for (at, one) in watched.iter().enumerate() {
            let filter = &one["with"];
            let kind = filter["type"].as_str().unwrap_or_default().to_owned();
            let name = match kind.as_str() {
                "" => cx.text("flows.agentStarter.chooseEvent"),
                kind => {
                    let known = self.catalog.read(cx).event(kind).cloned();
                    let said = known.as_ref().map(|known| known.description.as_str());
                    words::of_event(kind, said, cx)
                }
            };
            let id = format!("watch {at}");
            let choose =
                link(id.clone(), "bolt", name).on_click(cx.listener(move |this, _, window, cx| {
                    this.choose_event(window, cx, move |this, event, cx| {
                        let place = format!("{WATCHED}/{at}");
                        let next = json!({ "with": { "type": event } });
                        this.put(&place, Some(next), cx);
                    });
                }));
            let key = format!("subject {at}");
            let line = Line::new(&key, Kind::Plain, filter["subject"].clone())
                .hint(cx.text("flows.agentStarter.subjectPlaceholder"));
            let subject = self.plain(line, window, cx, move |this, text, cx| {
                let place = format!("{WATCHED}/{at}/with/subject");
                this.put(&place, (!text.is_empty()).then(|| text.into()), cx);
            });
            let id_drop = SharedString::from(format!("unwatch {at}"));
            let label = cx.text("flows.agentStarter.removeWatch");
            let drop = icon_button(id_drop.clone(), "close", label).on_click(cx.listener(
                move |this, _, _, cx| {
                    let mut all = this.at(WATCHED).as_array().cloned().unwrap_or_default();
                    if at < all.len() {
                        all.remove(at);
                    }
                    this.put(WATCHED, Some(all.into()), cx);
                },
            ));
            watches =
                watches.child(
                    column()
                        .gap(px(4.))
                        .child(row().justify_between().child(choose.named(id)).children(
                            editable.then(|| div().relative().child(drop).named(id_drop)),
                        ))
                        .child(subject),
                );
        }
        let add = link("add-watch", "add", cx.text("flows.agentStarter.addWatch"));
        let add = add.on_click(cx.listener(|this, _, _, cx| {
            let mut all = this.at(WATCHED).as_array().cloned().unwrap_or_default();
            all.push(json!({ "with": { "type": "" } }));
            this.put(WATCHED, Some(all.into()), cx);
        }));
        let watches = watches.children(editable.then(|| row().child(add.named("add-watch"))));
        form = form.child(labeled(cx.text("flows.agentStarter.watches"), watches, cx));
        let hours = self.at(&format!("{WINDOW}/hours"));
        let line = Line::new("within", Kind::Number, hours)
            .hint(cx.text("flows.agentStarter.windowPlaceholder"));
        let within = self.typed(
            line,
            |this, value, cx| {
                let mut kept = match this.at(WINDOW) {
                    Value::Object(kept) => kept,
                    _ => Map::new(),
                };
                match value {
                    Some(hours) => drop(kept.insert("hours".into(), hours)),
                    None => drop(kept.shift_remove("hours")),
                }
                this.put(WINDOW, (!kept.is_empty()).then(|| kept.into()), cx);
            },
            window,
            cx,
        );
        form.child(
            labeled(cx.text("flows.agentStarter.window"), within, cx)
                .child(hint(cx.text("flows.agentStarter.windowHint"), cx)),
        )
    }
}
