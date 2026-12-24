//! The last words of the project's chat, with a line to answer. The conversation itself is Chat's.

use gpui::{
    AppContext, Context, Entity, FontWeight, IntoElement, Render, Subscription, Window, div,
    prelude::*, px,
};
use gpui_component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
    input::{Input, InputEvent, InputState},
};
use ows_api::chat::{self, message_list::Message};
use ows_ui::{
    Calls, Loaded, Named, Off, Paints, Route, When, Words, Workspace, open,
    parts::{
        Pressed, card, column, failed, icon_button, quiet, row, symbol, toast_problem, waiting_rows,
    },
    people::person,
};

use crate::{
    bits::{head, leads, small},
    goal::{Goal, Record, me},
    groups::fresh,
    sources::{Item, Kind},
};

pub struct Talk {
    goal: Entity<Goal>,
    room: Option<String>,
    messages: Loaded<Vec<Message>>,
    draft: Entity<InputState>,
    busy: bool,
    /// What was tried and did not arrive: sent again it keeps its id, so that it never stands there twice.
    tried: Option<(String, String)>,
    _heard: [Subscription; 3],
}

/// What is read here: words that stay, and nothing the chat hides or takes back.
fn plain(message: &Message) -> bool {
    message.removed.is_none()
        && !message.unavailable.unwrap_or(false)
        && message.notice.is_none()
        && message.ephemeral.is_none()
        && message.expires_at.is_none()
}

