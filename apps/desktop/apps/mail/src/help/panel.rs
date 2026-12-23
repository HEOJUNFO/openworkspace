//! The panel beside the mail: questions about the conversation or the whole mailbox, with the messages an answer rests
//! on, and what a connected customer system knows of the people in it.

use super::Asked;
use crate::list;
use gpui::{
    AppContext, ClickEvent, Context, Div, Entity, EventEmitter, IntoElement, Render, Window, div,
    prelude::*, px,
};
use gpui_component::{
    Disableable, Selectable, Sizable,
    button::{Button, ButtonVariants},
    input::{Input, InputEvent, InputState, Textarea, TextareaState},
    scroll::ScrollableElement,
};
use ows_api::mail::{
    AiAsk, AiAskInput, AiAskOutput, AiCrmContext, AiCrmContextInput, AiCrmContextOutput,
};
use ows_ui::{
    Calls, Loaded, Named, Paints, Route, Words,
    parts::{column, failed, heading, icon_button, quiet, row, waiting},
    workspace::{open, open_in_browser},
};
use serde_json::Value;

/// As long as a question may be.
const LONGEST: usize = 2000;

/// The panel is closed.
pub struct Closed;

pub struct Panel {
    mailbox: String,
    /// The conversation that is open, by its message, and its subject.
    message: Option<(String, String)>,
    /// Whether the question is about the whole mailbox.
    whole: bool,
    question: Entity<TextareaState>,
    answer: Asked<AiAskOutput>,
    crm: Loaded<AiCrmContextOutput>,
    search: Entity<InputState>,
    turn: usize,
    _typed: Vec<gpui::Subscription>,
}
impl EventEmitter<Closed> for Panel {}

impl Panel {
    pub fn new(mailbox: String, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let hint = cx.text("mail.ai.ask.placeholder");
        let question = cx.new(|cx| TextareaState::new(window, cx).placeholder(hint));
        let hint = cx.text("mail.ai.crm.searchPlaceholder");
        let search = cx.new(|cx| InputState::new(window, cx).placeholder(hint));
        let typed = vec![
            cx.subscribe(&question, |_, _, _: &InputEvent, cx| cx.notify()),
            cx.subscribe(&search, |this, _, event, cx| {
                if let InputEvent::PressEnter { .. } = event {
                    this.read_crm(cx);
                }
            }),
        ];
        let mut this = Self {
            mailbox,
            message: None,
            whole: true,
            question,
            answer: Asked::Not,
            crm: Loaded::Waiting,
            search,
            turn: 0,
            _typed: typed,
        };
        this.read_crm(cx);
        this
    }
    /// Another conversation or mailbox is open: questions are about that one now.
    pub fn look_at(
        &mut self,
        mailbox: String,
        message: Option<(String, String)>,
        cx: &mut Context<Self>,
    ) {
        if self.mailbox == mailbox && self.message == message {
            return;
        }
        self.whole = message.is_none();
        self.mailbox = mailbox;
        self.message = message;
        self.answer = Asked::Not;
        self.read_crm(cx);
        cx.notify();
    }

    fn ask(&mut self, cx: &mut Context<Self>) {
        let question = self.question.read(cx).value().trim().to_owned();
        if question.is_empty() || self.answer.is_going() {
            return;
        }
        self.answer = Asked::Going;
        let message = self.message.as_ref().filter(|_| !self.whole);
        let input = AiAskInput {
            include_crm_context: Some(true),
            mailbox: self.mailbox.clone(),
            message: message.map(|message| message.0.clone()),
            question: question.chars().take(LONGEST).collect(),
        };
        let about = (self.mailbox.clone(), self.message.clone());
        cx.call::<AiAsk>(input, move |this, answer, cx| {
            if about == (this.mailbox.clone(), this.message.clone()) {
                this.answer = Asked::of(answer, cx);
                cx.notify();
            }
        });
        cx.notify();
    }
    fn read_crm(&mut self, cx: &mut Context<Self>) {
        self.turn += 1;
        let turn = self.turn;
        let asked = self.search.read(cx).value().trim().to_owned();
        let asked = Some(asked).filter(|asked| !asked.is_empty());
        let address = asked.clone().filter(|asked| asked.contains('@'));
        let input = AiCrmContextInput {
            mailbox: Some(self.mailbox.clone()),
            message: self
                .message
                .clone()
                .map(|message| message.0)
                .filter(|_| asked.is_none()),
            query: asked.filter(|_| address.is_none()),
            email: address,
            ..Default::default()
        };
        self.crm = Loaded::Waiting;
        cx.call::<AiCrmContext>(input, move |this, answer, cx| {
            if this.turn == turn {
                this.crm.take(answer);
                cx.notify();
            }
        });
        cx.notify();
    }

