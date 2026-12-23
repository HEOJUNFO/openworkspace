//! What the assistant does with a conversation: a summary, times to meet, and answers to choose from. The panel beside
//! it answers questions.

pub mod panel;

use crate::known::{Message, Slot};
use crate::{compose::Start, reading::Reading, told};
use gpui::{
    App, Context, Div, IntoElement, Render, SharedString, WeakEntity, Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
};
use ows_api::mail::{
    AiReply, AiReplyInput, AiReplyOutput, AiSummarize, AiSummarizeInput, AiSummarizeOutput,
    AiTimesSuggest, AiTimesSuggestInput, AiTimesSuggestOutput, DraftSave, DraftSaveInput,
};
use ows_ui::{
    CallError, Calls, Named, Paints, Route, When, Words,
    parts::{chip, column, icon_button, quiet, row, symbol, toast},
    workspace::open,
};
use serde_json::json;
use std::collections::{HashMap, HashSet};

/// An answer the person asked for: on its way, there, or refused.
enum Asked<T> {
    Not,
    Going,
    There(Box<T>),
    Failed(SharedString),
}
impl<T> Asked<T> {
    fn is_going(&self) -> bool {
        matches!(self, Self::Going)
    }
    fn of(answer: Result<T, CallError>, cx: &App) -> Self {
        match answer {
            Ok(answer) => Self::There(Box::new(answer)),
            Err(error) => Self::Failed(cx.problem(&error)),
        }
    }
}

pub struct Help {
    reading: WeakEntity<Reading>,
    mailbox: String,
    summary: Asked<AiSummarizeOutput>,
    times: Asked<AiTimesSuggestOutput>,
    replies: Asked<AiReplyOutput>,
    /// The time that is being put into the calendar, by its beginning, and those that are there.
    booking: Option<String>,
    booked: HashMap<String, String>,
    saved: HashSet<usize>,
    problem: Option<SharedString>,
}

impl Help {
    pub fn new(reading: WeakEntity<Reading>, mailbox: String) -> Self {
        Self {
            reading,
            mailbox,
            summary: Asked::Not,
            times: Asked::Not,
            replies: Asked::Not,
            booking: None,
            booked: HashMap::new(),
            saved: HashSet::new(),
            problem: None,
        }
    }
    /// The last message of the conversation, which is what all of it is about.
    fn message(&self, cx: &gpui::App) -> Option<Message> {
        let reading = self.reading.upgrade()?;
        reading.read(cx).thread()?.messages.last().cloned()
    }

    fn summarize(&mut self, cx: &mut Context<Self>) {
        let Some(message) = self.message(cx) else {
            return;
        };
        self.summary = Asked::Going;
        let input = AiSummarizeInput {
            mailbox: self.mailbox.clone(),
            message: message.id,
            max_bullets: None,
        };
        cx.call::<AiSummarize>(input, |this, answer, cx| {
            this.summary = Asked::of(answer, cx);
            cx.notify();
        });
        cx.notify();
    }
    fn suggest_times(&mut self, cx: &mut Context<Self>) {
        let Some(message) = self.message(cx) else {
            return;
        };
        self.times = Asked::Going;
        self.booked.clear();
        let input = AiTimesSuggestInput {
            mailbox: self.mailbox.clone(),
            message: message.id,
            time_zone: cx.clock().zone.iana_name().map(str::to_owned),
            ..Default::default()
        };
        cx.call::<AiTimesSuggest>(input, |this, answer, cx| {
            this.times = Asked::of(answer, cx);
            cx.notify();
        });
        cx.notify();
    }
    fn suggest_replies(&mut self, cx: &mut Context<Self>) {
        let Some(message) = self.message(cx) else {
            return;
        };
        self.replies = Asked::Going;
        self.saved.clear();
        let input = AiReplyInput {
            mailbox: self.mailbox.clone(),
            message: message.id,
            mode: Some("suggest".into()),
            ..Default::default()
        };
        cx.call::<AiReply>(input, |this, answer, cx| {
            this.replies = Asked::of(answer, cx);
            cx.notify();
        });
        cx.notify();
    }

