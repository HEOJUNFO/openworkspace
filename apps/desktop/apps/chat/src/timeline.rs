//! One timeline: the messages of a conversation or of a thread in it, and the field below them. It holds its place
//! while older messages come in above, and stays at the end while new ones arrive.

use crate::{
    actions::Held,
    book::Book,
    message,
    wire::{EditPost, GetPost, ListPosts, Post, Posts, Room, SendPost},
};
use gpui::{
    AnyElement, AppContext, Context, Entity, FollowMode, IntoElement, ListAlignment, ListOffset,
    ListState, ParentElement, Render, SharedString, Styled, Subscription, Window, div, list,
    prelude::*, px,
};
use gpui_component::{
    Disableable,
    button::ButtonVariants,
    input::{InputEvent, Textarea, TextareaState},
};
use ows_api::chat;
use ows_ui::{
    CallError, Calls, Loaded, Named, News, Paints, When, Words, Workspace,
    parts::{column, empty, failed, icon_button, quiet, row, symbol, toast_problem, waiting_rows},
};
use std::collections::HashMap;

/// Messages of one person closer together than this stand under one head.
const TOGETHER: i64 = 5 * 60 * 1000;
const PAGE: i64 = 50;

#[derive(Clone, Debug, PartialEq)]
enum Row {
    Day(SharedString),
    /// Everything below is new to the person.
    New,
    /// `headed` shows who wrote it; one that follows closely does not.
    Post {
        id: String,
        headed: bool,
    },
    Unsent(String),
}

/// A message on its way, or one that did not get through.
pub struct Unsent {
    pub id: String,
    pub text: String,
    pub quote: Option<String>,
    pub problem: Option<CallError>,
}

pub struct Timeline {
    pub book: Entity<Book>,
    pub room: Room,
    pub thread: Option<String>,
    root: Option<Post>,
    state: Loaded<()>,
    posts: Vec<Post>,
    older: bool,
    newer: bool,
    reading: bool,
    rows: Vec<Row>,
    places: HashMap<String, usize>,
    list: ListState,
    /// Where the person had read to when they came, for the line above what is new.
    came_at: Option<i64>,
    read_to: i64,
    unsent: Vec<Unsent>,
    field: Entity<TextareaState>,
    /// The message that is answered, or the one that is written anew.
    quoted: Option<String>,
    edited: Option<String>,
    /// What the person recalled just now, to be written again.
    pub recalled: HashMap<String, String>,
    pub hovered: Option<String>,
    pub held: Option<Held>,
    /// The person marked something unread here: it stays so until they go on.
    pub kept_unread: bool,
    /// The message a link led to.
    pub target: Option<String>,
    _subscriptions: Vec<Subscription>,
}

