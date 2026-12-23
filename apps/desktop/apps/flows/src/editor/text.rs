//! What is typed into the panel. A field shows a part of the definition and writes back what is typed; a variable in
//! it is a chip among the words, which the definition keeps as an expression.

use super::Editor;
use crate::{
    choose::{Offer, choose},
    model::{
        expression::{self, Piece, Reference},
        variables::{Variable, fits},
    },
    words,
};
use gpui::{
    App, AppContext, Context, Div, Entity, SharedString, Subscription, Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, Sizable,
    button::Button,
    input::{InlineToken, InputContent, InputEvent, Textarea, TextareaState},
};
use ows_ui::{
    Named, Paints, Words,
    parts::{icon_button, row, symbol},
};
use serde_json::Value;
use std::rc::Rc;

type Write = Rc<dyn Fn(&mut Editor, Option<Value>, &mut Context<Editor>)>;

/// What a field takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Words with variables among them.
    Words,
    /// A text as it is, such as an expression.
    Plain,
    Number,
    /// A name others may already have, written once the person leaves the field.
    Name,
    /// JSON, written while it reads as such.
    Json,
}

pub struct Typed {
    state: Entity<TextareaState>,
    kind: Kind,
    /// What the definition held when the field last read or wrote it.
    shown: Value,
    write: Write,
    turn: u64,
    _typed: Subscription,
}

/// A field to draw: its name for the tour, what it takes and shows, and what it says while it is empty.
pub struct Line<'a> {
    pub key: &'a str,
    pub kind: Kind,
    pub value: Value,
    pub hint: Option<SharedString>,
}
impl<'a> Line<'a> {
    pub fn new(key: &'a str, kind: Kind, value: Value) -> Self {
        Self {
            key,
            kind,
            value,
            hint: None,
        }
    }
    pub fn hint(mut self, hint: impl Into<SharedString>) -> Self {
        self.hint = Some(hint.into());
        self
    }
}

fn content(kind: Kind, value: &Value, cx: &App) -> InputContent {
    let text = match value {
        Value::Null => String::new(),
        Value::String(text) if kind != Kind::Json => text.clone(),
        value if kind == Kind::Json => serde_json::to_string_pretty(value).unwrap_or_default(),
        value => value.to_string(),
    };
    let pieces = expression::pieces(value).filter(|_| kind == Kind::Words);
    let Some(pieces) = pieces else {
        return InputContent::new(text);
    };
    let mut text = String::new();
    let mut chips = vec![];
    for piece in &pieces {
        let from = text.len();
        match piece {
            Piece::Words(words) => text.push_str(words),
            Piece::Variable(reference) => {
                let label = words::chip(reference, cx);
                text.push_str(&label);
                chips.push((
                    from..text.len(),
                    InlineToken::new(reference.written(), label),
                ));
            }
        }
    }
    let plain = InputContent::new(text);
    chips.into_iter().fold(plain, |content, (range, chip)| {
        content.clone().with_token(range, chip).unwrap_or(content)
    })
}

/// What a field holds, as the definition keeps it. Nothing where it cannot be kept, such as half a number.
fn kept(kind: Kind, before: &Value, content: &InputContent) -> Option<Option<Value>> {
    let text = content.text().to_string();
    match kind {
        Kind::Number if text.trim().is_empty() => Some(None),
        Kind::Number => serde_json::from_str::<serde_json::Number>(text.trim())
            .ok()
            .map(|number| Some(Value::Number(number))),
        Kind::Json if text.trim().is_empty() => Some(None),
        Kind::Json => serde_json::from_str(&text).ok().map(Some),
        Kind::Plain | Kind::Name => Some(Some(text.into())),
        // A computation stays the text it is.
        Kind::Words if !before.is_null() && expression::pieces(before).is_none() => {
            Some(Some(text.into()))
        }
        Kind::Words => {
            let mut pieces = vec![];
            let mut from = 0;
            let words = |text: &str| (!text.is_empty()).then(|| Piece::Words(text.to_owned()));
            for chip in content.tokens() {
                pieces.extend(words(&text[from..chip.range().start]));
                let read = Reference::read(chip.token().id());
                pieces.extend(read.map(Piece::Variable));
                from = chip.range().end;
            }
            pieces.extend(words(&text[from..]));
            Some(Some(expression::value(&pieces).into()))
        }
    }
}