    fn draw_answer(&self, cx: &mut Context<Self>) -> Option<Div> {
        let paint = cx.paint();
        let answer = match &self.answer {
            Asked::Not => return None,
            Asked::Going => return Some(waiting(cx)),
            Asked::Failed(reason) => {
                return Some(div().text_color(paint.error).child(reason.clone()));
            }
            Asked::There(answer) => answer,
        };
        let sources = answer.citations.iter().enumerate().map(|(at, source)| {
            let route = Route::of(["mail", &source.mailbox, "all", &source.message]);
            column()
                .id(("source", at))
                .relative()
                .p(px(8.))
                .rounded(px(6.))
                .bg(paint.surface)
                .cursor_pointer()
                .hover(|source| source.bg(paint.surface_hover))
                .role(gpui::Role::Link)
                .child(
                    div()
                        .truncate()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .child(crate::list::subject(&source.subject, cx)),
                )
                .child(quiet(source.from.clone(), cx).truncate())
                .child(
                    div()
                        .text_size(px(13.))
                        .line_clamp(3)
                        .child(source.excerpt.clone()),
                )
                .on_click(move |_, window, cx| open(route.clone(), window, cx))
                .named(format!("source {}", at + 1))
        });
        let sources: Vec<_> = sources.collect();
        let head = (!sources.is_empty()).then(|| quiet(cx.text("mail.ai.ask.citations"), cx));
        Some(
            column()
                .relative()
                .gap(px(8.))
                .p(px(10.))
                .rounded(px(8.))
                .bg(paint.surface_container)
                .child(answer.answer.clone())
                .children(head)
                .children(sources)
                .named("answer"),
        )
    }

    fn draw_crm(&self, cx: &mut Context<Self>) -> Div {
        let again = icon_button("crm-refresh", "refresh", cx.text("mail.ai.crm.refresh"))
            .on_click(cx.listener(|this, _, _, cx| this.read_crm(cx)))
            .named("crm-refresh");
        let head = row()
            .justify_between()
            .child(
                div()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child(cx.text("mail.ai.crm.title")),
            )
            .child(again);
        let part = column().relative().gap(px(8.)).child(head);
        let crm = match &self.crm {
            Loaded::Waiting => return part.child(waiting(cx)),
            Loaded::Failed(error) => {
                let again = cx.listener(|this: &mut Self, _: &ClickEvent, _, cx| this.read_crm(cx));
                return part.child(failed(error, again, cx));
            }
            Loaded::Ready(crm) => crm,
        };
        if !crm.configured {
            // The server says the same, in English only.
            let reason = cx.text("mail.ai.crm.unconfigured");
            let connect = Button::new("crm-connect")
                .small()
                .ghost()
                .label(cx.text("mail.ai.crm.openConnectors"))
                .on_click(|_, _, cx| open_in_browser(&Route::of(["connections"]), cx));
            return part
                .child(quiet(reason, cx))
                .child(row().child(connect.named("crm-connect")));
        }
        let search = div()
            .relative()
            .child(Input::new(&self.search).small())
            .named("crm-search");
        let groups = [
            (
                "contacts",
                "mail.ai.crm.contacts",
                ["title", "email", "accountName"],
            ),
            (
                "accounts",
                "mail.ai.crm.accounts",
                ["stage", "industry", ""],
            ),
            (
                "opportunities",
                "mail.ai.crm.opportunities",
                ["stage", "amount", "closeDate"],
            ),
            ("activities", "mail.ai.crm.activities", ["kind", "", ""]),
        ];
        let mut records = vec![];
        for source in &crm.results {
            for (key, title, more) in groups {
                let Some(all) = source[key].as_array().filter(|all| !all.is_empty()) else {
                    continue;
                };
                records.push(quiet(cx.text(title), cx));
                records.extend(all.iter().map(|one| {
                    let more = more.iter().filter_map(|field| words(&one[*field]));
                    let more = more.collect::<Vec<_>>().join(" \u{b7} ");
                    let name = words(&one["name"]).or_else(|| words(&one["summary"]));
                    column()
                        .child(name.unwrap_or_default())
                        .child(quiet(more, cx))
                }));
            }
        }
        let none = records
            .is_empty()
            .then(|| quiet(cx.text("mail.ai.crm.noMatches"), cx));
        part.child(search).children(records).children(none)
    }
}
fn words(value: &Value) -> Option<String> {
    match value {
        Value::String(words) => Some(words.clone()).filter(|words| !words.is_empty()),
        Value::Number(number) => Some(number.to_string()),
        _ => None,
    }
}

