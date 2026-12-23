//! Messages from anywhere, each with where it is: mentions, starred ones, threads and what a search finds; and the
//! spaces one can join.

use crate::{
    book::Book,
    faces::{cover, room_face},
    message::sender_face,
    place::{Place, RoomPlace, Terms},
    wire::{FindPosts, JoinRoom, ListMentions, ListThreads, Post},
};
use gpui::{
    AnyElement, App, AppContext, Context, Entity, FontWeight, IntoElement, ListAlignment,
    ListState, ParentElement, Render, SharedString, Styled, Subscription, Window, div, list,
    prelude::*, px,
};
use gpui_component::{
    Selectable, Sizable,
    button::{Button, ButtonVariants},
    calendar::Date,
    date_picker::{DatePicker, DatePickerEvent, DatePickerState},
    input::{Input, InputEvent, InputState},
};
use ows_api::chat;
use ows_ui::{
    CallError, Calls, Loaded, Named, Paints, When, Words, open,
    parts::{
        chip, column, count, empty, failed, heading, icon_button, main_head, quiet, row, symbol,
        toast_problem, waiting,
    },
    pick::choice_button,
};
use std::collections::HashSet;

/// What the list is of.
#[derive(Clone, Debug, PartialEq)]
pub enum Of {
    Mentions,
    Starred,
    Browse,
    /// Threads of one conversation, or of all.
    Threads(Option<String>),
    Search(Terms),
}
impl Of {
    pub fn place(place: &Place) -> Option<Self> {
        Some(match place {
            Place::Mentions => Self::Mentions,
            Place::Starred => Self::Starred,
            Place::Browse => Self::Browse,
            Place::Threads => Self::Threads(None),
            Place::Search(terms) => Self::Search(terms.clone()),
            _ => return None,
        })
    }
}

