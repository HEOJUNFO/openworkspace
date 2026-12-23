//! The inputs of a step, each drawn by its schema: choices, numbers, words with variables, lists, and objects with
//! fields of their own. No input is known by name here, so a step a module adds has a form at once.

use super::{Editor, text::Kind, text::Line};
use crate::{
    choose::{Offer, choose},
    model::{
        expression::{Reference, body, is_expression},
        tree::escaped,
        variables::types,
    },
    words,
};
use gpui::{App, Context, Div, SharedString, Window, div, prelude::*, px};
use gpui_component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
    checkbox::Checkbox,
};
use ows_ui::{
    Named, Paints, Words,
    parts::{column, icon_button, quiet, row, symbol},
    pick::choice_button,
};
use serde_json::{Map, Value, json};
use std::rc::Rc;

/// More choices than this are searched in a dialog.
const IN_A_MENU: usize = 12;

/// An input: where the definition keeps it, and what its schema says.
pub struct Field<'a> {
    /// The JSON pointer of its value.
    pub at: String,
    /// Where its words are: the capability, and the fields it is inside of.
    pub parent: Option<String>,
    pub key: &'a str,
    pub schema: &'a Value,
    pub required: bool,
    /// Whether its hints are shown. The fields of a repeated record say theirs once, above.
    pub hinted: bool,
}
impl<'a> Field<'a> {
    pub fn new(at: String, parent: Option<String>, key: &'a str, schema: &'a Value) -> Self {
        Self {
            at,
            parent,
            key,
            schema,
            required: false,
            hinted: true,
        }
    }
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }
    pub fn hinted(mut self, hinted: bool) -> Self {
        self.hinted = hinted;
        self
    }
}

/// A label over a control, as every field of the panel has it.
pub fn labeled(label: impl Into<SharedString>, control: impl IntoElement, cx: &App) -> Div {
    column()
        .w_full()
        .gap(px(6.))
        .child(
            div()
                .text_size(px(13.))
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(cx.paint().on_surface)
                .child(label.into()),
        )
        .child(control)
}
pub fn hint(text: impl Into<SharedString>, cx: &App) -> Div {
    quiet(text.into(), cx).w_full().text_size(px(12.))
}
pub fn wrong(text: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .w_full()
        .text_size(px(12.))
        .text_color(cx.paint().error)
        .child(text.into())
}
/// A plain button in the flow of a form.
pub fn link(
    name: impl Into<SharedString>,
    icon: &'static str,
    label: impl Into<SharedString>,
) -> Button {
    Button::new(name.into())
        .ghost()
        .small()
        .icon(symbol(icon).size(px(16.)))
        .label(label.into())
}

/// The variable a value is, where it is nothing else.
pub fn reference(value: &Value) -> Option<Reference> {
    let text = value.as_str().filter(|text| is_expression(text))?;
    Reference::read(body(text))
}
pub fn of_reference(reference: &Reference) -> Value {
    crate::model::expression::written(&reference.written()).into()
}

impl Editor {
    /// The first error the checks found in a place of the definition.
    pub(super) fn problem_at(&self, pointer: &str, cx: &App) -> Option<Div> {
        let inside = format!("{pointer}/");
        let found = self.findings.iter().flatten().find(|finding| {
            finding.error && (finding.pointer == pointer || finding.pointer.starts_with(&inside))
        })?;
        Some(wrong(format!("{} {}", found.message, found.fix), cx).named("problem"))
    }

