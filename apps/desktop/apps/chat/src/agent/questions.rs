//! The questions people of a space ask again and again, with their answers: the agent proposes them, a manager keeps
//! them, and the agent answers from them.

use super::{draft::title, small};
use crate::form::Form;
use gpui::{Context, IntoElement, ParentElement, Render, Styled, Subscription, Window, px};
use ows_api::chat;
use ows_ui::{
    Calls, Paints, Words,
    parts::{chip, column, quiet, row, toast_problem},
};
use serde_json::{Value, json};

pub struct Questions {
    room: String,
    manages: bool,
    entries: Vec<chat::faq_list::Entry>,
    busy: bool,
    _follows: Subscription,
}
impl Questions {
    pub fn new(room: String, manages: bool, cx: &mut Context<Self>) -> Self {
        let follows = cx.follow(&["chat.faq.", "chat.thread."], Self::read);
        let mut this = Self {
            room,
            manages,
            entries: vec![],
            busy: false,
            _follows: follows,
        };
        this.read(cx);
        this
    }
    fn read(&mut self, cx: &mut Context<Self>) {
        let input = chat::FaqListInput {
            conversation: self.room.clone(),
        };
        cx.call::<chat::FaqList>(input, |this, answer, cx| {
            // A space without an agent has none.
            this.entries = answer.map(|found| found.entries).unwrap_or_default();
            this.busy = false;
            cx.notify();
        });
    }
    fn act(&mut self, input: Value, window: &Window, cx: &mut Context<Self>) {
        if std::mem::replace(&mut self.busy, true) {
            return;
        }
        cx.work_in(
            window,
            move |api| api.call_value("chat.faq.update", &input),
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
    fn question(&self, entry: &chat::faq_list::Entry, what: &str) -> Value {
        json!({
            "conversation": self.room, "faq": entry.id, "version": entry.version, "action": what,
        })
    }

    fn edit_question(
        &self,
        entry: &chat::faq_list::Entry,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let input = self.question(entry, "edit");
        Form::new()
            .line(
                "faq-question",
                cx.text("chat.faq.question"),
                &entry.question,
                window,
                cx,
            )
            .lines(
                "faq-answer",
                cx.text("chat.faq.answer"),
                &entry.answer,
                window,
                cx,
            )
            .open(
                cx.text("chat.faq.edit"),
                cx.text("chat.faq.save"),
                move |form, window, cx| {
                    let mut input = input.clone();
                    input["question"] = form.text("faq-question", cx).into();
                    input["answer"] = form.text("faq-answer", cx).into();
                    form.run(
                        window,
                        cx,
                        move |api| api.call_value("chat.faq.update", &input),
                        |_, _, _| {},
                    );
                },
                window,
                cx,
            );
    }
}
impl Render for Questions {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let entries = self.entries.clone().into_iter().map(|entry| {
            let proposed = entry.state == "proposed";
            let mark = proposed.then(|| {
                let words = cx.text("chat.faq.proposed");
                chip(
                    words,
                    paint.surface_container_high,
                    paint.on_surface_variant,
                )
            });
            let mut buttons = vec![];
            if self.manages {
                let of = entry.clone();
                buttons.push(small(
                    format!("faq-edit {}", entry.question),
                    "chat.faq.edit",
                    self.busy,
                    cx,
                    move |this, window, cx| this.edit_question(&of, window, cx),
                ));
                if proposed {
                    let input = self.question(&entry, "accept");
                    buttons.push(small(
                        format!("faq-accept {}", entry.question),
                        "chat.faq.accept",
                        self.busy,
                        cx,
                        move |this, window, cx| this.act(input.clone(), window, cx),
                    ));
                }
                let input = self.question(&entry, "remove");
                buttons.push(small(
                    format!("faq-remove {}", entry.question),
                    "chat.faq.remove",
                    self.busy,
                    cx,
                    move |this, window, cx| this.act(input.clone(), window, cx),
                ));
            }
            row()
                .items_start()
                .gap(px(8.))
                .child(
                    column()
                        .flex_1()
                        .min_w_0()
                        .child(
                            row()
                                .gap(px(6.))
                                .child(entry.question.clone())
                                .children(mark),
                        )
                        .child(quiet(entry.answer.clone(), cx)),
                )
                .children(buttons)
        });
        let entries: Vec<_> = entries.collect();
        let none = entries
            .is_empty()
            .then(|| quiet(cx.text("chat.faq.none"), cx));
        column()
            .gap(px(8.))
            .child(title("chat.faq.title", cx))
            .children(entries)
            .children(none)
    }
}