enum Line {
    Heading(&'static str),
    Nothing(&'static str),
    /// A message, and the name of its conversation where the list says it.
    Post(Box<Post>, Option<String>),
    Room(String),
    Space(Box<chat::conversation_browse::Conversation>),
}
/// Where the next page begins: after a place in the conversation, or at a mark the search gave.
enum Next {
    Before(i64),
    Cursor(String),
}
const PAGE: i64 = 30;

/// Which threads are shown.
#[derive(Clone, Copy, Default, PartialEq)]
struct Sieve {
    resolution: Option<&'static str>,
    followed: bool,
    unread: bool,
}

pub struct Found {
    book: Entity<Book>,
    pub of: Of,
    lines: Loaded<Vec<Line>>,
    next: Option<Next>,
    more: bool,
    list: ListState,
    words: Entity<InputState>,
    days: Entity<DatePickerState>,
    sieve: Sieve,
    /// The spaces that were asked for and wait for a manager.
    requested: HashSet<String>,
    turn: usize,
    _follows: Vec<Subscription>,
}

impl Found {
    pub fn new(book: Entity<Book>, of: Of, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let (hint, typed) = match &of {
            Of::Search(terms) => ("chat.searchWords", terms.words.clone()),
            Of::Threads(_) => ("chat.thread.search", String::new()),
            _ => ("chat.search", String::new()),
        };
        let hint = cx.text(hint);
        let words = cx.new(|cx| {
            let words = InputState::new(window, cx);
            words.placeholder(hint).default_value(typed)
        });
        let days = cx.new(|cx| DatePickerState::range(window, cx));
        if let Of::Search(terms) = &of {
            let day = |day: &Option<String>| day.as_ref()?.parse().ok();
            let range = Date::Range(day(&terms.after), day(&terms.before));
            days.update(cx, |days, cx| days.set_date(range, window, cx));
            words.update(cx, |words, cx| words.focus(window, cx));
        }
        let typed = cx.subscribe_in(&words, window, |this, _, event, window, cx| match event {
            InputEvent::PressEnter { .. } => this.submit(window, cx),
            InputEvent::Change if !matches!(this.of, Of::Search(_)) => this.soon(cx),
            _ => {}
        });
        let picked = cx.subscribe_in(&days, window, |this, _, _: &DatePickerEvent, window, cx| {
            this.submit(window, cx);
        });
        let mut this = Self {
            book,
            of,
            lines: Loaded::Waiting,
            next: None,
            more: false,
            list: ListState::new(0, ListAlignment::Top, px(400.)),
            words,
            days,
            sieve: Sieve::default(),
            requested: HashSet::new(),
            turn: 0,
            _follows: vec![typed, picked],
        };
        this.read(cx);
        let kinds: &[&'static str] = match &this.of {
            Of::Search(_) => &[],
            Of::Browse => &["chat.conversation.", "chat.membership."],
            Of::Starred => &["chat.message.", "chat.conversation.", "chat.preference."],
            _ => &["chat.message.", "chat.thread.", "chat.read."],
        };
        if !kinds.is_empty() {
            let follows = cx.follow(kinds, Self::refresh);
            this._follows.push(follows);
        }
        this
    }

    fn terms(&self, cx: &App) -> Terms {
        let Of::Search(terms) = &self.of else {
            return Terms::default();
        };
        let (after, before) = match self.days.read(cx).date() {
            Date::Range(after, before) => (after, before),
            Date::Single(day) => (day, day),
        };
        let day = |day: Option<jiff::civil::Date>| day.map(|day| day.to_string());
        Terms {
            words: self.words.read(cx).value().trim().to_owned(),
            after: day(after),
            before: day(before),
            ..terms.clone()
        }
    }
    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if matches!(self.of, Of::Search(_)) {
            self.look(self.terms(cx), window, cx);
        } else {
            self.read(cx);
        }
    }
    /// Searches for something else. The address follows, so that one can come back to it.
    fn look(&mut self, terms: Terms, window: &mut Window, cx: &mut Context<Self>) {
        self.of = Of::Search(terms.clone());
        self.read(cx);
        open(Place::Search(terms).route(), window, cx);
    }
    /// Looks once the person stopped writing.
    fn soon(&mut self, cx: &mut Context<Self>) {
        self.turn += 1;
        let turn = self.turn;
        cx.spawn(async move |this, cx| {
            let pause = std::time::Duration::from_millis(200);
            cx.background_executor().timer(pause).await;
            let _ = this.update(cx, |this, cx| {
                if this.turn == turn {
                    this.read(cx);
                }
            });
        })
        .detach();
    }

    pub fn read(&mut self, cx: &mut Context<Self>) {
        self.lines = Loaded::Waiting;
        self.list.reset(0);
        self.refresh(cx);
    }
    /// Reads the first page again; what is shown stays until it is there.
    fn refresh(&mut self, cx: &mut Context<Self>) {
        self.next = None;
        self.more = false;
        self.turn += 1;
        self.page(None, cx);
        cx.notify();
    }
    fn further(&mut self, cx: &mut Context<Self>) {
        if !self.more
            && let Some(next) = self.next.take()
        {
            self.more = true;
            self.page(Some(next), cx);
        }
    }

    fn page(&mut self, from: Option<Next>, cx: &mut Context<Self>) {
        let turn = self.turn;
        let later = from.is_some();
        let (before, cursor) = match from {
            Some(Next::Before(at)) => (Some(at), None),
            Some(Next::Cursor(mark)) => (None, Some(mark)),
            None => (None, None),
        };
        let words = self.words.read(cx).value().trim().to_owned();
        match self.of.clone() {
            Of::Mentions => {
                let limit = Some(PAGE);
                let input = chat::MentionListInput { before, limit };
                cx.call::<ListMentions>(input, move |this, found, cx| {
                    let next = |posts: &Vec<Post>| {
                        let last = posts.last().filter(|_| posts.len() >= PAGE as usize);
                        last.map(|post| Next::Before(post.position))
                    };
                    let found = found.map(|posts| (next(&posts), posts_of(posts)));
                    this.took(turn, later, found, cx);
                });
            }
            Of::Starred => {
                let limit = Some(PAGE);
                let input = chat::StarredListInput { limit, cursor };
                cx.call::<chat::StarredList>(input, move |this, found, cx| {
                    let found = found.map(|found| this.starred(found, later, cx));
                    this.took(turn, later, found, cx);
                });
            }
            Of::Browse => {
                let input = chat::ConversationBrowseInput {};
                cx.call::<chat::ConversationBrowse>(input, move |this, found, cx| {
                    let words = words.to_lowercase();
                    let fits = |space: &chat::conversation_browse::Conversation| {
                        let about = space.description.as_deref().unwrap_or_default();
                        space.name.to_lowercase().contains(&words)
                            || about.to_lowercase().contains(&words)
                    };
                    let line = |space| Line::Space(Box::new(space));
                    let found = found.map(|spaces| {
                        (
                            None,
                            spaces
                                .into_iter()
                                .filter(|space| fits(space))
                                .map(line)
                                .collect(),
                        )
                    });
                    this.took(turn, later, found, cx);
                });
            }
            Of::Threads(room) if words.is_empty() => {
                let input = chat::ThreadListInput {
                    conversation: room,
                    resolution: self.sieve.resolution.map(str::to_owned),
                    followed_only: Some(self.sieve.followed),
                    unread_only: Some(self.sieve.unread),
                    before,
                    limit: Some(PAGE),
                    ..Default::default()
                };
                cx.call::<ListThreads>(input, move |this, found, cx| {
                    let next = |posts: &Vec<Post>| {
                        let last = posts.last().filter(|_| posts.len() >= PAGE as usize)?;
                        let replies = last.message.replies.as_ref()?;
                        replies.last_position.map(Next::Before)
                    };
                    let found = found.map(|posts| (next(&posts), posts_of(posts)));
                    this.took(turn, later, found, cx);
                });
            }
            Of::Threads(conversation) => {
                let input = chat::MessageSearchInput {
                    conversation,
                    query: Some(words),
                    group_by: Some("thread".into()),
                    resolution: self.sieve.resolution.map(str::to_owned),
                    followed_only: Some(self.sieve.followed),
                    unread_only: Some(self.sieve.unread),
                    cursor,
                    limit: Some(PAGE),
                    ..Default::default()
                };
                self.search(input, turn, later, cx);
            }
            Of::Search(terms) if terms.words.is_empty() && terms.kind.is_none() => {
                self.took(turn, later, Ok((None, vec![])), cx);
            }
            Of::Search(terms) => {
                let day = |day: &Option<String>| -> Option<jiff::civil::Date> {
                    day.as_ref()?.parse().ok()
                };
                let zone = cx.clock().now().time_zone().clone();
                let begin = |day: jiff::civil::Date| {
                    let begin = day.to_zoned_datetime(zone.clone()).ok()?;
                    Some(begin.timestamp().as_millisecond())
                };
                let end = day(&terms.before).and_then(|day| day.tomorrow().ok());
                let input = chat::MessageSearchInput {
                    query: Some(terms.words).filter(|words| !words.is_empty()),
                    r#type: terms.kind,
                    conversation: terms.room,
                    sender: terms.sender,
                    after: day(&terms.after).and_then(&begin),
                    before: end.and_then(&begin),
                    cursor,
                    ..Default::default()
                };
                self.search(input, turn, later, cx);
            }
        }
    }
    fn search(
        &mut self,
        input: chat::MessageSearchInput,
        turn: usize,
        later: bool,
        cx: &mut Context<Self>,
    ) {
        cx.call::<FindPosts>(input, move |this, found, cx| {
            let found =
                found.map(|found| (found.cursor.map(Next::Cursor), posts_of(found.results)));
            this.took(turn, later, found, cx);
        });
    }

    /// Starred messages first, then the starred conversations.
    fn starred(
        &self,
        found: chat::StarredListOutput,
        later: bool,
        cx: &App,
    ) -> (Option<Next>, Vec<Line>) {
        let next = found.cursor.map(Next::Cursor);
        let line = |one: chat::starred_list::Message| {
            let mut post = Post::default();
            post.message = one.message;
            Line::Post(Box::new(post), Some(one.conversation_name))
        };
        let mut lines: Vec<Line> = found.messages.into_iter().map(line).collect();
        if later {
            return (next, lines);
        }
        if lines.is_empty() {
            lines.push(Line::Nothing("chat.noStarredMessages"));
        }
        let rooms = self.book.read(cx).all().iter();
        let rooms = rooms.filter(|room| room.starred == Some(true));
        let mut rooms: Vec<Line> = rooms.map(|room| Line::Room(room.id.clone())).collect();
        if rooms.is_empty() {
            rooms.push(Line::Nothing("chat.noStarred"));
        }
        let mut out = vec![Line::Heading("chat.starredConversations")];
        out.extend(rooms);
        out.push(Line::Heading("chat.starredMessages"));
        out.extend(lines);
        (next, out)
    }

    fn took(
        &mut self,
        turn: usize,
        later: bool,
        found: Result<(Option<Next>, Vec<Line>), CallError>,
        cx: &mut Context<Self>,
    ) {
        if turn != self.turn {
            return;
        }
        self.more = false;
        cx.notify();
        let (next, mut fresh) = match found {
            Ok(found) => found,
            // What is shown stays where only the next page did not come.
            Err(_) if later => return,
            Err(error) => {
                self.lines = Loaded::Failed(error);
                return;
            }
        };
        self.next = next;
        let Some(lines) = self.lines.ready_mut().filter(|_| later) else {
            let kept = self.list.logical_scroll_top();
            self.list.reset(fresh.len());
            self.list.scroll_to(kept);
            self.lines = Loaded::Ready(fresh);
            return;
        };
        // An answer on another page can belong to a thread that is already shown.
        let known = |line: &Line| match line {
            Line::Post(post, _) => lines
                .iter()
                .any(|line| matches!(line, Line::Post(one, _) if one.id == post.id)),
            _ => false,
        };
        fresh.retain(|line| !known(line));
        let count = lines.len();
        self.list.splice(count..count, fresh.len());
        lines.extend(fresh);
    }

    fn line(&mut self, at: usize, cx: &mut Context<Self>) -> AnyElement {
        let Some(lines) = self.lines.ready() else {
            return div().into_any_element();
        };
        if at + 5 > lines.len() && self.next.is_some() {
            let view = cx.weak_entity();
            cx.spawn(async move |_, cx| {
                let _ = view.update(cx, |this, cx| this.further(cx));
            })
            .detach();
        }
        match &lines[at] {
            Line::Heading(words) => div()
                .px(px(16.))
                .pt(px(16.))
                .pb(px(6.))
                .font_weight(FontWeight::BOLD)
                .child(cx.text(words))
                .into_any_element(),
            Line::Nothing(words) => {
                let words = quiet(cx.text(words), cx);
                words.px(px(16.)).py(px(8.)).into_any_element()
            }
            Line::Room(room) => self.room_line(room, cx),
            Line::Space(space) => self.space_line(space, cx),
            Line::Post(post, name) => self.post_line(post, name.as_ref(), cx),
        }
    }

    fn post_line(&self, post: &Post, name: Option<&String>, cx: &Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let book = self.book.read(cx);
        let room = book.room(&post.conversation);
        let hidden = |sender: &str| room.is_some_and(|room| room.blocks(sender));
        let where_it_is = match (room, name) {
            (Some(room), _) => room.name(cx),
            (None, Some(name)) => name.clone().into(),
            (None, None) => cx.text("chat.conversation"),
        };
        let threads = matches!(self.of, Of::Threads(_));
        let state = post.message.replies.clone().unwrap_or_default();
        let is_root = threads && post.thread.is_none();
        let place = RoomPlace::of(&post.conversation);
        let place = if is_root {
            place.thread(Some(&post.id))
        } else {
            place.thread(post.thread.as_deref()).message(&post.id)
        };
        let words = if hidden(&post.sender.id) {
            cx.text("chat.dm.hiddenPost")
        } else {
            post.line(cx)
        };
        let inside = (!threads && post.thread.is_some())
            .then(|| format!(" \u{b7} {}", cx.text("chat.inThread")));
        let in_one = matches!(self.of, Of::Threads(Some(_)));
        let where_it_is = (!in_one)
            .then(|| quiet(format!("{where_it_is}{}", inside.unwrap_or_default()), cx).truncate());
        let at = if is_root {
            state.last_at.unwrap_or(post.sent_at)
        } else {
            post.sent_at
        };
        let matched = post.thread_match.as_ref().and_then(|found| {
            let blocked = found.sender.as_deref().is_some_and(&hidden);
            let words = found.text.clone().unwrap_or_default();
            let words = if blocked {
                cx.text("chat.dm.hiddenPost")
            } else {
                crate::text::snippet(&words, 160).into()
            };
            (!words.is_empty()).then(|| quiet(words, cx).truncate())
        });
        let replies = is_root.then(|| {
            let replies = cx.text_with(
                "chat.replies",
                &[("count", state.replies.unwrap_or(0).into())],
            );
            let resolved = state.resolved.is_some().then(|| {
                chip(
                    cx.text("chat.thread.resolved"),
                    paint.surface_container_high,
                    paint.on_surface_variant,
                )
            });
            let followed = (state.following == Some(true)).then(|| symbol("star").size(px(13.)));
            row()
                .gap(px(6.))
                .children(followed)
                .child(quiet(replies, cx))
                .children(resolved)
        });
        let unread = state.unread.filter(|_| is_root).unwrap_or(0);
        let new = post.unread_mention == Some(true);
        let route = place.route();
        let unstar = matches!(self.of, Of::Starred).then(|| {
            let (room, message) = (post.conversation.clone(), post.id.clone());
            icon_button(
                SharedString::from(format!("unstar {message}")),
                "star",
                cx.text("chat.message.unstar"),
            )
            .small()
            .on_click(cx.listener(move |_, _, window, cx| {
                cx.stop_propagation();
                let input = chat::MessageUnstarInput {
                    conversation: room.clone(),
                    message: message.clone(),
                };
                cx.call_in::<chat::MessageUnstar>(window, input, |this, answer, window, cx| {
                    if let Err(error) = answer {
                        toast_problem(&error, window, cx);
                    }
                    this.refresh(cx);
                });
            }))
            .named(format!("unstar {words}"))
        });
        let who = row()
            .gap(px(8.))
            .child(
                div()
                    .font_weight(FontWeight::BOLD)
                    .truncate()
                    .child(post.sender.name.clone()),
            )
            .child(quiet(cx.clock().short(at), cx).flex_none())
            .children(new.then(|| div().size(px(8.)).rounded_full().bg(paint.error)))
            .children(count(usize::try_from(unread).unwrap_or(0), cx));
        row()
            .id(SharedString::from(post.id.clone()))
            .relative()
            .w_full()
            .items_start()
            .gap(px(12.))
            .px(px(16.))
            .py(px(8.))
            .cursor_pointer()
            .hover(|line| line.bg(paint.surface_hover))
            .child(sender_face(&post.sender, 32., cx))
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .children(where_it_is)
                    .child(who)
                    .child(div().line_clamp(2).child(words.clone()))
                    .children(matched)
                    .children(replies),
            )
            .children(unstar)
            .on_click(move |_, window, cx| open(route.clone(), window, cx))
            .named(format!("found {words}"))
            .into_any_element()
    }