impl Editor {
    /// Draws a field. The same `key` is the same field as long as it is drawn each time.
    pub(super) fn typed(
        &mut self,
        line: Line,
        write: impl Fn(&mut Self, Option<Value>, &mut Context<Self>) + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let Line {
            key,
            kind,
            value,
            hint,
        } = line;
        let write: Write = Rc::new(write);
        let known = self.typed.get_mut(key).filter(|typed| typed.kind == kind);
        let state = match known {
            Some(typed) => {
                typed.write = write;
                typed.turn = self.turn;
                if typed.shown != value {
                    let content = content(kind, &value, cx);
                    typed
                        .state
                        .update(cx, |state, cx| state.set_value(content, window, cx));
                    typed.shown = value;
                }
                typed.state.clone()
            }
            None => {
                let start = content(kind, &value, cx);
                let state = cx.new(|cx| {
                    let rows = if kind == Kind::Json { (3, 14) } else { (1, 10) };
                    let mut state = TextareaState::new(window, cx)
                        .auto_grow(rows.0, rows.1)
                        .submit_on_enter(kind != Kind::Json);
                    if let Some(hint) = hint {
                        state = state.placeholder(hint);
                    }
                    state.set_value(start, window, cx);
                    state
                });
                let name = key.to_owned();
                let heard = cx.subscribe(&state, move |this, _, event, cx| {
                    this.heard(&name, event, cx);
                });
                let typed = Typed {
                    state: state.clone(),
                    kind,
                    shown: value,
                    write,
                    turn: self.turn,
                    _typed: heard,
                };
                self.typed.insert(key.to_owned(), typed);
                state
            }
        };
        let paint = cx.paint();
        let written = Textarea::new(&state)
            .readonly(!self.is_editable())
            .when(matches!(kind, Kind::Json), |field| {
                field.font_family("Menlo").text_size(px(12.))
            })
            .token(move |chip, _, _| {
                div()
                    .px(px(6.))
                    .rounded(px(6.))
                    .bg(paint.primary_container)
                    .text_color(paint.on_primary_container)
                    .child(chip.token().label().clone())
            });
        div()
            .relative()
            .w_full()
            .min_w_0()
            .child(written)
            .named(key.to_owned())
    }

    fn heard(&mut self, key: &str, event: &InputEvent, cx: &mut Context<Self>) {
        let Some(typed) = self.typed.get_mut(key) else {
            return;
        };
        let done = match event {
            InputEvent::Change => typed.kind != Kind::Name,
            InputEvent::Blur | InputEvent::PressEnter { .. } => typed.kind == Kind::Name,
            InputEvent::Focus => false,
        };
        if !done {
            return;
        }
        let content = typed.state.read(cx).content();
        let Some(value) = kept(typed.kind, &typed.shown, &content) else {
            return;
        };
        let shown = value.clone().unwrap_or_default();
        if shown == typed.shown {
            return;
        }
        typed.shown = shown;
        let write = typed.write.clone();
        write(self, value, cx);
    }

    /// Lets go of the fields that were not drawn this time.
    pub(super) fn sweep(&mut self) {
        let turn = self.turn;
        self.typed.retain(|_, typed| typed.turn == turn);
        self.turn += 1;
    }

    /// The button that puts a variable into a field.
    pub(super) fn insert(&self, key: &str, schema: &Value, cx: &mut Context<Self>) -> Option<Div> {
        let state = self.typed.get(key)?.state.clone();
        self.variable(key, schema, true, cx, move |_, reference, window, cx| {
            let chip = InlineToken::new(reference.written(), words::chip(&reference, cx));
            state.update(cx, |state, cx| {
                let place = state.selected_range();
                let place = if place.end == 0 {
                    let end = state.value().len();
                    end..end
                } else {
                    place
                };
                let _ = state.replace_range_with_token(place, chip, window, cx);
                state.focus(window, cx);
            });
        })
    }

    /// The button that chooses a variable whose kind fits. Where nothing does, it says so unless it may be left out.
    pub(super) fn variable(
        &self,
        key: &str,
        schema: &Value,
        optional: bool,
        cx: &mut Context<Self>,
        chosen: impl Fn(&mut Self, Reference, &mut Window, &mut Context<Self>) + 'static,
    ) -> Option<Div> {
        let offered = self
            .variables
            .iter()
            .filter(|variable| fits(variable, schema));
        let offered: Vec<_> = offered.cloned().collect();
        self.choice_of(key, offered, optional, cx, chosen)
    }