impl Timeline {
    pub fn new(
        book: Entity<Book>,
        room: Room,
        thread: Option<String>,
        message: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let placeholder = match thread {
            Some(_) => cx.text("chat.replyPlaceholder"),
            None => cx.text_with(
                "chat.messagePlaceholder",
                &[("name", (&room.name(cx).to_string()).into())],
            ),
        };
        let field = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(1, 10)
                .submit_on_enter(true)
                .placeholder(placeholder)
        });
        let entered = cx.subscribe_in(&field, window, |this, _, event, window, cx| {
            if let InputEvent::PressEnter { shift: false, .. } = event {
                this.send(window, cx);
            }
        });
        let live = cx.subscribe(&Workspace::hub(cx), |this, _, news, cx| this.hear(news, cx));
        let back = cx.observe_window_activation(window, Self::mark_read_in);
        let list = ListState::new(0, ListAlignment::Bottom, px(600.));
        list.set_follow_mode(FollowMode::Tail);
        let view = cx.weak_entity();
        list.set_scroll_handler(move |event, window, cx| {
            let (first, last) = (event.visible_range.start, event.visible_range.end);
            view.update(cx, |this, cx| {
                if first < 8 && this.older {
                    this.read_older(cx);
                }
                if last + 8 > this.rows.len() && this.newer {
                    this.read_newer(cx);
                }
                this.mark_read(window, cx);
                cx.notify();
            })
            .ok();
        });
        let came_at = room.read_position;
        let mut this = Self {
            book,
            room,
            thread,
            root: None,
            state: Loaded::Waiting,
            posts: vec![],
            older: false,
            newer: false,
            reading: false,
            rows: vec![],
            places: HashMap::new(),
            list,
            came_at,
            read_to: came_at.unwrap_or(0),
            unsent: vec![],
            field,
            quoted: None,
            edited: None,
            recalled: HashMap::new(),
            hovered: None,
            held: None,
            kept_unread: false,
            target: message.clone(),
            _subscriptions: vec![entered, live, back],
        };
        // Whoever opens a conversation or a thread writes there next, not where they wrote before.
        this.field.update(cx, |field, cx| field.focus(window, cx));
        this.read(message, window, cx);
        this
    }

    fn page(&self) -> chat::MessageListInput {
        chat::MessageListInput {
            conversation: self.room.id.clone(),
            thread: self.thread.clone(),
            limit: Some(PAGE),
            ..Default::default()
        }
    }

    /// Reads the latest messages, or those around one.
    fn read(&mut self, around: Option<String>, window: &Window, cx: &mut Context<Self>) {
        let mut input = self.page();
        input.around = around.clone();
        cx.call_in::<ListPosts>(window, input, move |this, answer, window, cx| {
            match answer {
                Ok(page) => {
                    this.posts.clear();
                    (this.older, this.newer) = (page.older, page.newer);
                    this.root = page.root.clone();
                    this.state = Loaded::Ready(());
                    this.take(page, cx);
                    match around.and_then(|id| this.row_of(&id)) {
                        Some(at) => this.list.scroll_to_reveal_item(at),
                        None => this.list.scroll_to_end(),
                    }
                    this.mark_read(window, cx);
                }
                Err(error) => this.state = Loaded::Failed(error),
            }
            cx.notify();
        });
    }

    fn read_older(&mut self, cx: &mut Context<Self>) {
        let Some(first) = self.posts.first().map(|post| post.position) else {
            return;
        };
        if std::mem::replace(&mut self.reading, true) {
            return;
        }
        let mut input = self.page();
        input.before = Some(first);
        cx.call::<ListPosts>(input, |this, answer, cx| {
            this.reading = false;
            if let Ok(page) = answer {
                this.older = page.older;
                this.take(page, cx);
            }
        });
    }

    /// Reads what came after the last message that is shown.
    fn read_newer(&mut self, cx: &mut Context<Self>) {
        if std::mem::replace(&mut self.reading, true) {
            return;
        }
        let mut input = self.page();
        input.after = Some(self.posts.last().map_or(0, |post| post.position));
        cx.call::<ListPosts>(input, |this, answer, cx| {
            this.reading = false;
            if let Ok(page) = answer {
                this.newer = page.newer;
                this.take(page, cx);
            }
        });
    }

    fn take(&mut self, page: Posts, cx: &mut Context<Self>) {
        for post in page.messages {
            self.put(post);
        }
        self.lay(cx);
    }
    fn put(&mut self, post: Post) {
        self.unsent.retain(|unsent| unsent.id != post.id);
        let at = self
            .posts
            .binary_search_by_key(&post.position, |kept| kept.position);
        match at {
            Ok(at) => self.posts[at] = post,
            Err(at) => self.posts.insert(at, post),
        }
    }

    fn hear(&mut self, news: &News, cx: &mut Context<Self>) {
        let event = match news {
            News::Event(event) => event,
            News::Reread => return self.read_newer(cx),
            _ => return,
        };
        let given = |name: &str| event.data.get(name).and_then(|value| value.as_str());
        if given("conversation") != Some(&self.room.id) {
            return;
        }
        let Some(kind) = event.kind.strip_prefix("chat.") else {
            return;
        };
        let thread = given("thread");
        if kind == "message.created" && thread == self.thread.as_deref() {
            if !self.newer {
                self.read_newer(cx);
            }
        } else if kind.starts_with("message.")
            || matches!(kind, "reaction.changed" | "read.changed")
        {
            // A reply changes what stands under the message its thread began with.
            for id in [given("message"), thread].into_iter().flatten() {
                self.read_one(id, cx);
            }
        }
    }

    pub fn read_one(&mut self, id: &str, cx: &mut Context<Self>) {
        let is_root = self.root.as_ref().is_some_and(|root| root.id == id);
        if !is_root && !self.posts.iter().any(|post| post.id == id) {
            return;
        }
        let input = chat::MessageGetInput {
            conversation: self.room.id.clone(),
            message: id.to_owned(),
            ..Default::default()
        };
        cx.call::<GetPost>(input, move |this, answer, cx| {
            let Ok(post) = answer else { return };
            this.changed(post, cx);
        });
    }
    /// Takes a message as it is now.
    pub fn changed(&mut self, post: Post, cx: &mut Context<Self>) {
        if self.root.as_ref().is_some_and(|root| root.id == post.id) {
            self.root = Some(post);
        } else {
            self.put(post);
        }
        self.lay(cx);
    }

    /// Goes to a message: at once where it is laid out, else by reading what stands around it.
    pub fn jump(&mut self, id: &str, window: &Window, cx: &mut Context<Self>) {
        self.target = Some(id.to_owned());
        match self.row_of(id) {
            Some(at) => self.list.scroll_to_reveal_item(at),
            None => self.read(Some(id.to_owned()), window, cx),
        }
        cx.notify();
    }
    /// Goes back to what was said last.
    fn latest(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.target = None;
        if self.newer {
            self.read(None, window, cx);
        }
        self.list.scroll_to_end();
        cx.notify();
    }

    pub fn quote(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.edited = None;
        self.quoted = Some(id.to_owned());
        self.field.update(cx, |field, cx| field.focus(window, cx));
        cx.notify();
    }
    pub fn edit(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(text) = self.post(id).map(|post| post.text.clone()) else {
            return;
        };
        self.quoted = None;
        self.edited = Some(id.to_owned());
        self.write(text, window, cx);
    }
    /// Puts a text into the field.
    pub fn write(&mut self, text: String, window: &mut Window, cx: &mut Context<Self>) {
        self.field.update(cx, |field, cx| {
            field.set_value(text, window, cx);
            field.focus(window, cx);
        });
        cx.notify();
    }
    /// Gives up answering or editing. Says whether there was something to give up.
    fn give_up(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.edited.take().is_some() {
            self.write(String::new(), window, cx);
            return true;
        }
        cx.notify();
        self.quoted.take().is_some()
    }

    pub fn post_mut(&mut self, id: &str) -> Option<&mut Post> {
        if self.root.as_ref().is_some_and(|root| root.id == id) {
            return self.root.as_mut();
        }
        self.posts.get_mut(*self.places.get(id)?)
    }
    pub fn post(&self, id: &str) -> Option<&Post> {
        if let Some(root) = self.root.as_ref().filter(|root| root.id == id) {
            return Some(root);
        }
        self.posts.get(*self.places.get(id)?)
    }
    fn row_of(&self, id: &str) -> Option<usize> {
        let is_it = |row: &Row| matches!(row, Row::Post { id: here, .. } if here == id);
        self.rows.iter().position(is_it)
    }

    /// Lays the messages out as rows, and tells the list only what differs, so that it keeps its place.
    fn lay(&mut self, cx: &mut Context<Self>) {
        let me = Workspace::of(cx).me.user.id.clone();
        let mut rows: Vec<Row> = vec![];
        let mut before: Option<&Post> = None;
        let mut marked = self.thread.is_some();
        for post in self.root.iter().chain(&self.posts) {
            let day: SharedString = cx.clock().day(post.sent_at).into();
            let new_day = before
                .is_none_or(|before| SharedString::from(cx.clock().day(before.sent_at)) != day);
            if new_day {
                rows.push(Row::Day(day));
            }
            let is_new = self.came_at.is_some_and(|came_at| post.position > came_at);
            let begins = !marked && is_new && post.notice.is_none() && !post.is_mine(&me);
            if begins {
                rows.push(Row::New);
                marked = true;
            }
            let follows = before.is_some_and(|before| {
                before.sender.id == post.sender.id
                    && before.notice.is_none()
                    && post.sent_at - before.sent_at < TOGETHER
            });
            rows.push(Row::Post {
                id: post.id.clone(),
                headed: new_day || begins || !follows,
            });
            before = Some(post);
        }
        let places = self.posts.iter().enumerate();
        self.places = places.map(|(at, post)| (post.id.clone(), at)).collect();
        rows.extend(
            self.unsent
                .iter()
                .map(|unsent| Row::Unsent(unsent.id.clone())),
        );

        let same = |(one, other): &(&Row, &Row)| one == other;
        let head = self.rows.iter().zip(&rows).take_while(same).count();
        let most = self.rows.len().min(rows.len()) - head;
        let ends = self.rows.iter().rev().zip(rows.iter().rev());
        let tail = ends.take(most).take_while(same).count();
        // What stands at the top may be replaced itself, such as the name of the day: hold on to the message below it.
        let top = self.list.logical_scroll_top();
        let held = self
            .rows
            .iter()
            .enumerate()
            .skip(top.item_ix)
            .find_map(|(at, row)| {
                matches!(row, Row::Post { .. }).then(|| (row.clone(), at == top.item_ix))
            });
        let follows = self.list.is_following_tail();
        self.list
            .splice(head..self.rows.len() - tail, rows.len() - tail - head);
        self.rows = rows;
        if let (false, Some((held, whole))) = (follows, held)
            && let Some(at) = self.rows.iter().position(|row| *row == held)
        {
            self.list.scroll_to(ListOffset {
                item_ix: at,
                offset_in_item: if whole { top.offset_in_item } else { px(0.) },
            });
        }
        cx.notify();
    }

    fn mark_read_in(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.mark_read(window, cx);
    }
    /// Whoever sees the end of an active window has read it.
    fn mark_read(&mut self, window: &Window, cx: &mut Context<Self>) {
        let at_end = self.list.is_following_tail() || self.list.is_scrolled_to_end() == Some(true);
        let Some(last) = self.posts.last() else {
            return;
        };
        if !at_end
            || self.newer
            || self.kept_unread
            || last.position <= self.read_to
            || !window.is_window_active()
        {
            return;
        }
        self.read_to = last.position;
        let input = chat::ReadMarkInput {
            conversation: self.room.id.clone(),
            thread: self.thread.clone(),
            message: Some(last.id.clone()),
            all: None,
        };
        cx.call::<chat::ReadMark>(input, |_, _, _| {});
    }

    fn send(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.field.read(cx).value().trim().to_owned();
        if text.is_empty() || self.room.may("post", cx).is_err() {
            return;
        }
        if let Some(message) = self.edited.take() {
            return self.save(message, text, window, cx);
        }
        self.kept_unread = false;
        self.field
            .update(cx, |field, cx| field.set_value("", window, cx));
        let id = new_id();
        self.unsent.push(Unsent {
            id: id.clone(),
            text,
            quote: self.quoted.take(),
            problem: None,
        });
        self.lay(cx);
        self.list.scroll_to_end();
        self.deliver(&id, window, cx);
    }

    /// Saves a message that was written anew. Where that fails, the text stays in the field.
    fn save(&mut self, message: String, text: String, window: &Window, cx: &mut Context<Self>) {
        let input = chat::MessageEditInput {
            conversation: self.room.id.clone(),
            message: message.clone(),
            text,
            ..Default::default()
        };
        cx.call_in::<EditPost>(
            window,
            input,
            move |this, answer, window, cx| match answer {
                Ok(post) => {
                    this.changed(post, cx);
                    this.write(String::new(), window, cx);
                }
                Err(error) => {
                    this.edited = Some(message);
                    toast_problem(&error, window, cx);
                }
            },
        );
    }

    /// Sends what waits. The id stays the same, so that a second try never makes a second message.
    pub fn deliver(&mut self, id: &str, window: &Window, cx: &mut Context<Self>) {
        let Some(unsent) = self.unsent.iter_mut().find(|unsent| unsent.id == id) else {
            return;
        };
        unsent.problem = None;
        let input = chat::MessageSendInput {
            conversation: self.room.id.clone(),
            thread: self.thread.clone(),
            text: Some(unsent.text.clone()),
            quote: unsent.quote.clone(),
            id: Some(id.to_owned()),
            ..Default::default()
        };
        let id = id.to_owned();
        cx.call_in::<SendPost>(window, input, move |this, answer, _, cx| {
            match answer {
                Ok(post) => this.put(post),
                Err(error) => {
                    let mut unsent = this.unsent.iter_mut();
                    if let Some(unsent) = unsent.find(|unsent| unsent.id == id) {
                        unsent.problem = Some(error);
                    }
                }
            }
            this.lay(cx);
        });
        cx.notify();
    }

    fn row(&mut self, at: usize, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let line = |color| div().flex_1().h(px(1.)).bg(color);
        match self.rows.get(at) {
            Some(Row::Day(day)) => row()
                .w_full()
                .gap(px(12.))
                .px(px(20.))
                .py(px(8.))
                .text_size(px(12.))
                .text_color(paint.on_surface_variant)
                .child(line(paint.outline_variant))
                .child(day.clone())
                .child(line(paint.outline_variant))
                .into_any_element(),
            Some(Row::New) => row()
                .w_full()
                .relative()
                .gap(px(12.))
                .px(px(20.))
                .py(px(4.))
                .text_size(px(12.))
                .text_color(paint.error)
                .child(line(paint.error))
                .child(cx.text("chat.unread"))
                .named("new-line")
                .into_any_element(),
            Some(Row::Post { id, headed }) => match self.post(id) {
                Some(post) => message::draw(self, post, *headed, window, cx),
                None => div().into_any_element(),
            },
            Some(Row::Unsent(id)) => match self.unsent.iter().find(|unsent| unsent.id == *id) {
                Some(unsent) => message::draw_unsent(unsent, cx),
                None => div().into_any_element(),
            },
            None => div().into_any_element(),
        }
    }

    /// What the field is about: the message that is answered, or that one is written anew.
    fn above_field(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (icon, words, cancel) = if self.edited.is_some() {
            ("edit", cx.text("chat.editingMessage"), "chat.cancel")
        } else {
            let post = self.post(self.quoted.as_deref()?)?;
            let words = format!("{}: {}", post.sender.name, post.line(cx));
            ("format_quote", words.into(), "chat.quote.cancel")
        };
        let strip = row()
            .relative()
            .gap(px(8.))
            .pl(px(8.))
            .pb(px(4.))
            .child(symbol(icon).size(px(16.)))
            .child(quiet(words, cx).flex_1().min_w_0().truncate())
            .child(
                icon_button("give-up", "close", cx.text(cancel))
                    .on_click(cx.listener(|this, _, window, cx| _ = this.give_up(window, cx)))
                    .named("give-up"),
            );
        Some(strip.named("above-field").into_any_element())
    }

    fn compose(&self, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let frame = column().flex_none().px(px(20.)).pb(px(16.)).pt(px(4.));
        if let Err(why) = self.room.may("post", cx) {
            return frame
                .child(
                    div()
                        .p(px(12.))
                        .rounded(px(8.))
                        .bg(paint.surface_container)
                        .text_color(paint.on_surface_variant)
                        .child(why),
                )
                .into_any_element();
        }
        let nothing = self.field.read(cx).value().trim().is_empty();
        let label = cx.text("chat.messageField");
        frame
            .children(self.above_field(cx))
            .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" && this.give_up(window, cx) {
                    cx.stop_propagation();
                }
            }))
            .child(
                row()
                    .items_end()
                    .gap(px(4.))
                    .p(px(6.))
                    .border_1()
                    .border_color(paint.outline)
                    .rounded(px(8.))
                    .child(
                        div()
                            .relative()
                            .flex_1()
                            .min_w_0()
                            .child(
                                Textarea::new(&self.field)
                                    .appearance(false)
                                    .bordered(false)
                                    .aria_label(label),
                            )
                            .named(if self.thread.is_some() {
                                "thread-field"
                            } else {
                                "field"
                            }),
                    )
                    .child(
                        icon_button("send", "send", cx.text("chat.send"))
                            .disabled(nothing)
                            .on_click(cx.listener(|this, _, window, cx| this.send(window, cx)))
                            .named("send"),
                    ),
            )
            .into_any_element()
    }
}