    /// Puts a time into the calendar.
    fn book(&mut self, slot: &Slot, cx: &mut Context<Self>) {
        let Some(message) = self.message(cx) else {
            return;
        };
        let Asked::There(times) = &self.times else {
            return;
        };
        let title = [times.meeting_title.clone(), message.subject.clone()];
        let title = title.into_iter().find(|title| !title.trim().is_empty());
        let title = title.unwrap_or_else(|| cx.text("mail.ai.times.defaultTitle").to_string());
        let subject = crate::list::subject(&message.subject, cx).to_string();
        let about = cx.text_with(
            "mail.ai.times.eventDescription",
            &[("subject", (&subject).into())],
        );
        let time = json!({
            "kind": "zoned", "start": slot.local_start, "end": slot.local_end, "timeZone": slot.time_zone,
        });
        let input = json!({ "title": title, "time": time, "description": about.to_string() });
        let start = slot.start.clone();
        self.booking = Some(start.clone());
        self.problem = None;
        cx.work(
            move |api| api.call_value("calendar.event.create", &input),
            move |this, answer, cx| {
                this.booking = None;
                match answer {
                    Ok(made) => {
                        let id = made["id"].as_str().unwrap_or_default().to_owned();
                        this.booked.insert(start, id);
                    }
                    Err(error) => this.problem = Some(cx.problem(&error)),
                }
                cx.notify();
            },
        );
        cx.notify();
    }

    fn write(&self, text: String, window: &mut Window, cx: &mut Context<Self>) {
        let Some(message) = self.message(cx) else {
            return;
        };
        let start = Start::Reply {
            message: Box::new(message),
            all: false,
            to: None,
            text: Some(text),
        };
        let reading = self.reading.clone();
        // The mail may take this view away: that waits until it is done here.
        window.defer(cx, move |window, cx| {
            let _ = reading.update(cx, |reading, cx| reading.answer(start, window, cx));
        });
    }
    fn save(&mut self, at: usize, text: String, window: &mut Window, cx: &mut Context<Self>) {
        let Some(message) = self.message(cx) else {
            return;
        };
        let Asked::There(replies) = &self.replies else {
            return;
        };
        self.saved.insert(at);
        let input = DraftSaveInput {
            mailbox: self.mailbox.clone(),
            reply: Some(message.id),
            to: Some(replies.to.clone()),
            cc: Some(vec![]),
            bcc: Some(vec![]),
            subject: Some(replies.subject.clone()),
            text: Some(text),
            attachments: Some(vec![]),
            keep: Some(vec![]),
            ..Default::default()
        };
        cx.call_in::<DraftSave>(window, input, move |this, answer, window, cx| {
            match answer {
                Ok(_) => toast(cx.text("mail.ai.reply.savedDraft"), window, cx),
                Err(error) => {
                    this.saved.remove(&at);
                    this.problem = Some(cx.problem(&error));
                }
            }
            cx.notify();
        });
        cx.notify();
    }

    fn draw_card(
        &self,
        name: &'static str,
        title: SharedString,
        close: fn(&mut Self),
        cx: &mut Context<Self>,
    ) -> Div {
        let away = icon_button(name, "close", cx.text("mail.read.close"))
            .on_click(cx.listener(move |this, _, _, cx| {
                close(this);
                cx.notify();
            }))
            .named(format!("close {name}"));
        column()
            .relative()
            .gap(px(8.))
            .p(px(14.))
            .rounded(px(12.))
            .bg(cx.paint().surface_container)
            .child(
                row()
                    .gap(px(8.))
                    .child(symbol("diamond_shine").size(px(18.)))
                    .child(
                        div()
                            .flex_1()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .child(title),
                    )
                    .child(away),
            )
            .named(name)
    }
    fn failed(&self, reason: &SharedString, cx: &Context<Self>) -> Div {
        div().text_color(cx.paint().error).child(reason.clone())
    }