    fn room_line(&self, id: &str, cx: &Context<Self>) -> AnyElement {
        let Some(room) = self.book.read(cx).room(id) else {
            return div().into_any_element();
        };
        let (name, route) = (room.name(cx), RoomPlace::of(id).route());
        row()
            .id(SharedString::from(id.to_owned()))
            .relative()
            .w_full()
            .gap(px(12.))
            .px(px(16.))
            .py(px(8.))
            .cursor_pointer()
            .hover(|line| line.bg(cx.paint().surface_hover))
            .child(room_face(room, 32., cx))
            .child(div().flex_1().truncate().child(name.clone()))
            .child(quiet(cx.clock().short(room.last_at()), cx))
            .on_click(move |_, window, cx| open(route.clone(), window, cx))
            .named(format!("found {name}"))
            .into_any_element()
    }

    fn space_line(
        &self,
        space: &chat::conversation_browse::Conversation,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let people = space.avatar_people.as_deref().unwrap_or_default();
        let face = cover(&space.name, space.avatar_url.as_deref(), people, 40., cx);
        let members = cx.text_with("chat.memberCount", &[("count", space.member_count.into())]);
        let about = space.description.clone().filter(|about| !about.is_empty());
        let name = &space.name;
        let id = space.id.clone();
        let route = RoomPlace::of(&id).route();
        let waits = self.requested.contains(&id);
        let button = |word: &'static str, label: &str| {
            Button::new(SharedString::from(format!("{word} {id}")))
                .small()
                .label(cx.text(label))
        };
        let action = if space.joined {
            let to = route.clone();
            button("open-space", "chat.open")
                .outline()
                .on_click(move |_, window, cx| open(to.clone(), window, cx))
                .named(format!("open-space {name}"))
                .into_any_element()
        } else if waits {
            quiet(cx.text("chat.joinRequested"), cx).into_any_element()
        } else {
            let asks = space.join_approval == Some(true);
            let label = if asks {
                "chat.requestToJoin"
            } else {
                "chat.join"
            };
            let id = id.clone();
            button("join", label)
                .primary()
                .on_click(cx.listener(move |this, _, window, cx| this.join(&id, asks, window, cx)))
                .named(format!("join {name}"))
                .into_any_element()
        };
        row()
            .w_full()
            .gap(px(12.))
            .px(px(16.))
            .py(px(8.))
            .child(face)
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .font_weight(FontWeight::BOLD)
                            .truncate()
                            .child(name.clone()),
                    )
                    .children(about.map(|about| quiet(about, cx).truncate()))
                    .child(quiet(members, cx)),
            )
            .child(action)
            .into_any_element()
    }
    fn join(&mut self, id: &str, asks: bool, window: &mut Window, cx: &mut Context<Self>) {
        let conversation = id.to_owned();
        let id = conversation.clone();
        let enter = move |this: &mut Self, window: &mut Window, cx: &mut Context<Self>| {
            this.book.update(cx, |book, cx| book.again(&id, cx));
            open(RoomPlace::of(&id).route(), window, cx);
        };
        if asks {
            let input = chat::JoinRequestInput {
                conversation: conversation.clone(),
                message: None,
            };
            cx.call_in::<chat::JoinRequest>(window, input, move |this, answer, window, cx| {
                match answer {
                    Ok(answer) if answer.admitted => enter(this, window, cx),
                    Ok(_) => _ = this.requested.insert(conversation),
                    Err(error) => toast_problem(&error, window, cx),
                }
            });
        } else {
            let input = chat::ConversationJoinInput { conversation };
            cx.call_in::<JoinRoom>(
                window,
                input,
                move |this, answer, window, cx| match answer {
                    Ok(_) => enter(this, window, cx),
                    Err(error) => toast_problem(&error, window, cx),
                },
            );
        }
    }

    /// What narrows a search.
    fn narrows(&self, terms: &Terms, cx: &mut Context<Self>) -> AnyElement {
        let view = cx.entity();
        let kinds = [
            None,
            Some("text"),
            Some("image"),
            Some("video"),
            Some("link"),
            Some("file"),
        ];
        let kinds = kinds.map(|kind| {
            let label = cx.text(&format!("chat.searchType.{}", kind.unwrap_or("all")));
            let now = terms.kind.as_deref() == kind;
            let word = kind.unwrap_or("all");
            Button::new(SharedString::from(format!("kind {word}")))
                .small()
                .label(label)
                .selected(now)
                .on_click(cx.listener(move |this, _, window, cx| {
                    let kind = kind.map(str::to_owned);
                    this.look(
                        Terms {
                            kind,
                            ..this.terms(cx)
                        },
                        window,
                        cx,
                    );
                }))
                .named(format!("kind {word}"))
        });
        let book = self.book.read(cx);
        let mut rooms = vec![(None, cx.text("chat.allConversations"))];
        let mut people = vec![(None, cx.text("chat.anyone"))];
        let mut seen = HashSet::new();
        for room in book.all().iter().filter(|room| room.kind() != "ephemeral") {
            rooms.push((Some(room.id.clone()), room.name(cx)));
            for person in room
                .people()
                .iter()
                .filter(|person| seen.insert(&person.id))
            {
                people.push((Some(person.id.clone()), person.name.clone().into()));
            }
        }
        let mine = view.clone();
        let inside = choice_button("search-in", &terms.room, rooms, move |room, window, cx| {
            mine.update(cx, |this, cx| {
                this.look(
                    Terms {
                        room,
                        ..this.terms(cx)
                    },
                    window,
                    cx,
                )
            });
        });
        let from = choice_button(
            "search-from",
            &terms.sender,
            people,
            move |sender, window, cx| {
                view.update(cx, |this, cx| {
                    this.look(
                        Terms {
                            sender,
                            ..this.terms(cx)
                        },
                        window,
                        cx,
                    )
                });
            },
        );
        let days = format!(
            "{} \u{2013} {}",
            cx.text("chat.searchAfter"),
            cx.text("chat.searchBefore")
        );
        let days = DatePicker::new(&self.days)
            .placeholder(days)
            .cleanable(true)
            .small();
        column()
            .gap(px(8.))
            .px(px(16.))
            .py(px(8.))
            .child(row().flex_wrap().gap(px(6.)).children(kinds))
            .child(
                row()
                    .flex_wrap()
                    .gap(px(8.))
                    .child(inside)
                    .child(from)
                    .child(
                        div()
                            .w(px(230.))
                            .relative()
                            .child(days)
                            .named("search-days"),
                    ),
            )
            .into_any_element()
    }
    fn sieves(&self, cx: &mut Context<Self>) -> AnyElement {
        let sieve = self.sieve;
        let button =
            |word: &'static str, label: &str, on: bool, next: Sieve, cx: &mut Context<Self>| {
                Button::new(word)
                    .small()
                    .label(cx.text(label))
                    .selected(on)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.sieve = next;
                        this.read(cx);
                    }))
                    .named(word)
            };
        let state = |resolution| Sieve {
            resolution,
            ..sieve
        };
        let followed = Sieve {
            followed: !sieve.followed,
            ..sieve
        };
        let unread = Sieve {
            unread: !sieve.unread,
            ..sieve
        };
        let open = sieve.resolution == Some("open");
        let resolved = sieve.resolution == Some("resolved");
        row()
            .flex_wrap()
            .gap(px(6.))
            .px(px(16.))
            .py(px(8.))
            .child(button(
                "threads-all",
                "chat.threadFilter.all",
                !open && !resolved,
                state(None),
                cx,
            ))
            .child(button(
                "threads-open",
                "chat.thread.open",
                open,
                state(Some("open")),
                cx,
            ))
            .child(button(
                "threads-resolved",
                "chat.thread.resolved",
                resolved,
                state(Some("resolved")),
                cx,
            ))
            .child(button(
                "threads-followed",
                "chat.following",
                sieve.followed,
                followed,
                cx,
            ))
            .child(button(
                "threads-unread",
                "chat.unreadOnly",
                sieve.unread,
                unread,
                cx,
            ))
            .into_any_element()
    }

    fn nothing(&self) -> (&'static str, &'static str, Option<&'static str>) {
        match &self.of {
            Of::Mentions => (
                "alternate_email",
                "chat.noMentions",
                Some("chat.noMentionsHint"),
            ),
            Of::Starred => ("star", "chat.noStarredMessages", None),
            Of::Browse => ("travel_explore", "chat.noSpacesToBrowse", None),
            Of::Threads(_) if self.sieve == Sieve::default() => ("forum", "chat.noThreads", None),
            Of::Threads(_) => ("forum", "chat.thread.noMatches", None),
            Of::Search(terms) if terms.words.is_empty() && terms.kind.is_none() => {
                ("search", "chat.searchHint", None)
            }
            Of::Search(_) => ("search", "chat.noResults", None),
        }
    }
}