    /// A choice among a few in a menu, or among many in a dialog that is searched.
    pub(super) fn select(
        &self,
        name: impl Into<SharedString>,
        options: Vec<(String, SharedString)>,
        current: &str,
        cx: &mut Context<Self>,
        chosen: impl Fn(&mut Self, String, &mut Window, &mut Context<Self>) + 'static,
    ) -> Div {
        let name = name.into();
        let label = options
            .iter()
            .find(|(value, _)| value == current)
            .map_or_else(|| cx.text("flows.panel.choose"), |(_, label)| label.clone());
        if !self.is_editable() {
            return div().child(label);
        }
        let view = cx.entity();
        let chosen = Rc::new(chosen);
        let chosen = move |value: String, window: &mut Window, cx: &mut App| {
            view.update(cx, |this, cx| chosen(this, value, window, cx));
        };
        if options.len() <= IN_A_MENU {
            let known = options.iter().any(|(value, _)| value == current);
            let mut options = options;
            if !known {
                options.insert(0, (current.to_owned(), label));
            }
            return div().child(choice_button(name, &current.to_owned(), options, chosen));
        }
        let offers = options;
        div()
            .relative()
            .max_w_full()
            .child(
                Button::new(name.clone())
                    .outline()
                    .max_w_full()
                    .label(label)
                    .dropdown_caret(true)
                    .on_click(move |_, window, cx| {
                        let offers = offers
                            .iter()
                            .map(|(value, label)| Offer::new(value, label.clone()))
                            .collect();
                        let title = cx.text("flows.panel.choose");
                        choose(title, offers, chosen.clone(), window, cx);
                    }),
            )
            .named(name)
    }

    /// A line that opens and closes what stands under it.
    pub(super) fn disclosure(
        &self,
        name: &str,
        label: SharedString,
        cx: &mut Context<Self>,
    ) -> (Div, bool) {
        let open = self.manual.contains_key(name);
        let id = SharedString::from(name.to_owned());
        let icon = if open {
            "keyboard_arrow_up"
        } else {
            "keyboard_arrow_down"
        };
        let key = name.to_owned();
        let button = link(id.clone(), icon, label).on_click(cx.listener(move |this, _, _, cx| {
            if this.manual.remove(&key).is_none() {
                this.manual.insert(key.clone(), String::new());
            }
            cx.notify();
        }));
        (row().child(button.named(id)), open)
    }

    /// Words with variables in them, and the button that puts one in.
    pub(super) fn words(
        &mut self,
        at: &str,
        schema: &Value,
        placeholder: Option<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let value = self.at(at);
        let place = at.to_owned();
        self.words_of(
            at,
            value,
            schema,
            placeholder,
            move |this, value, cx| this.put(&place, value, cx),
            window,
            cx,
        )
    }
    #[allow(clippy::too_many_arguments)]
    pub(super) fn words_of(
        &mut self,
        key: &str,
        value: Value,
        schema: &Value,
        placeholder: Option<SharedString>,
        write: impl Fn(&mut Self, Option<Value>, &mut Context<Self>) + Clone + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let computed = !value.is_null() && crate::model::expression::pieces(&value).is_none();
        let mut line = Line::new(key, Kind::Words, value);
        line.hint = placeholder;
        let clear = write.clone();
        let typed = self.typed(line, write, window, cx);
        let line = row().w_full().gap(px(4.)).child(typed.flex_1());
        if computed {
            // A computation is shown as it is written, and can only be replaced as a whole.
            let button = link(
                format!("clear {key}"),
                "close",
                cx.text("flows.panel.clear"),
            );
            let button = button.on_click(cx.listener(move |this, _, _, cx| {
                clear(this, Some("".into()), cx);
            }));
            return line.child(button);
        }
        line.children(self.insert(key, schema, cx))
    }