    fn draw_summary(&self, cx: &mut Context<Self>) -> Option<Div> {
        let card = |cx: &mut Context<Self>| {
            let title = cx.text("mail.ai.summary.title");
            self.draw_card("summary", title, |this| this.summary = Asked::Not, cx)
        };
        match &self.summary {
            Asked::Not | Asked::Going => None,
            Asked::Failed(reason) => Some(card(cx).child(self.failed(reason, cx))),
            Asked::There(summary) => {
                let point = |words: &str| {
                    row()
                        .items_start()
                        .gap(px(8.))
                        .child(div().flex_none().child("\u{2022}"))
                        .child(div().flex_1().min_w_0().child(words.to_owned()))
                };
                let bullets = summary.bullets.iter().map(|bullet| point(bullet));
                let todo = summary.action_items.iter().map(|item| {
                    let more = [item.owner.as_deref(), item.due.as_deref()];
                    let more: Vec<_> = more.into_iter().flatten().collect();
                    let more = (!more.is_empty()).then(|| quiet(more.join(" \u{b7} "), cx));
                    column()
                        .child(point(&item.text))
                        .children(more.map(|more| more.pl(px(16.))))
                });
                let (bullets, todo): (Vec<_>, Vec<_>) = (bullets.collect(), todo.collect());
                let head = (!todo.is_empty())
                    .then(|| quiet(cx.text("mail.ai.summary.actionItems"), cx).mt(px(4.)));
                Some(
                    card(cx)
                        .child(summary.summary.clone())
                        .children(bullets)
                        .children(head)
                        .children(todo),
                )
            }
        }
    }