impl Render for Panel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let alone = list::panel_alone(window);
        let close = icon_button("close-panel", "close", cx.text("mail.read.close"))
            .on_click(cx.listener(|_, _, _, cx| cx.emit(Closed)))
            .named("close-panel");
        let scopes = self.message.as_ref().map(|(_, subject)| {
            let scope = |name: &'static str, text: &str, whole: bool, cx: &mut Context<Self>| {
                Button::new(name)
                    .small()
                    .outline()
                    .selected(self.whole == whole)
                    .label(cx.text(text))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.whole = whole;
                        cx.notify();
                    }))
                    .named(name)
            };
            let subject = crate::list::subject(subject, cx).to_string();
            let about = [("subject", (&subject).into())];
            let about = (!self.whole)
                .then(|| quiet(cx.text_with("mail.ai.ask.openThread", &about), cx).truncate());
            column()
                .gap(px(6.))
                .child(
                    row()
                        .gap(px(6.))
                        .child(scope("ask-thread", "mail.ai.ask.scopeThread", false, cx))
                        .child(scope("ask-mailbox", "mail.ai.ask.scopeMailbox", true, cx)),
                )
                .children(about)
        });
        let asked = !self.question.read(cx).value().trim().is_empty();
        let going = self.answer.is_going();
        let submit = Button::new("ask")
            .primary()
            .small()
            .loading(going)
            .disabled(!asked || going)
            .label(cx.text(if going {
                "mail.ai.ask.working"
            } else {
                "mail.ai.ask.submit"
            }))
            .on_click(cx.listener(|this, _, _, cx| this.ask(cx)))
            .named("ask");
        let inside = column()
            .gap(px(12.))
            .p(px(14.))
            .children(scopes)
            .child(
                div()
                    .relative()
                    .child(Textarea::new(&self.question).h(px(72.)))
                    .named("question"),
            )
            .child(row().justify_end().child(submit))
            .children(self.draw_answer(cx))
            .child(self.draw_crm(cx))
            .child(div().h(px(88.)));
        column()
            .relative()
            .h_full()
            .map(|panel| {
                if alone {
                    panel.flex_1()
                } else {
                    panel.flex_none().w(px(list::PANEL)).border_l_1()
                }
            })
            .border_color(cx.paint().outline_variant)
            .bg(cx.paint().surface)
            .child(
                row()
                    .flex_none()
                    .h(px(48.))
                    .pl(px(14.))
                    .pr(px(6.))
                    .justify_between()
                    .child(heading(cx.text("mail.ai.panel.title")))
                    .child(close),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scrollbar()
                    .child(inside),
            )
            .named("panel")
    }
}