    /// One input with its label, its hints and what is wrong with it.
    pub(super) fn field(
        &mut self,
        field: Field,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let Field {
            at,
            parent,
            key,
            schema,
            required,
            hinted,
        } = field;
        let parent = parent.as_deref();
        let path = parent.map(|parent| format!("{parent}.{key}"));
        let path = path.as_deref();
        let asks = parent == Some(crate::catalog::ASK);
        let approvers = asks && key == "approvers";
        let label = if asks && key == "timeoutSeconds" {
            cx.text("flows.panel.replyWithin")
        } else if parent == Some("office.tool.result") && key == "id" {
            cx.text("flows.drive.task")
        } else {
            words::label(path, key, cx)
        };
        let mark = if required { " *" } else { "" };
        let mut hints = column().gap(px(4.));
        if approvers {
            hints = hints.child(hint(cx.text("flows.panel.approversHint"), cx));
        } else if hinted {
            for (part, own, path) in hints_of(schema, path) {
                let text = words::of_input(path.as_deref(), part, &own, cx);
                hints = hints.child(hint(text, cx));
            }
            hints = hints.children(self.guide(&at, path, schema, cx));
        }
        let control = if approvers {
            self.approvers(&at, schema, window, cx)
        } else if asks && key == "timeoutSeconds" {
            self.reply_within(&at, schema, window, cx)
        } else {
            self.control(&at, path, schema, window, cx)
        };
        let problem = self.problem_at(&at, cx);
        labeled(format!("{label}{mark}"), hints, cx)
            .child(control)
            .children(problem)
    }

    /// What a field is filled in with, by the kinds of value its schema takes.
    pub(super) fn control(
        &mut self,
        at: &str,
        path: Option<&str>,
        schema: &Value,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let value = self.at(at);
        let kinds = types(schema);
        let takes = |kind: &str| kinds.contains(&kind);
        let words = takes("string") || kinds.is_empty();
        let place = at.to_owned();
        if let Some(reference) = reference(&value).filter(|_| {
            words::choices(schema).is_some() || !words || takes("array") || takes("object")
        }) {
            return self.chip(at, &reference, cx, move |this, _, cx| {
                this.put(&place, None, cx);
            });
        }
        if let Some(choices) = words::choices(schema) {
            return self.choices(at, path, choices, &value, schema, cx);
        }
        let of_items = words::choices(&schema["items"]).filter(|_| path.is_some());
        if let Some(choices) = of_items
            && let Some(chosen) = listed(&value)
            && chosen.iter().all(|one| choices.contains(one))
        {
            return self.checks(at, path, choices, chosen, schema, cx);
        }
        if (takes("number") || takes("integer")) && !words {
            let place = place.clone();
            let number = self.typed(
                Line::new(at, Kind::Number, value),
                move |this, value, cx| this.put(&place, value, cx),
                window,
                cx,
            );
            return row()
                .gap(px(4.))
                .child(number.w(px(180.)))
                .children(self.whole(at, schema, cx));
        }
        if takes("boolean") && !words {
            let options = vec![
                (String::new(), cx.text("flows.panel.choose")),
                ("true".into(), cx.text("flows.panel.yes")),
                ("false".into(), cx.text("flows.panel.no")),
            ];
            let current = value.as_bool().map(|yes| yes.to_string());
            let current = current.unwrap_or_default();
            let choice = self.select(
                at.to_owned(),
                options,
                &current,
                cx,
                move |this, value, _, cx| {
                    let value = (!value.is_empty()).then(|| Value::Bool(value == "true"));
                    this.put(&place, value, cx);
                },
            );
            return row()
                .gap(px(4.))
                .child(choice)
                .children(self.whole(at, schema, cx));
        }
        if takes("object") {
            return self.object(at, path, schema, true, window, cx);
        }
        if takes("array") {
            let plain = schema["items"]["type"] == "string" || schema["items"].is_null();
            return match listed(&value).filter(|_| plain) {
                Some(items) => self.list(at, items, schema, window, cx),
                None => self.json(at, schema, window, cx),
            };
        }
        self.words(at, schema, None, window, cx)
    }

    /// The button that makes a variable the whole value.
    pub(super) fn whole(&self, at: &str, schema: &Value, cx: &mut Context<Self>) -> Option<Div> {
        let place = at.to_owned();
        self.variable(at, schema, true, cx, move |this, reference, _, cx| {
            this.put(&place, Some(of_reference(&reference)), cx);
        })
    }