fn posts_of(posts: Vec<Post>) -> Vec<Line> {
    posts
        .into_iter()
        .map(|post| Line::Post(Box::new(post), None))
        .collect()
}

impl Render for Found {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let title = match &self.of {
            Of::Mentions => "chat.mentions",
            Of::Starred => "chat.starred",
            Of::Browse => "chat.browseSpaces",
            Of::Threads(_) => "chat.threads",
            Of::Search(_) => "chat.search",
        };
        // The threads of one conversation stand in a pane that has its own head.
        let in_pane = matches!(self.of, Of::Threads(Some(_)));
        let head = (!in_pane).then(|| main_head(cx).child(heading(cx.text(title))));
        let writes = matches!(self.of, Of::Search(_) | Of::Threads(_) | Of::Browse);
        let field = writes.then(|| {
            let input = Input::new(&self.words)
                .prefix(symbol("search").size(px(18.)))
                .cleanable(true);
            div()
                .relative()
                .px(px(16.))
                .pt(px(12.))
                .child(input)
                .named("find-words")
        });
        let narrows = match self.of.clone() {
            Of::Search(terms) => Some(self.narrows(&terms, cx)),
            Of::Threads(_) => Some(self.sieves(cx)),
            _ => None,
        };
        let body = match &self.lines {
            Loaded::Waiting => waiting(cx).into_any_element(),
            Loaded::Failed(error) => {
                failed(error, cx.listener(|this, _, _, cx| this.read(cx)), cx).into_any_element()
            }
            Loaded::Ready(lines) if lines.is_empty() => {
                let (icon, title, lead) = self.nothing();
                empty(icon, cx.text(title), lead.map(|lead| cx.text(lead)), cx).into_any_element()
            }
            Loaded::Ready(_) => {
                let view = cx.entity();
                let line = move |at, _: &mut Window, cx: &mut App| {
                    view.update(cx, |this, cx| this.line(at, cx))
                };
                list(self.list.clone(), line).size_full().into_any_element()
            }
        };
        column()
            .relative()
            .size_full()
            .children(head)
            .children(field)
            .children(narrows)
            .child(div().flex_1().min_h_0().child(body))
            .named("found-list")
    }
}
