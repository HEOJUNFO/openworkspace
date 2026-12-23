//! One timeline: the messages of a conversation or of a thread in it, and the field below them. It holds its place
//! while older messages come in above, and stays at the end while new ones arrive.

use crate::{
    actions::Held,
    arrange,
    book::Book,
    catchup::CatchUp,
    composer::{Composer, Extra},
    draft::{Draft, Quoted},
    message, poll,
    receipts::Receipts,
    sending::Unsent,
    survey,
    tasks::{Wanted, ask_task},
    translate::Read,
    wire::{GetPost, GetRoom, ListPosts, Post, Posts, Room},
};
use gpui::{
    AnyElement, App, AppContext, Context, Entity, FollowMode, IntoElement, ListAlignment,
    ListOffset, ListState, ParentElement, Render, SharedString, Styled, Subscription, Window, div,
    list, px,
};
use ows_api::chat;
use ows_ui::{
    Calls, Loaded, Named, News, Paints, When, Words, Workspace,
    parts::{column, empty, failed, icon_button, row, toast, toast_problem, waiting_rows},
};
use std::collections::{HashMap, HashSet};

/// Messages of one person closer together than this stand under one head.
const TOGETHER: i64 = 5 * 60 * 1000;
const PAGE: i64 = 50;

#[derive(Clone, Debug, PartialEq)]
pub enum Row {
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

pub struct Timeline {
    pub book: Entity<Book>,
    pub room: Room,
    pub thread: Option<String>,
    pub root: Option<Post>,
    state: Loaded<()>,
    posts: Vec<Post>,
    older: bool,
    newer: bool,
    reading: bool,
    pub rows: Vec<Row>,
    places: HashMap<String, usize>,
    pub list: ListState,
    /// Where the person had read to when they came, for the line above what is new.
    came_at: Option<i64>,
    read_to: i64,
    pub unsent: Vec<Unsent>,
    pub composer: Entity<Composer>,
    /// What the person recalled just now, to be written again.
    pub recalled: HashMap<String, String>,
    pub hovered: Option<String>,
    pub held: Option<Held>,
    /// The person marked something unread here: it stays so until they go on.
    pub kept_unread: bool,
    /// The message a link led to.
    pub target: Option<String>,
    /// What is picked of the polls that are answered with a button, by the poll.
    pub picked: HashMap<String, Vec<i64>>,
    /// The messages whose cards are doing something.
    pub busy: HashSet<String>,
    /// The recordings whose words are shown.
    pub unfolded: HashSet<String>,
    /// The messages of people one has blocked that are shown nevertheless.
    pub revealed: HashSet<String>,
    /// The messages in the reader's own language.
    pub read_in: HashMap<String, Read>,
    pub receipts: Receipts,
    /// What the agent can sum up of what was unread when the conversation was opened.
    pub catchup: Option<(Entity<CatchUp>, Subscription)>,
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
        let composer = {
            let (book, room, thread) = (book.clone(), room.clone(), thread.clone());
            cx.new(|cx| Composer::new(book, room, thread, window, cx))
        };
        let written = cx.subscribe_in(&composer, window, Self::written);
        let extra = cx.subscribe_in(&composer, window, |this, _, extra: &Extra, window, cx| {
            this.add(extra, window, cx);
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
            composer,
            recalled: HashMap::new(),
            hovered: None,
            held: None,
            kept_unread: false,
            target: message.clone(),
            picked: HashMap::new(),
            busy: HashSet::new(),
            unfolded: HashSet::new(),
            revealed: HashSet::new(),
            read_in: HashMap::new(),
            receipts: Receipts::default(),
            catchup: None,
            _subscriptions: vec![written, extra, live, back],
        };
        // One that was under way when the client ended may have arrived: sending it again under its id is safe.
        let unsent: Option<Vec<Unsent>> = Workspace::of(cx).store.choice(&this.unsent_place());
        this.unsent = unsent.unwrap_or_default();
        for id in this
            .unsent
            .iter()
            .map(|unsent| unsent.id.clone())
            .collect::<Vec<_>>()
        {
            this.deliver(&id, window, cx);
        }
        this.read(message, window, cx);
        this.watch_receipts(window, cx);
        this.watch_end(window, cx);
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
        self.translate_all(cx);
    }
    pub fn put(&mut self, post: Post) {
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
        let about = [
            "conversation.",
            "member.",
            "membership.",
            "preference.",
            "policy.",
            "agent.",
            "ephemeral.",
        ];
        if about.iter().any(|about| kind.starts_with(about)) {
            self.read_room(cx);
        }
        let of_message = [
            "message.",
            "reaction.changed",
            "read.changed",
            "thread.",
            "call.",
            "agent.disputed",
            "ephemeral.displayed",
        ];
        let thread = given("thread");
        if kind == "message.created" && thread == self.thread.as_deref() {
            if !self.newer {
                self.read_newer(cx);
            }
            // Whoever answers follows the thread from then on, and its replies are counted at its root.
            if let Some(root) = thread {
                self.read_one(root, cx);
            }
        } else if of_message.iter().any(|about| kind.starts_with(about)) {
            // A reply changes what stands under the message its thread began with.
            for id in [given("message"), thread].into_iter().flatten() {
                self.read_one(id, cx);
            }
        }
    }