    fn choices(
        &self,
        at: &str,
        path: Option<&str>,
        choices: Vec<Value>,
        value: &Value,
        schema: &Value,
        cx: &mut Context<Self>,
    ) -> Div {
        let written = |choice: &Value| match choice {
            Value::String(text) => text.clone(),
            other => other.to_string(),
        };
        let mut options = vec![(String::new(), cx.text("flows.panel.choose"))];
        options.extend(
            choices
                .iter()
                .map(|choice| (written(choice), words::option(path, choice, cx))),
        );
        // Nothing chosen is not the same as the choice of nothing.
        let is_set = self.definition.pointer(at).is_some();
        let current = if is_set {
            written(value)
        } else {
            String::new()
        };
        let place = at.to_owned();
        let choice = self.select(
            at.to_owned(),
            options,
            &current,
            cx,
            move |this, value, _, cx| {
                let value = choices.iter().find(|choice| written(choice) == value);
                this.put(&place, value.cloned(), cx);
            },
        );
        row()
            .gap(px(4.))
            .child(choice)
            .children(self.whole(at, schema, cx))
    }

    fn checks(
        &self,
        at: &str,
        path: Option<&str>,
        choices: Vec<Value>,
        chosen: Vec<Value>,
        schema: &Value,
        cx: &mut Context<Self>,
    ) -> Div {
        let mut boxes = column().gap(px(6.));
        for choice in choices {
            let (place, on) = (at.to_owned(), chosen.contains(&choice));
            let label = words::option(path, &choice, cx);
            let name = SharedString::from(format!("{at} {}", choice.as_str().unwrap_or_default()));
            let chosen = chosen.clone();
            let check = Checkbox::new(name.clone())
                .checked(on)
                .label(label)
                .disabled(!self.is_editable())
                .on_click(cx.listener(move |this, on: &bool, _, cx| {
                    let mut next: Vec<_> = chosen
                        .iter()
                        .filter(|one| **one != choice)
                        .cloned()
                        .collect();
                    next.extend(on.then(|| choice.clone()));
                    this.put(&place, (!next.is_empty()).then(|| next.into()), cx);
                }));
            boxes = boxes.child(div().relative().child(check).named(name));
        }
        boxes.children(self.whole(at, schema, cx))
    }

