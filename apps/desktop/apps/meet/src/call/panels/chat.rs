//! What people in the call write to each other. It stays with the call.

use super::super::Room;
use gpui::{
    AppContext, Context, Entity, FontWeight, ListAlignment, ListState, Render, Subscription,
    Window, div, list, prelude::*, px,
};
use gpui_component::input::{InputEvent, Textarea, TextareaState};
use ows_api::{
    meet::{MessageList, MessageListInput, MessagePost, MessagePostInput, message_list::Message},
    rtc::call_get::Participant,
};
use ows_ui::{
    Calls as _, Loaded, Named, Paints, When, Words, Workspace,
    parts::{column, failed, icon_button, quiet, row, toast_problem, waiting_rows},
    people::person,
};

pub struct Chat {
    room: Entity<Room>,
    messages: Loaded<Vec<Message>>,
    list: ListState,
    input: Entity<TextareaState>,
    /// Whether the person sees them now. What came while they did not is counted.
    open: bool,
    read: usize,
    sends: bool,
    _subscriptions: Vec<Subscription>,
}

impl Chat {
    pub fn new(room: Entity<Room>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let placeholder = cx.text("meet.chat.placeholder");
        let input = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(1, 5)
                .submit_on_enter(true)
                .placeholder(placeholder)
        });
        let entered = cx.subscribe_in(&input, window, |chat, _, event, window, cx| {
            if let InputEvent::PressEnter { shift: false, .. } = event {
                chat.send(window, cx);
            }
        });
        let followed = cx.follow(&["meet.message."], Self::fetch);
        let mut chat = Self {
            room,
            messages: Loaded::Waiting,
            list: ListState::new(0, ListAlignment::Bottom, px(400.)),
            input,
            open: false,
            read: 0,
            sends: false,
            _subscriptions: vec![entered, followed],
        };
        chat.fetch(cx);
        chat
    }

    pub fn unread(&self) -> usize {
        let known = self.messages.ready().map_or(0, Vec::len);
        known.saturating_sub(self.read)
    }

    pub fn open(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.open = open;
        if open {
            self.read = self.messages.ready().map_or(0, Vec::len);
            self.input.update(cx, |input, cx| input.focus(window, cx));
        }
        cx.notify();
    }

    fn fetch(&mut self, cx: &mut Context<Self>) {
        let Some(call) = self.room.read(cx).id().map(str::to_owned) else {
            return;
        };
        cx.call::<MessageList>(MessageListInput { call }, |chat, answer, _| {
            // What was written before the person came is not new to count.
            let first = chat.messages.ready().is_none();
            chat.messages.take(answer.map(|answer| answer.messages));
            let known = chat.messages.ready().map_or(0, Vec::len);
            if first || chat.open {
                chat.read = known;
            }
            let shown = chat.list.item_count();
            if known > shown {
                chat.list.splice(shown..shown, known - shown);
            } else if known < shown {
                chat.list.reset(known);
            }
        });
    }

    fn send(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.input.read(cx).value().trim().to_owned();
        let Some(call) = self.room.read(cx).id().map(str::to_owned) else {
            return;
        };
        if text.is_empty() || self.sends {
            return;
        }
        self.sends = true;
        let input = MessagePostInput {
            call,
            text: Some(text),
            files: None,
        };
        cx.call_in::<MessagePost>(window, input, |chat, answer, window, cx| {
            chat.sends = false;
            match answer {
                Ok(_) => {
                    // What was written stays in the field until it is sent.
                    chat.input
                        .update(cx, |input, cx| input.set_value("", window, cx));
                    chat.fetch(cx);
                }
                Err(error) => toast_problem(&error, window, cx),
            }
        });
        cx.notify();
    }

    fn message(&self, at: usize, cx: &gpui::App) -> gpui::AnyElement {
        let Some(message) = self.messages.ready().and_then(|all| all.get(at)) else {
            return div().into_any_element();
        };
        let paint = cx.paint();
        let id = message.author.id.clone().unwrap_or_default();
        let name = message.author.name.clone().unwrap_or_default();
        let mine = Workspace::of(cx).me.user.id == id;
        let room = self.room.read(cx);
        let known = |it: &&Participant| it.user.id == id;
        let picture = room
            .people()
            .find(known)
            .and_then(|it| it.user.picture.clone());
        let shown = if mine {
            cx.text("meet.call.you")
        } else {
            name.clone().into()
        };
        let files = message.files.as_ref().map_or(0, Vec::len);
        row()
            .items_start()
            .px(px(20.))
            .py(px(8.))
            .gap(px(12.))
            .child(person(&id, name, picture, 32., cx))
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .gap(px(2.))
                    .child(
                        row()
                            .gap(px(8.))
                            .child(
                                div()
                                    .truncate()
                                    .font_weight(FontWeight::MEDIUM)
                                    .child(shown),
                            )
                            .child(quiet(cx.short(message.at), cx)),
                    )
                    .children((!message.text.is_empty()).then(|| div().child(message.text.clone())))
                    .children((files > 0).then(|| {
                        let text = cx.text_with("meet.chat.files", &[("count", files.into())]);
                        div().text_color(paint.on_surface_variant).child(text)
                    })),
            )
            .into_any_element()
    }
}

impl Render for Chat {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let content = match &self.messages {
            Loaded::Waiting => waiting_rows(4).into_any_element(),
            Loaded::Failed(error) => {
                let chat = cx.entity();
                let again = move |_: &_, _: &mut Window, cx: &mut gpui::App| {
                    chat.update(cx, Self::fetch);
                };
                failed(error, again, cx).into_any_element()
            }
            Loaded::Ready(messages) if messages.is_empty() => {
                ows_ui::parts::empty("chat", cx.text("meet.chat.none"), None, cx).into_any_element()
            }
            Loaded::Ready(_) => {
                let chat = cx.entity();
                list(self.list.clone(), move |at, _, cx| {
                    chat.read(cx).message(at, cx)
                })
                .size_full()
                .into_any_element()
            }
        };
        column()
            .size_full()
            .child(
                quiet(cx.text("meet.chat.note"), cx)
                    .mx(px(20.))
                    .mb(px(8.))
                    .p(px(12.))
                    .rounded(px(8.))
                    .bg(paint.surface_container),
            )
            .child(div().flex_1().min_h_0().child(content))
            .child(
                row()
                    .flex_none()
                    .items_end()
                    .p(px(16.))
                    .gap(px(8.))
                    .child(
                        div()
                            .relative()
                            .flex_1()
                            .min_w_0()
                            .child(Textarea::new(&self.input))
                            .named("message"),
                    )
                    .child(
                        div().relative().child(
                            icon_button("send", "send", cx.text("meet.chat.send"))
                                .loading(self.sends)
                                .on_click(cx.listener(|chat, _, window, cx| chat.send(window, cx)))
                                .named("send"),
                        ),
                    ),
            )
    }
}