    /// Reads what the conversation is now: its name, who is in it, and what one may do there.
    fn read_room(&mut self, cx: &mut Context<Self>) {
        let input = chat::ConversationGetInput {
            conversation: self.room.id.clone(),
            ..Default::default()
        };
        cx.call::<GetRoom>(input, |this, answer, cx| {
            let Ok(room) = answer else { return };
            this.room = room.clone();
            this.composer.update(cx, |composer, cx| {
                composer.room = room;
                cx.notify();
            });
        });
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
    pub fn latest(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.target = None;
        if self.newer {
            self.read(None, window, cx);
        }
        self.list.scroll_to_end();
        cx.notify();
    }

    /// Asks for what is posted as a card of its own.
    fn add(&mut self, extra: &Extra, window: &mut Window, cx: &mut Context<Self>) {
        let thread = self.thread.clone();
        match extra {
            Extra::Poll => poll::ask_poll(&self.room, thread, window, cx),
            Extra::Survey => survey::ask_survey(&self.room, thread, window, cx),
            Extra::Meeting => arrange::ask_meeting(&self.room, thread, window, cx),
            Extra::Task => {
                let room = self.room.clone();
                let me = Workspace::of(cx).me.user.id.clone();
                let mut people = vec![(me.clone(), cx.text("chat.you"))];
                let others = room.people().iter().filter(|one| one.id != me);
                people.extend(others.map(|one| (one.id.clone(), one.name.clone().into())));
                // A space has a list of its own, which its board names. Elsewhere the task is one's own.
                if !room.is_space() {
                    let wanted = Wanted {
                        people: people.into_iter().take(1).collect(),
                        ..Wanted::default()
                    };
                    return ask_task(wanted, told_task, window, cx);
                }
                let input = chat::TodosBoardInput {
                    conversation: room.id.clone(),
                };
                cx.call_in::<chat::TodosBoard>(window, input, |_, board, window, cx| match board {
                    Ok(board) => {
                        let wanted = Wanted {
                            list: Some(board.list),
                            people,
                            ..Wanted::default()
                        };
                        ask_task(wanted, told_task, window, cx);
                    }
                    Err(error) => toast_problem(&error, window, cx),
                });
            }
        }
    }

    pub fn quote(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(post) = self.post(id) else { return };
        let quoted = Quoted {
            id: post.id.clone(),
            name: post.sender.name.clone(),
            words: post.line(cx).to_string(),
        };
        self.composer
            .update(cx, |composer, cx| composer.quote(quoted, window, cx));
    }
    pub fn edit(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(post) = self.post(id).cloned() {
            self.composer
                .update(cx, |composer, cx| composer.edit(&post, window, cx));
        }
    }
    /// Puts a text into the field, to be sent again.
    pub fn write(&mut self, text: String, window: &mut Window, cx: &mut Context<Self>) {
        let draft = Draft {
            text,
            ..Default::default()
        };
        self.composer
            .update(cx, |composer, cx| composer.show(draft, window, cx));
    }

    /// The messages that are there, in their order, without the one a thread began with.
    pub fn posts(&self) -> impl DoubleEndedIterator<Item = &Post> {
        self.posts.iter()
    }
    /// Lets go of the messages that are not to be kept.
    pub fn keep_posts(&mut self, keep: impl FnMut(&Post) -> bool) {
        self.posts.retain(keep);
    }
    /// Lays a message out again, after its height may have changed.
    pub fn measure(&mut self, id: &str, cx: &mut Context<Self>) {
        if let Some(at) = self.row_of(id) {
            self.list.remeasure_items(at..at + 1);
        }
        cx.notify();
    }

    pub fn measure_new(&mut self, cx: &mut Context<Self>) {
        if let Some(at) = self.rows.iter().position(|row| *row == Row::New) {
            self.list.remeasure_items(at..at + 1);
        }
        cx.notify();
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
    pub fn row_of(&self, id: &str) -> Option<usize> {
        let is_it = |row: &Row| matches!(row, Row::Post { id: here, .. } if here == id);
        self.rows.iter().position(is_it)
    }

    /// Lays the messages out as rows, and tells the list only what differs, so that it keeps its place.
    pub fn lay(&mut self, cx: &mut Context<Self>) {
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
        if self.rows.contains(&Row::New) {
            self.offer_summary(cx);
        }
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
            || self.sums_up(cx)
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
            Some(Row::New) => {
                let line = row()
                    .w_full()
                    .relative()
                    .gap(px(12.))
                    .px(px(20.))
                    .py(px(4.))
                    .text_size(px(12.))
                    .text_color(paint.error)
                    .child(line(paint.error))
                    .child(cx.text("chat.unread"))
                    .named("new-line");
                let catchup = self.catchup.as_ref().map(|(catchup, _)| catchup.clone());
                column()
                    .w_full()
                    .child(line)
                    .children(catchup)
                    .into_any_element()
            }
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
            .child(self.composer.clone())
            .children(self.held_view())
    }
}

fn told_task(_: String, window: &mut Window, cx: &mut App) {
    toast(cx.text("chat.addedToTasks"), window, cx);
}