impl Render for Timeline {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // What arrives while the end is in sight is read as it is drawn.
        self.mark_read(window, cx);
        let body = match &self.state {
            Loaded::Waiting => waiting_rows(6).into_any_element(),
            Loaded::Failed(error) => {
                let again = cx.listener(|this, _, window, cx| {
                    this.state = Loaded::Waiting;
                    this.read(None, window, cx);
                });
                failed(error, again, cx).into_any_element()
            }
            Loaded::Ready(()) if self.rows.is_empty() => {
                let (title, lead) = if self.room.kind() == "self" {
                    let title = self.room.name(cx);
                    (title, Some(cx.text("chat.self.empty")))
                } else {
                    (cx.text("chat.noMessagesYet"), None)
                };
                empty("chat", title, lead, cx).into_any_element()
            }
            Loaded::Ready(()) => list(self.list.clone(), cx.processor(Self::row))
                .size_full()
                .into_any_element(),
        };
        let away = self.newer || self.list.is_scrolled_to_end() == Some(false);
        let back = away.then(|| {
            let latest = icon_button("latest", "arrow_downward", cx.text("chat.latest"))
                .outline()
                .on_click(cx.listener(|this, _, window, cx| this.latest(window, cx)));
            let place = div().absolute().right(px(24.)).bottom(px(12.));
            place.child(latest.named("latest"))
        });
        column()
            .size_full()
            .min_w_0()
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(body)
                    .children(back)
                    .named("timeline"),
            )
            .child(self.compose(cx))
            .children(self.held_view())
    }
}

/// `m-` and a random UUID, as the page names its messages.
fn new_id() -> String {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).expect("the system gives random bytes");
    bytes[6] = bytes[6] & 0x0f | 0x40;
    bytes[8] = bytes[8] & 0x3f | 0x80;
    let hex: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
    let parts = [
        &hex[..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..],
    ];
    format!("m-{}", parts.join("-"))
}

#[cfg(test)]
mod tests {
    #[test]
    fn an_id_is_a_uuid_of_its_own() {
        let (one, other) = (super::new_id(), super::new_id());
        assert_eq!((one.len(), one != other), (38, true));
        assert_eq!(one.as_bytes()[16], b'4');
    }
}