    /// A list of texts, one under the other.
    fn list(
        &mut self,
        at: &str,
        items: Vec<Value>,
        schema: &Value,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let mut rows = column().w_full().gap(px(6.));
        let none = Value::Null;
        for place in 0..items.len() {
            let item = format!("{at}/{place}");
            let typed = self.words(&item, &none, None, window, cx);
            rows = rows.child(
                row()
                    .gap(px(4.))
                    .child(typed.flex_1())
                    .children(self.take_away(&item, cx.text("flows.panel.removeItem"), cx)),
            );
        }
        let (place, next) = (at.to_owned(), format!("{at}/{}", items.len()));
        let add = self.is_editable().then(|| {
            let name = format!("add {at}");
            link(name.clone(), "add", cx.text("flows.panel.addItem"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    if this.at(&place).is_array() {
                        this.put(&next, Some("".into()), cx);
                    } else {
                        this.put(&place, Some(json!([""])), cx);
                    }
                }))
                .named(name)
        });
        rows.child(
            row()
                .gap(px(4.))
                .children(add)
                .children(self.whole(at, schema, cx)),
        )
    }
    pub(super) fn take_away(
        &self,
        at: &str,
        label: SharedString,
        cx: &mut Context<Self>,
    ) -> Option<impl IntoElement + use<>> {
        let place = at.to_owned();
        let name = SharedString::from(format!("remove {at}"));
        self.is_editable().then(|| {
            icon_button(name.clone(), "close", label)
                .on_click(cx.listener(move |this, _, _, cx| this.put(&place, None, cx)))
                .named(name)
        })
    }

    /// A value the form has no better field for, as JSON.
    pub(super) fn json(
        &mut self,
        at: &str,
        schema: &Value,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let (value, place) = (self.at(at), at.to_owned());
        let typed = self.typed(
            Line::new(at, Kind::Json, value),
            move |this, value, cx| this.put(&place, value, cx),
            window,
            cx,
        );
        let half = self.is_half(at, cx);
        column()
            .w_full()
            .gap(px(4.))
            .child(
                row()
                    .gap(px(4.))
                    .child(typed.flex_1())
                    .children(self.whole(at, schema, cx)),
            )
            .children(half.then(|| wrong(cx.text("flows.panel.notJson"), cx)))
    }

    /// The fields of an object: those its schema names, and rows of a name and a value where it takes any.
    pub(super) fn object(
        &mut self,
        at: &str,
        path: Option<&str>,
        schema: &Value,
        hinted: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let none = Map::new();
        let known = schema["properties"].as_object().unwrap_or(&none);
        let required = schema["required"].as_array();
        let is_required = |key: &str| required.is_some_and(|all| all.iter().any(|one| one == key));
        let mut form = column()
            .w_full()
            .gap(px(12.))
            .pl(px(12.))
            .border_l_2()
            .border_color(cx.paint().outline_variant);
        for (key, inner) in known {
            let place = format!("{at}/{}", escaped(key));
            let field = Field::new(place, path.map(str::to_owned), key, inner)
                .required(is_required(key))
                .hinted(hinted);
            form = form.child(self.field(field, window, cx));
        }
        let any = &schema["additionalProperties"];
        if *any == Value::Bool(false) {
            return form;
        }
        let record = any["properties"].is_object();
        if record {
            form = form.children(self.record_help(at, path, any, cx));
        }
        let value = self.at(at);
        let free: Vec<String> = value
            .as_object()
            .into_iter()
            .flat_map(Map::keys)
            .filter(|key| !known.contains_key(*key))
            .cloned()
            .collect();
        for key in &free {
            let place = format!("{at}/{}", escaped(key));
            let name = self.name_of_field(at, key, known, window, cx);
            let label = cx.text_with("flows.panel.removeField", &[("name", key.clone().into())]);
            let remove = self.take_away(&place, label, cx);
            let head = row().w_full().gap(px(6.));
            form = form.child(if record {
                let entry = path.map(|path| format!("{path}.entry"));
                column()
                    .w_full()
                    .gap(px(8.))
                    .child(head.child(name.flex_1()).children(remove))
                    .child(self.object(&place, entry.as_deref(), any, false, window, cx))
            } else {
                let value = self.words(&place, any, None, window, cx);
                head.items_start()
                    .child(name.w(px(120.)).flex_none())
                    .child(value.flex_1())
                    .children(remove)
            });
        }
        if !self.is_editable() {
            return form;
        }
        let place = at.to_owned();
        let taken: Vec<String> = known.keys().cloned().chain(free.iter().cloned()).collect();
        let name = format!("add {at}");
        let add = link(name.clone(), "add", cx.text("flows.panel.addField")).on_click(cx.listener(
            move |this, _, _, cx| {
                let free = (1..).map(|at| format!("field{at}"));
                let mut free = free.filter(|name| !taken.contains(name));
                let name = free.next().unwrap_or_default();
                let start = if record {
                    json!({ "type": "string" })
                } else {
                    "".into()
                };
                this.put(&format!("{place}/{name}"), Some(start), cx);
            },
        ));
        form.child(row().child(add.named(name)))
    }

    /// The name of a field that a person made up. It is written when they are done with it, and not where another
    /// field has it.
    fn name_of_field(
        &mut self,
        at: &str,
        key: &str,
        known: &Map<String, Value>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let name = format!("name {at}/{key}");
        let known: Vec<String> = known.keys().cloned().collect();
        let (place, before, doubled) = (at.to_owned(), key.to_owned(), format!("double {name}"));
        let is_double = self.manual.contains_key(&doubled);
        let typed = self.typed(
            Line::new(&name, Kind::Name, key.into()),
            move |this, next, cx| {
                let next = next.as_ref().and_then(Value::as_str).unwrap_or_default();
                let next = next.trim().to_owned();
                let Value::Object(fields) = this.at(&place) else {
                    return;
                };
                if next.is_empty() || fields.contains_key(&next) || known.contains(&next) {
                    this.manual.insert(doubled.clone(), String::new());
                    return cx.notify();
                }
                this.manual.remove(&doubled);
                // It keeps its place among the others.
                let fields = fields.into_iter().map(|(name, value)| {
                    if name == before {
                        (next.clone(), value)
                    } else {
                        (name, value)
                    }
                });
                this.put(&place, Some(Value::Object(fields.collect())), cx);
            },
            window,
            cx,
        );
        column()
            .gap(px(4.))
            .child(typed)
            .children(is_double.then(|| wrong(cx.text("flows.panel.duplicateName"), cx)))
    }

    fn record_help(
        &self,
        at: &str,
        path: Option<&str>,
        any: &Value,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let fields = any["properties"].as_object()?;
        let said: Vec<_> = fields
            .iter()
            .filter_map(|(key, field)| Some((key, field["description"].as_str()?)))
            .collect();
        if said.is_empty() {
            return None;
        }
        let name = format!("help {at}");
        let (head, open) = self.disclosure(&name, cx.text("flows.panel.fieldHelp"), cx);
        let lines = said.into_iter().filter(|_| open).map(|(key, own)| {
            let path = path.map(|path| format!("{path}.entry.{key}"));
            let label = words::label(path.as_deref(), key, cx);
            let text = words::of_input(path.as_deref(), "hint", own, cx);
            hint(format!("{label}: {text}"), cx)
        });
        let lines: Vec<_> = lines.collect();
        Some(column().gap(px(4.)).child(head).children(lines))
    }

    /// What the fields inside a JSON value are, for one who writes it by hand.
    fn guide(
        &self,
        at: &str,
        path: Option<&str>,
        schema: &Value,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let path = path?;
        let variants = schema.get("anyOf").or(schema.get("oneOf"));
        if schema.get("items").is_none() && variants.is_none() {
            return None;
        }
        let mut entries = vec![];
        collect(schema, "", &mut entries);
        if entries.is_empty() {
            return None;
        }
        let name = format!("guide {at}");
        let (head, open) = self.disclosure(&name, cx.text("flows.panel.fieldGuide"), cx);
        let paint = cx.paint();
        let lines: Vec<_> = entries
            .into_iter()
            .filter(|_| open)
            .map(|(key, field)| {
                let path = format!("{path}.{key}");
                let last = key.rsplit('.').next().unwrap_or(&key);
                let label = words::of_input(Some(&path), "label", last, cx);
                let choices = words::choices(field).or_else(|| words::choices(&field["items"]));
                let choices = choices.map(|choices| {
                    let names = choices
                        .iter()
                        .map(|one| words::option(Some(&path), one, cx));
                    let names: Vec<_> = names.map(String::from).collect();
                    hint(names.join(" \u{b7} "), cx)
                });
                let said = hints_of(field, Some(&path))
                    .into_iter()
                    .map(|(part, own, path)| {
                        hint(words::of_input(path.as_deref(), part, &own, cx), cx)
                    });
                let said: Vec<_> = said.collect();
                column()
                    .gap(px(2.))
                    .child(
                        row().gap(px(6.)).text_size(px(12.)).child(label).child(
                            div()
                                .font_family("Menlo")
                                .text_color(paint.on_surface_variant)
                                .child(key.replace("item.", "")),
                        ),
                    )
                    .children(said)
                    .children(choices)
            })
            .collect();
        Some(column().gap(px(8.)).child(head).children(lines))
    }

    /// The deadline of an approval: elapsed time, whatever the clocks do meanwhile.
    fn reply_within(
        &mut self,
        at: &str,
        schema: &Value,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let value = self.at(at);
        if !value.is_null() && !value.is_number() {
            return self.control(at, None, schema, window, cx);
        }
        let seconds = value.as_i64();
        let own = match seconds {
            Some(seconds) if seconds % 60 != 0 => 1,
            Some(seconds) if seconds % 3600 != 0 => 60,
            _ => 3600,
        };
        let name = format!("unit {at}");
        let unit = self.manual.get(&name).and_then(|unit| unit.parse().ok());
        let unit: i64 = unit.unwrap_or(own);
        let count = seconds.map(|seconds| seconds as f64 / unit as f64);
        let count = count.map_or(Value::Null, |count| {
            if count.fract() == 0. {
                json!(count as i64)
            } else {
                json!(count)
            }
        });
        let (place, unit_place) = (at.to_owned(), at.to_owned());
        let line =
            Line::new(at, Kind::Number, count.clone()).hint(cx.text("flows.step.defaultLimit"));
        let number = self.typed(
            line,
            move |this, value, cx| {
                let count = value.as_ref().and_then(Value::as_f64);
                let seconds = count.map(|count| json!((count * unit as f64) as i64));
                this.put(&place, seconds, cx);
            },
            window,
            cx,
        );
        let units = [
            (3600, "flows.panel.unit.hours"),
            (60, "flows.panel.unit.minutes"),
            (1, "flows.panel.unit.seconds"),
        ];
        let units = units.map(|(unit, label)| (unit.to_string(), cx.text(label)));
        let key = name.clone();
        let choice = self.select(
            name,
            units.to_vec(),
            &unit.to_string(),
            cx,
            move |this, chosen, _, cx| {
                let next: i64 = chosen.parse().unwrap_or(3600);
                this.manual.insert(key.clone(), chosen);
                if let Some(count) = count.as_f64() {
                    let seconds = json!((count * next as f64) as i64);
                    this.put(&unit_place, Some(seconds), cx);
                }
                cx.notify();
            },
        );
        row()
            .gap(px(6.))
            .child(number.w(px(180.)))
            .child(choice)
            .children(self.whole(at, schema, cx))
    }
}