    fn draw_times(&self, cx: &mut Context<Self>) -> Option<Div> {
        let card = |title: SharedString, cx: &mut Context<Self>| {
            self.draw_card("times", title, |this| this.times = Asked::Not, cx)
        };
        let title = cx.text("mail.ai.times.title");
        match &self.times {
            Asked::Not | Asked::Going => None,
            Asked::Failed(reason) => Some(card(title, cx).child(self.failed(reason, cx))),
            Asked::There(times) => {
                let given = [
                    ("minutes", times.duration_minutes.into()),
                    ("zone", (&times.time_zone).into()),
                ];
                let checked = if times.calendar_checked {
                    Some(cx.text("mail.ai.times.calendarChecked"))
                } else {
                    times.reason.clone().map(Into::into)
                };
                let about = cx.text_with("mail.ai.times.meta", &given);
                let about = match checked {
                    Some(checked) => format!("{about} \u{b7} {checked}"),
                    None => about.to_string(),
                };
                let slots = times.slots.iter().enumerate().map(|(at, slot)| {
                    let act = match self.booked.get(&slot.start) {
                        Some(event) => {
                            let route = Route::of(["calendar", "event", event.as_str()]);
                            Button::new(("booked", at))
                                .small()
                                .ghost()
                                .icon(symbol("check").size(px(16.)))
                                .label(cx.text("mail.ai.times.booked"))
                                .on_click(move |_, window, cx| open(route.clone(), window, cx))
                        }
                        None => {
                            let this_one = slot.clone();
                            Button::new(("book", at))
                                .small()
                                .outline()
                                .loading(self.booking.as_ref() == Some(&slot.start))
                                .disabled(self.booking.is_some())
                                .label(cx.text("mail.ai.times.book"))
                                .on_click(
                                    cx.listener(move |this, _, _, cx| this.book(&this_one, cx)),
                                )
                        }
                    };
                    row()
                        .gap(px(8.))
                        .child(div().flex_1().min_w_0().child(told::calendar_span(
                            &slot.start,
                            Some(&slot.end),
                            &cx.clock(),
                        )))
                        .child(act.named(format!("book {}", at + 1)))
                });
                let slots: Vec<_> = slots.collect();
                let none = slots.is_empty().then(|| cx.text("mail.ai.times.none"));
                let snippet = times.reply_snippet.clone();
                let insert = (!snippet.is_empty()).then(|| {
                    Button::new("insert-times")
                        .small()
                        .outline()
                        .label(cx.text("mail.ai.times.insertReply"))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.write(snippet.clone(), window, cx);
                        }))
                        .named("insert-times")
                });
                let title = Some(times.meeting_title.clone()).filter(|title| !title.is_empty());
                let title = title.map_or(title_of(cx), Into::into);
                Some(
                    card(title, cx)
                        .child(quiet(about, cx))
                        .children(slots)
                        .children(none)
                        .child(row().children(insert)),
                )
            }
        }
    }

    fn draw_replies(&self, cx: &mut Context<Self>) -> Option<Div> {
        let card = |cx: &mut Context<Self>| {
            let title = cx.text("mail.ai.reply.title");
            self.draw_card("replies", title, |this| this.replies = Asked::Not, cx)
        };
        match &self.replies {
            Asked::Not | Asked::Going => None,
            Asked::Failed(reason) => Some(card(cx).child(self.failed(reason, cx))),
            Asked::There(replies) => {
                let paint = cx.paint();
                let all = replies.suggestions.iter().enumerate().map(|(at, one)| {
                    let (opened, saved) = (one.text.clone(), one.text.clone());
                    let write = Button::new(("open-reply", at))
                        .small()
                        .outline()
                        .label(cx.text("mail.ai.reply.openDraft"))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.write(opened.clone(), window, cx);
                        }))
                        .named(format!("open-reply {}", at + 1));
                    let save = Button::new(("save-reply", at))
                        .small()
                        .ghost()
                        .disabled(self.saved.contains(&at))
                        .label(cx.text("mail.ai.reply.saveDraft"))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.save(at, saved.clone(), window, cx);
                        }))
                        .named(format!("save-reply {}", at + 1));
                    let tones = ["professional", "friendly", "concise", "direct"];
                    let tone = tones.iter().find(|tone| **tone == one.tone);
                    let tone = tone.map(|tone| quiet(cx.text(&format!("mail.ai.tone.{tone}")), cx));
                    column()
                        .gap(px(6.))
                        .p(px(10.))
                        .rounded(px(8.))
                        .bg(paint.surface)
                        .child(
                            row()
                                .gap(px(8.))
                                .child(
                                    div()
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                        .child(one.label.clone()),
                                )
                                .children(tone),
                        )
                        .child(one.text.clone())
                        .child(row().gap(px(6.)).child(write).child(save))
                });
                let all: Vec<_> = all.collect();
                let crm = replies.crm_used.then(|| {
                    let words = cx.text("mail.ai.crm.enriched");
                    row().child(chip(
                        words,
                        paint.secondary_container,
                        paint.on_secondary_container,
                    ))
                });
                Some(card(cx).children(crm).children(all))
            }
        }
    }
}
fn title_of(cx: &gpui::App) -> SharedString {
    cx.text("mail.ai.times.title")
}

impl Render for Help {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        type Do = fn(&mut Help, &mut Context<Help>);
        let asks: [(&'static str, bool, &str, &str, Do); 3] = [
            (
                "summarize",
                self.summary.is_going(),
                "mail.ai.summary.action",
                "mail.ai.summary.working",
                Self::summarize,
            ),
            (
                "suggest-times",
                self.times.is_going(),
                "mail.ai.times.action",
                "mail.ai.times.working",
                Self::suggest_times,
            ),
            (
                "suggest-replies",
                self.replies.is_going(),
                "mail.ai.reply.action",
                "mail.ai.reply.working",
                Self::suggest_replies,
            ),
        ];
        let asks = asks.map(|(name, going, text, works, act)| {
            Button::new(name)
                .small()
                .outline()
                .loading(going)
                .icon(symbol("diamond_shine").size(px(16.)))
                .label(cx.text(if going { works } else { text }))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.problem = None;
                    act(this, cx);
                }))
                .named(name)
        });
        column()
            .relative()
            .gap(px(10.))
            .px(px(20.))
            .py(px(10.))
            .child(row().flex_wrap().gap(px(8.)).children(asks))
            .children(
                self.problem
                    .as_ref()
                    .map(|problem| self.failed(problem, cx)),
            )
            .children(self.draw_summary(cx))
            .children(self.draw_times(cx))
            .children(self.draw_replies(cx))
            .named("assistant")
    }
}
