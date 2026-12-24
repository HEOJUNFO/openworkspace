//! What people in the call write to each other and the files they send with it. It stays with the call.

use super::{super::Room, attached::Attached, files, files::Files, mark};
use crate::page::parts::link;
use gpui::{
    AnyElement, App, AppContext, ClipboardEntry, ClipboardItem, Context, Entity, ExternalPaths,
    FontWeight, ListAlignment, ListState, Render, Subscription, Window, div, list, prelude::*, px,
};
use gpui_component::{
    Disableable,
    input::{InputEvent, Textarea, TextareaState},
};
use ows_api::{
    meet::{MessageList, MessageListInput, MessagePost, MessagePostInput, message_list::Message},
    rtc::call_get::Participant,
};
use ows_ui::{
    Calls as _, Loaded, Named, Paints, Route, When, Words, Workspace, open,
    parts::{column, failed, icon_button, quiet, row, toast_problem, waiting_rows},
    people::person,
};

pub struct Chat {
    room: Entity<Room>,
    messages: Loaded<Vec<Message>>,
    list: ListState,
    input: Entity<TextareaState>,
    /// The files of the message that is being written, and those of the messages that are there.
    pub(super) attached: Vec<Attached>,
    files: Entity<Files>,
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
        let files = cx.new(|_| Files::default());
        let known = cx.observe(&files, |chat, _, cx| {
            // A picture or a card is higher than the line that stood for it.
            chat.list.remeasure();
            cx.notify();
        });
        let mut chat = Self {
            room,
            messages: Loaded::Waiting,
            list: ListState::new(0, ListAlignment::Bottom, px(400.)),
            input,
            attached: vec![],
            files,
            open: false,
            read: 0,
            sends: false,
            _subscriptions: vec![entered, followed, known],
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

    pub(super) fn call(&self, cx: &App) -> String {
        self.room.read(cx).id().unwrap_or_default().to_owned()
    }

    fn fetch(&mut self, cx: &mut Context<Self>) {
        let call = self.call(cx);
        cx.call::<MessageList>(MessageListInput { call }, |chat, answer, cx| {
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
            let all = chat.messages.ready().into_iter().flatten();
            let files: Vec<_> = all
                .flat_map(|it| it.files.clone().unwrap_or_default())
                .collect();
            chat.files.update(cx, |known, cx| known.want(files, cx));
        });
    }

    fn paste(&mut self, item: &ClipboardItem, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let files = item.entries.iter().find_map(|entry| match entry {
            ClipboardEntry::ExternalPaths(paths) => Some(paths.paths().to_vec()),
            _ => None,
        });
        if let Some(files) = files {
            self.attach(files, window, cx);
            return true;
        }
        // Words that were copied with a picture of them are pasted as words.
        if item.text().is_some_and(|text| !text.trim().is_empty()) {
            return false;
        }
        let pictures = item.entries.iter().filter_map(|entry| match entry {
            ClipboardEntry::Image(image) => Some(image.clone()),
            _ => None,
        });
        let pictures: Vec<_> = pictures.collect();
        self.attach_pictures(&pictures, window, cx) > 0
    }

    /// Whether everything that belongs to the message is there.
    fn is_ready(&self) -> bool {
        self.attached.iter().all(|file| file.there().is_some())
    }

    fn send(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.input.read(cx).value().trim().to_owned();
        let files = self.attached.iter().filter_map(|file| file.there());
        let files: Vec<_> = files.map(str::to_owned).collect();
        if self.sends || !self.is_ready() || text.is_empty() && files.is_empty() {
            return;
        }
        self.sends = true;
        let input = MessagePostInput {
            call: self.call(cx),
            text: Some(text).filter(|text| !text.is_empty()),
            files: Some(files).filter(|files| !files.is_empty()),
        };
        cx.call_in::<MessagePost>(window, input, |chat, answer, window, cx| {
            chat.sends = false;
            match answer {
                Ok(_) => {
                    // What was written stays in the field until it is sent.
                    chat.input
                        .update(cx, |input, cx| input.set_value("", window, cx));
                    chat.attached.clear();
                    chat.fetch(cx);
                }
                Err(error) => toast_problem(&error, window, cx),
            }
        });
        cx.notify();
    }

    /// One message, with what is known of its files and of the one who wrote it.
    fn at(&self, at: usize, cx: &App) -> Option<(Message, Option<String>, Vec<Shown>)> {
        let message = self.messages.ready()?.get(at)?.clone();
        let room = self.room.read(cx);
        let known = |it: &&Participant| Some(&it.user.id) == message.author.id.as_ref();
        let author = room.people().find(known);
        let picture = author.and_then(|it| it.user.picture.clone());
        let files = self.files.read(cx);
        let files = message
            .files
            .iter()
            .flatten()
            .map(|id| files.get(id).cloned());
        let files = files.collect();
        Some((message, picture, files))
    }
}

/// A file of a message, or nothing while it is being asked for.
type Shown = Option<Option<ows_api::drive::file_list::File>>;

fn draw(chat: &Entity<Chat>, at: usize, window: &mut Window, cx: &mut App) -> AnyElement {
    let Some((message, picture, files)) = chat.read(cx).at(at, cx) else {
        return div().into_any_element();
    };
    let id = message.author.id.clone().unwrap_or_default();
    let name = message.author.name.clone().unwrap_or_default();
    let mine = Workspace::of(cx).me.user.id == id;
    let shown = if mine {
        cx.text("meet.call.you")
    } else {
        name.clone().into()
    };
    let known = chat.read(cx).files.clone();
    let files = files.into_iter().map(|file| match file {
        Some(file) => files::draw(&known, file.as_ref(), window, cx),
        None => div().h(px(44.)).into_any_element(),
    });
    let files: Vec<_> = files.collect();
    // What an agent wrote says so, whoever's agent it is.
    let agent = (message.by_agent == Some(true)).then(|| mark(cx));
    let head = row()
        .gap(px(8.))
        .child(
            div()
                .truncate()
                .font_weight(FontWeight::MEDIUM)
                .child(shown),
        )
        .children(agent)
        .child(quiet(cx.short(message.at), cx));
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
                .gap(px(4.))
                .child(head)
                .children((!message.text.is_empty()).then(|| div().child(message.text)))
                .children(files),
        )
        .into_any_element()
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
                list(self.list.clone(), move |at, window, cx| {
                    draw(&chat, at, window, cx)
                })
                .size_full()
                .into_any_element()
            }
        };
        let chat = cx.entity();
        let field = Textarea::new(&self.input).on_paste(move |item, window, cx| {
            chat.update(cx, |chat, cx| chat.paste(item, window, cx))
        });
        let attaches = icon_button("attach", "attach_file", cx.text("meet.attach"))
            .on_click(cx.listener(|chat, _, window, cx| chat.ask_files(window, cx)))
            .named("attach");
        let sends = icon_button("send", "send", cx.text("meet.chat.send"))
            .loading(self.sends)
            .disabled(!self.is_ready())
            .on_click(cx.listener(|chat, _, window, cx| chat.send(window, cx)))
            .named("send");
        let ground = paint.primary_container;
        let writes = column()
            .flex_none()
            .relative()
            .p(px(16.))
            .gap(px(8.))
            .drag_over::<ExternalPaths>(move |frame, _, _, _| frame.bg(ground))
            .on_drop(cx.listener(|chat, dropped: &ExternalPaths, window, cx| {
                chat.attach(dropped.paths().to_vec(), window, cx);
            }))
            .children(self.draw_attached(cx))
            .child(
                row()
                    .items_end()
                    .gap(px(4.))
                    .child(div().relative().child(attaches))
                    .child(
                        div()
                            .relative()
                            .flex_1()
                            .min_w_0()
                            .child(field)
                            .named("message"),
                    )
                    .child(div().relative().child(sends)),
            )
            .named("write");
        // What is meant for longer than the call is written in Chat.
        let leads = Workspace::of(cx).has("chat").then(|| {
            let then = |_: &_, window: &mut Window, cx: &mut App| {
                open(Route::of(["chat"]), window, cx);
            };
            let text = cx.text("meet.chat.openWorkspace");
            link("open-chat", text, then, cx).named("open-chat")
        });
        column()
            .size_full()
            .child(
                column()
                    .mx(px(20.))
                    .mb(px(8.))
                    .p(px(12.))
                    .gap(px(4.))
                    .items_start()
                    .rounded(px(8.))
                    .bg(paint.surface_container)
                    .child(quiet(cx.text("meet.chat.note"), cx))
                    .children(leads),
            )
            .child(div().flex_1().min_h_0().child(content))
            .child(writes)
    }
}