    pub(super) fn choice_of(
        &self,
        key: &str,
        offered: Vec<Variable>,
        optional: bool,
        cx: &mut Context<Self>,
        chosen: impl Fn(&mut Self, Reference, &mut Window, &mut Context<Self>) + 'static,
    ) -> Option<Div> {
        if !self.is_editable() || offered.is_empty() && optional {
            return None;
        }
        let name = SharedString::from(format!("variable {key}"));
        if offered.is_empty() {
            let none = Button::new(name.clone())
                .outline()
                .disabled(true)
                .label(cx.text("flows.panel.noVariables"));
            return Some(div().child(none));
        }
        let view = cx.entity();
        let chosen = Rc::new(chosen);
        let label = cx.text("flows.panel.insertVariable");
        let open = move |_: &gpui::ClickEvent, window: &mut Window, cx: &mut App| {
            let offers = offered.iter().map(|variable| offer(variable, cx)).collect();
            let (view, chosen) = (view.clone(), chosen.clone());
            let title = cx.text("flows.panel.insertVariable");
            let chosen = move |written: String, window: &mut Window, cx: &mut App| {
                if let Some(reference) = Reference::read(&written) {
                    view.update(cx, |this, cx| chosen(this, reference, window, cx));
                }
            };
            let hint = cx.text("flows.panel.searchVariables");
            choose(title, hint, offers, chosen, window, cx);
        };
        let button = if optional {
            div().child(icon_button(name.clone(), "data_object", label).on_click(open))
        } else {
            let button = Button::new(name.clone())
                .outline()
                .icon(symbol("data_object"));
            div().child(button.label(label).on_click(open))
        };
        Some(button.relative().flex_none().named(name))
    }

    /// A value that is a variable, with a button to take it away.
    pub(super) fn chip(
        &self,
        key: &str,
        reference: &Reference,
        cx: &mut Context<Self>,
        removed: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) -> Div {
        let paint = cx.paint();
        let label = words::chip(reference, cx);
        let schema = self
            .variables
            .iter()
            .find(|variable| variable.reference == *reference);
        let title = schema
            .filter(|_| reference.variable == "workflow")
            .and_then(|variable| variable.schema["title"].as_str())
            .map(|title| SharedString::from(title.to_owned()));
        let label = title.unwrap_or(label);
        let remove = cx.text_with(
            "flows.panel.removeVariable",
            &[("name", label.to_string().into())],
        );
        let id = SharedString::from(format!("clear {key}"));
        row().child(
            row()
                .max_w_full()
                .min_w_0()
                .gap(px(4.))
                .pl(px(10.))
                .pr(px(4.))
                .h(px(28.))
                .rounded(px(8.))
                .bg(paint.primary_container)
                .text_color(paint.on_primary_container)
                .child(div().min_w_0().truncate().child(label))
                .when(self.is_editable(), |chip| {
                    chip.child(
                        icon_button(id.clone(), "close", remove)
                            .xsmall()
                            .on_click(cx.listener(move |this, _, window, cx| {
                                removed(this, window, cx);
                            }))
                            .named(id),
                    )
                }),
        )
    }
}

fn offer(variable: &Variable, cx: &App) -> Offer {
    let reference = &variable.reference;
    let chip = words::chip(reference, cx);
    let title = variable.schema["title"].as_str().unwrap_or_default();
    let label = match title {
        "" => chip,
        title if reference.variable == "workflow" => format!("{title} \u{b7} {chip}").into(),
        _ => chip,
    };
    let kind = crate::model::variables::types(&variable.schema)
        .first()
        .and_then(|kind| cx.language().text_if(&format!("flows.type.{kind}")))
        .unwrap_or_default();
    let hint = variable.schema["description"].as_str().unwrap_or_default();
    let line = match (kind.is_empty(), hint) {
        (_, "") => kind.to_string(),
        (true, hint) => hint.to_owned(),
        (false, hint) => format!("{kind} \u{b7} {hint}"),
    };
    Offer::new(reference.written(), label).line(line)
}

impl Editor {
    /// Whether what is typed as JSON does not read as such yet.
    pub(super) fn is_half(&self, key: &str, cx: &App) -> bool {
        self.typed.get(key).is_some_and(|typed| {
            let text = typed.state.read(cx).value();
            !text.trim().is_empty() && serde_json::from_str::<Value>(&text).is_err()
        })
    }
}
