//! The notes kept for a space from what everyone there can read. They belong to the space, not to a person.

use super::small;
use crate::form::Form;
use gpui::{
    AnyElement, App, AppContext, Context, Entity, IntoElement, ParentElement, Render, SharedString,
    Styled, Subscription, Window, div, px,
};
use gpui_component::{
    Sizable,
    button::{Button, ButtonVariants},
    input::{Input, InputState},
};
use ows_ui::{
    Calls, Named, Paints, Words,
    parts::{chip, column, confirm, quiet, row, toast_problem},
    pick::choice_button,
};
use serde::Deserialize;
use serde_json::{Value, json};

/// What a note can be, in the page's order.
const KINDS: [&str; 6] = ["rule", "open_item", "decision", "faq", "contact", "note"];

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Note {
    id: String,
    text: String,
    category: String,
    version: i64,
}

pub struct Notes {
    room: String,
    manages: bool,
    notes: Vec<Note>,
    kind: String,
    line: Entity<InputState>,
    busy: bool,
    _follows: Subscription,
}
impl Notes {
    pub fn new(room: String, manages: bool, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let follows = cx.follow(&["copilot.place."], Self::read);
        let hint = cx.text("chat.spaceMemory.placeholder");
        let mut this = Self {
            room,
            manages,
            notes: vec![],
            kind: "rule".into(),
            line: cx.new(|cx| InputState::new(window, cx).placeholder(hint)),
            busy: false,
            _follows: follows,
        };
        this.read(cx);
        this
    }
    fn place(&self) -> Value {
        json!({ "placeKind": "space", "placeId": self.room })
    }
    fn read(&mut self, cx: &mut Context<Self>) {
        let place = self.place();
        cx.work(
            move |api| api.call_value("copilot.place.memory.list", &place),
            |this, answer, cx| {
                // Where the workspace has no agents, its spaces have no notes either.
                let found = answer.map(|found| found["entries"].clone());
                this.notes = Vec::deserialize(found.unwrap_or_default()).unwrap_or_default();
                this.busy = false;
                cx.notify();
            },
        );
    }
    fn act(&mut self, name: &'static str, input: Value, window: &Window, cx: &mut Context<Self>) {
        if std::mem::replace(&mut self.busy, true) {
            return;
        }
        cx.work_in(
            window,
            move |api| api.call_value(name, &input),
            |this, answer, window, cx| {
                match answer {
                    Ok(_) => this.read(cx),
                    Err(error) => {
                        this.busy = false;
                        toast_problem(&error, window, cx);
                    }
                }
                cx.notify();
            },
        );
        cx.notify();
    }
    fn edit_note(&self, note: &Note, window: &mut Window, cx: &mut Context<Self>) {
        let mut input = self.place();
        input["id"] = note.id.clone().into();
        input["expectedVersion"] = note.version.into();
        Form::new()
            .choice(
                "note-kind",
                cx.text("chat.spaceMemory.categoryLabel"),
                &note.category,
                kinds(cx),
            )
            .line(
                "note-text",
                cx.text("chat.spaceMemory.editText"),
                &note.text,
                window,
                cx,
            )
            .open(
                cx.text("chat.spaceMemory.edit"),
                cx.text("chat.spaceMemory.save"),
                move |form, window, cx| {
                    let mut input = input.clone();
                    input["category"] = form.text("note-kind", cx).into();
                    input["text"] = form.text("note-text", cx).into();
                    form.run(
                        window,
                        cx,
                        move |api| api.call_value("copilot.place.memory.update", &input),
                        |_, _, _| {},
                    );
                },
                window,
                cx,
            );
    }
    fn adder(&self, cx: &mut Context<Self>) -> AnyElement {
        let view = cx.entity();
        let kind = choice_button(
            "new-note-kind",
            &self.kind,
            kinds(cx),
            move |kind, _, cx| {
                view.update(cx, |this, cx| {
                    this.kind = kind;
                    cx.notify();
                });
            },
        );
        let kind = kind.into_any_element();
        let add = small(
            "add-note".into(),
            "chat.spaceMemory.add",
            self.busy,
            cx,
            |this: &mut Self, window, cx| {
                let line = this.line.clone();
                let text = line.read(cx).value().trim().to_owned();
                if text.is_empty() {
                    return;
                }
                let mut input = this.place();
                input["text"] = text.into();
                input["category"] = this.kind.clone().into();
                line.update(cx, |line, cx| line.set_value("", window, cx));
                this.act("copilot.place.memory.add", input, window, cx);
            },
        );
        let line = div().relative().flex_1().child(Input::new(&self.line));
        row()
            .gap(px(8.))
            .child(kind)
            .child(line.named("new-note"))
            .child(add)
            .into_any_element()
    }
    fn clear(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let view = cx.entity().downgrade();
        let input = self.place();
        let label = cx.text("chat.spaceMemory.clear");
        confirm(
            label.clone(),
            cx.text("chat.spaceMemory.intro"),
            label,
            true,
            move |window, cx| {
                let input = input.clone();
                view.update(cx, |this, cx| {
                    this.act("copilot.place.memory.clear", input, window, cx)
                })
                .ok();
            },
            window,
            cx,
        );
    }
}
impl Render for Notes {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let notes = self.notes.clone().into_iter().map(|note| {
            let words = cx.text(&format!("chat.spaceMemory.category.{}", note.category));
            let kind = chip(
                words,
                paint.surface_container_high,
                paint.on_surface_variant,
            );
            let mut buttons = vec![];
            if self.manages {
                let of = note.clone();
                buttons.push(small(
                    format!("note-edit {}", note.text),
                    "chat.spaceMemory.edit",
                    self.busy,
                    cx,
                    move |this, window, cx| this.edit_note(&of, window, cx),
                ));
                let mut input = self.place();
                input["id"] = note.id.clone().into();
                buttons.push(small(
                    format!("note-forget {}", note.text),
                    "chat.spaceMemory.forget",
                    self.busy,
                    cx,
                    move |this, window, cx| {
                        this.act("copilot.place.memory.forget", input.clone(), window, cx)
                    },
                ));
            }
            row()
                .gap(px(8.))
                .child(kind.flex_none())
                .child(div().flex_1().min_w_0().child(note.text.clone()))
                .children(buttons)
        });
        let notes: Vec<_> = notes.collect();
        let none = notes
            .is_empty()
            .then(|| quiet(cx.text("chat.spaceMemory.empty"), cx));
        let add = self.manages.then(|| self.adder(cx));
        let clear = (self.manages && !notes.is_empty()).then(|| {
            let clear = Button::new("clear-notes")
                .danger()
                .ghost()
                .small()
                .label(cx.text("chat.spaceMemory.clear"))
                .on_click(cx.listener(|this, _, window, cx| this.clear(window, cx)));
            div().flex().child(clear.named("clear-notes"))
        });
        column()
            .gap(px(8.))
            .child(quiet(cx.text("chat.spaceMemory.intro"), cx))
            .children(notes)
            .children(none)
            .children(add)
            .children(clear)
    }
}
fn kinds(cx: &App) -> Vec<(String, SharedString)> {
    let named = |kind: &str| {
        let label = cx.text(&format!("chat.spaceMemory.category.{kind}"));
        (kind.to_owned(), label)
    };
    KINDS.into_iter().map(named).collect()
}