impl Talk {
    pub fn new(goal: Entity<Goal>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let draft = cx.new(|cx| InputState::new(window, cx));
        let heard =
            [
                cx.observe(&goal, |this, _, cx| {
                    this.follow(cx);
                    cx.notify();
                }),
                cx.follow(&["chat."], |this, cx| this.read(cx)),
                cx.subscribe_in(&draft, window, |this, _, event: &InputEvent, window, cx| {
                    match event {
                        InputEvent::PressEnter { .. } => this.send(window, cx),
                        InputEvent::Change => cx.notify(),
                        _ => {}
                    }
                }),
            ];
        let mut talk = Self {
            goal,
            room: None,
            messages: Loaded::Waiting,
            draft,
            busy: false,
            tried: None,
            _heard: heard,
        };
        talk.follow(cx);
        talk
    }
    /// The first chat of the project the person may read.
    fn room(&self, cx: &gpui::App) -> Option<Item> {
        let rows = self.goal.read(cx).all();
        rows.iter()
            .find(|row| row.kind == Kind::Conversation && row.item.is_some())
            .and_then(|row| row.item.clone())
    }
    fn follow(&mut self, cx: &mut Context<Self>) {
        let room = self.room(cx).map(|room| room.id);
        if room != self.room {
            (self.room, self.messages) = (room, Loaded::Waiting);
            self.read(cx);
        }
    }
    fn read(&mut self, cx: &mut Context<Self>) {
        let Some(room) = self.room.clone() else {
            return;
        };
        let input = chat::MessageListInput {
            conversation: room.clone(),
            limit: Some(12),
            defer_cards: Some(true),
            ..Default::default()
        };
        cx.call::<chat::MessageList>(input, move |this, answer, _| {
            if this.room.as_ref() == Some(&room) {
                this.messages.take(answer.map(|answer| {
                    let mut all = answer.messages;
                    all.retain(plain);
                    all.split_off(all.len().saturating_sub(4))
                }));
            }
        });
    }
    fn send(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.draft.read(cx).value().trim().to_owned();
        let Some(room) = self.room.clone().filter(|_| !text.is_empty() && !self.busy) else {
            return;
        };
        if self.tried.as_ref().is_none_or(|tried| tried.0 != text) {
            self.tried = Some((text.clone(), format!("m-{}", fresh())));
        }
        self.busy = true;
        let input = chat::MessageSendInput {
            conversation: room,
            text: Some(text),
            id: self.tried.as_ref().map(|tried| tried.1.clone()),
            expected_workspace: Some(self.goal.read(cx).workspace()),
            expected_user: Some(me(cx)),
            ..Default::default()
        };
        cx.call_in::<chat::MessageSend>(window, input, |this, answer, window, cx| {
            this.busy = false;
            match answer {
                Ok(_) => {
                    this.tried = None;
                    this.draft
                        .update(cx, |draft, cx| draft.set_value("", window, cx));
                    this.read(cx);
                }
                Err(error) => toast_problem(&error, window, cx),
            }
            cx.notify();
        });
        cx.notify();
    }
}
impl Render for Talk {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let page = card(cx).relative().p(px(16.)).gap(px(12.));
        let goal = self.goal.read(cx);
        let Some(record) = goal.ready().filter(|_| Workspace::of(cx).has("chat")) else {
            return div().into_any_element();
        };
        let id = record.id.clone();
        let Some(room) = self.room(cx) else {
            if goal.rows.ready().is_none() {
                return page.child(waiting_rows(2)).into_any_element();
            }
            let closed = !record.of(Kind::Conversation).is_empty();
            if !closed && !record.editable() {
                return div().into_any_element();
            }
            let words = if closed {
                "projects.panel.unavailable"
            } else {
                "projects.summary.chatEmpty"
            };
            let link = record
                .editable()
                .then(|| leads(&id, "communication", "projects.panel.add.conversation", cx));
            return page
                .child(head(cx.text("projects.summary.chat"), div()))
                .child(quiet(cx.text(words), cx))
                .child(row().children(link))
                .named("project-chat")
                .into_any_element();
        };
        let to = Route::of(["chat", "c", room.id.as_str()]);
        let faces = room
            .people
            .iter()
            .take(4)
            .map(|one| person(&one.id, one.name.clone(), one.picture.clone(), 20., cx));
        let title = row()
            .justify_between()
            .gap(px(8.))
            .child(
                Button::new("open-chat")
                    .ghost()
                    .icon(symbol("forum").size(px(18.)))
                    .child(
                        div()
                            .max_w(px(180.))
                            .truncate()
                            .font_weight(FontWeight::BOLD)
                            .child(room.title.clone()),
                    )
                    .on_click(move |_, window, cx| open(to.clone(), window, cx))
                    .named("open-chat"),
            )
            .child(
                row()
                    .flex_none()
                    .gap(px(2.))
                    .children(faces.collect::<Vec<_>>()),
            );
        let mine = me(cx);
        let body = match &self.messages {
            Loaded::Waiting => waiting_rows(3),
            Loaded::Failed(error) => failed(error, cx.listener(|this, _, _, cx| this.read(cx)), cx),
            Loaded::Ready(all) if all.is_empty() => {
                quiet(cx.text("projects.summary.noMessages"), cx)
            }
            Loaded::Ready(all) => {
                let lines = all.iter().enumerate().map(|(at, message)| {
                    let sender = &message.sender;
                    let own = sender.kind == "person" && sender.id == mine;
                    let to = Route::of(["chat", "c", room.id.as_str(), "m", message.id.as_str()]);
                    let text = if message.text.is_empty() {
                        cx.text("projects.summary.inChat")
                    } else {
                        message.text.clone().into()
                    };
                    let said = format!("{} \u{b7} {}", sender.name, cx.short(message.sent_at));
                    let words = div()
                        .id(("message", at))
                        .pressed(paint.focus_ring)
                        .px(px(10.))
                        .py(px(6.))
                        .rounded(px(10.))
                        .bg(if own {
                            paint.primary_container
                        } else {
                            paint.surface_container
                        })
                        .when(own, |words| words.text_color(paint.on_primary_container))
                        .child(div().line_clamp(4).text_ellipsis().child(text))
                        .on_click(move |_, window, cx| open(to.clone(), window, cx));
                    row()
                        .items_start()
                        .gap(px(8.))
                        .child(person(
                            &sender.id,
                            sender.name.clone(),
                            sender.picture.clone(),
                            24.,
                            cx,
                        ))
                        .child(
                            column()
                                .flex_1()
                                .min_w_0()
                                .gap(px(2.))
                                .child(small(said, false, cx))
                                .child(words),
                        )
                });
                column().gap(px(10.)).children(lines.collect::<Vec<_>>())
            }
        };
        let write = (record.active() && room.may_post).then(|| {
            let hint = cx.text_with(
                "projects.summary.reply",
                &[("name", room.title.clone().into())],
            );
            self.draft
                .update(cx, |draft, cx| draft.set_placeholder(hint, window, cx));
            let none = self.draft.read(cx).value().trim().is_empty();
            row()
                .gap(px(6.))
                .child(
                    div()
                        .relative()
                        .flex_1()
                        .child(Input::new(&self.draft).small().off(self.busy, cx))
                        .named("chat-words"),
                )
                .child(
                    icon_button("send-chat", "send", cx.text("projects.summary.send"))
                        .disabled(none || self.busy)
                        .on_click(cx.listener(|this, _, window, cx| this.send(window, cx)))
                        .named("send-chat"),
                )
        });
        page.child(title)
            .child(body)
            .children(write)
            .named("project-chat")
            .into_any_element()
    }
}