/// The items of a list, or none yet. Nothing where the value is something else.
pub fn listed(value: &Value) -> Option<Vec<Value>> {
    match value {
        Value::Null => Some(vec![]),
        Value::Array(items) => Some(items.clone()),
        _ => None,
    }
}

/// What a schema says of a value, of its items and of theirs: which part of the words it is, and the English of it.
fn hints_of(schema: &Value, path: Option<&str>) -> Vec<(&'static str, String, Option<String>)> {
    let own = |schema: &Value| schema["description"].as_str().map(str::to_owned);
    let variants = schema["anyOf"].as_array().or(schema["oneOf"].as_array());
    let of_variant = || variants?.iter().find_map(own);
    let path = path.map(str::to_owned);
    let mut hints = vec![];
    if let Some(text) = own(schema).or_else(of_variant) {
        hints.push(("hint", text, path.clone()));
    }
    if let Some(text) = own(&schema["items"]) {
        hints.push(("itemHint", text, path.clone()));
    }
    if let Some(text) = own(&schema["items"]["items"]) {
        hints.push(("itemHint", text, path.map(|path| format!("{path}.item"))));
    }
    hints
}

/// The named fields inside a schema, with the path to each, through lists and through the shapes it may take.
fn collect<'a>(schema: &'a Value, before: &str, found: &mut Vec<(String, &'a Value)>) {
    let list = |key: &str| schema[key].as_array().into_iter().flatten();
    let shapes: Vec<_> = list("anyOf").chain(list("oneOf")).collect();
    let named = |schema: &'a Value| schema["properties"].as_object().into_iter().flatten();
    let named = named(schema).chain(shapes.iter().flat_map(|shape| named(shape)));
    for (key, field) in named {
        let name = format!("{before}{key}");
        if found.iter().any(|(known, _)| *known == name) {
            continue;
        }
        found.push((name.clone(), field));
        collect(field, &format!("{name}."), found);
    }
    for shape in std::iter::once(schema).chain(shapes) {
        if shape["items"].is_object() {
            collect(&shape["items"], &format!("{before}item."), found);
        }
    }
}
