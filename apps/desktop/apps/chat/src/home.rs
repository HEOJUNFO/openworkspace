//! Home: the conversations and the threads in them, what happened last first.

use crate::{
    book::Book,
    faces::room_face,
    place::RoomPlace,
    wire::{ListThreads, Post, Room},
};
use gpui::{
    AnyElement, App, Context, Entity, FontWeight, IntoElement, ListAlignment, ListState,
    MouseButton, MouseDownEvent, ParentElement, Pixels, Point, Render, SharedString, Styled,
    Subscription, Window, div, list, prelude::*, px,
};
use gpui_component::{Selectable, Sizable, button::Button, switch::Switch};
use ows_api::chat;
use ows_ui::{
    Calls, Loaded, Named, Paints, When, Words, Workspace, open,
    parts::{
        chip, column, count, empty, failed, heading, icon_button, main_head, quiet, row, symbol,
        waiting,
    },
};
use std::collections::HashMap;

/// A conversation, or one of its threads.
#[derive(Clone)]
struct Entry {
    room: Room,
    thread: Option<Post>,
    at: i64,
}
enum Line {
    Heading(SharedString),
    Entry(Box<Entry>),
}

/// What a person asked of a row: its menu.
pub struct Asked {
    pub room: String,
    pub at: Point<Pixels>,
}
impl gpui::EventEmitter<Asked> for Home {}

pub struct Home {
    book: Entity<Book>,
    /// The threads of each conversation, with what they were read for.
    threads: HashMap<String, (Moment, Vec<Post>)>,
    unread: bool,
    only_threads: bool,
    /// Conversations open beside the list.
    pub beside: bool,
    /// The one that is open, and its thread.
    pub open: Option<(String, Option<String>)>,
    lines: Vec<Line>,
    list: ListState,
    _follows: Subscription,
}
/// What tells whether threads have to be read again.
type Moment = (i64, i64, i64);
fn moment(room: &Room) -> Moment {
    (
        room.last_at(),
        room.thread_unread,
        room.read_position.unwrap_or(0),
    )
}

impl Home {
    pub fn new(book: Entity<Book>, cx: &mut Context<Self>) -> Self {
        let follows = cx.observe(&book, |this, _, cx| this.follow(cx));
        let mut this = Self {
            book,
            threads: HashMap::new(),
            unread: false,
            only_threads: false,
            beside: false,
            open: None,
            lines: vec![],
            list: ListState::new(0, ListAlignment::Top, px(400.)),
            _follows: follows,
        };
        this.follow(cx);
        this
    }

    /// Shows the threads alone, or the conversations with them.
    pub fn show_threads(&mut self, alone: bool, cx: &mut Context<Self>) {
        self.only_threads = alone;
        self.arrange(cx);
    }
    /// Reads the threads of the conversations something happened in.
    fn follow(&mut self, cx: &mut Context<Self>) {
        let rooms = self.book.read(cx).all().iter();
        let stale = rooms
            .filter(|room| room.has_threads == Some(true))
            .filter(|room| {
                let known = self.threads.get(&room.id);
                known.is_none_or(|(at, _)| *at != moment(room))
            });
        let stale: Vec<_> = stale
            .map(|room| (room.id.clone(), room.muted(), moment(room)))
            .collect();
        for (id, muted, at) in stale {
            self.threads.entry(id.clone()).or_default().0 = at;
            let input = chat::ThreadListInput {
                conversation: Some(id.clone()),
                followed_only: Some(muted),
                include_latest_reply: Some(true),
                limit: Some(100),
                ..Default::default()
            };
            cx.call::<ListThreads>(input, move |this, threads, cx| {
                if let Ok(threads) = threads {
                    this.threads.insert(id, (at, threads));
                    this.arrange(cx);
                }
            });
        }
        self.arrange(cx);
    }

    fn arrange(&mut self, cx: &mut Context<Self>) {
        let mut entries: Vec<Entry> = vec![];
        for room in self.book.read(cx).all() {
            let threads = self
                .threads
                .get(&room.id)
                .map(|(_, threads)| threads.as_slice());
            let threads = threads.unwrap_or_default();
            if !room.muted() && !self.only_threads && (!self.unread || room.unread > 0) {
                let mut room = room.clone();
                // Mentions in replies belong to the rows of their threads.
                let inside: i64 = threads
                    .iter()
                    .filter_map(|root| root.message.replies.as_ref()?.mentions)
                    .sum();
                room.0.mentions = (room.mentions - inside).max(0);
                let at = room.last.as_ref().and_then(|last| last.sent_at);
                let at = at.or(room.created_at).unwrap_or(0);
                entries.push(Entry {
                    room,
                    thread: None,
                    at,
                });
            }
            for root in threads {
                let state = root.message.replies.clone().unwrap_or_default();
                let followed = !room.muted() || state.following == Some(true);
                if followed && (!self.unread || state.unread.unwrap_or(0) > 0) {
                    let (room, thread) = (room.clone(), Some(root.clone()));
                    let at = state.last_at.unwrap_or(root.sent_at);
                    entries.push(Entry { room, thread, at });
                }
            }
        }
        let pinned = |entry: &Entry| match &entry.thread {
            None => entry.room.pinned_at.unwrap_or(0),
            Some(_) => 0,
        };
        let today = cx.clock().now().date();
        let is_today = |entry: &Entry| cx.clock().at(entry.at).date() == today;
        entries.sort_by_key(|entry| std::cmp::Reverse((is_today(entry), pinned(entry), entry.at)));
        let first_old = entries.iter().position(|entry| !is_today(entry));
        let mut lines: Vec<Line> = vec![];
        for (at, entry) in entries.into_iter().enumerate() {
            if at == 0 && first_old != Some(0) {
                lines.push(Line::Heading(cx.text("chat.home.today")));
            }
            if first_old == Some(at) {
                lines.push(Line::Heading(cx.text("chat.home.earlier")));
            }
            lines.push(Line::Entry(Box::new(entry)));
        }
        let kept = self.list.logical_scroll_top();
        self.list.reset(lines.len());
        self.list.scroll_to(kept);
        self.lines = lines;
        cx.notify();
    }

    fn line(&self, at: usize, cx: &mut Context<Self>) -> AnyElement {
        match self.lines.get(at) {
            None => div().into_any_element(),
            Some(Line::Heading(words)) => quiet(words.clone(), cx)
                .px(px(16.))
                .pt(px(14.))
                .pb(px(4.))
                .font_weight(FontWeight::BOLD)
                .into_any_element(),
            Some(Line::Entry(entry)) => self.entry(entry, cx),
        }
    }

    fn entry(&self, entry: &Entry, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let room = &entry.room;
        let name = room.name(cx);
        let thread = entry.thread.as_ref();
        let state = thread
            .and_then(|root| root.message.replies.clone())
            .unwrap_or_default();
        let (unread, mentions) = match thread {
            Some(_) => (state.unread.unwrap_or(0), state.mentions.unwrap_or(0)),
            None => (room.unread, room.mentions),
        };
        // A thread whose beginning was removed opens at an answer that is there.
        let latest = state
            .latest_reply
            .as_ref()
            .filter(|latest| latest.state == "available");
        let latest_id = latest.and_then(|latest| latest.message.clone());
        let mut place = RoomPlace::of(&room.id).thread(thread.map(|root| root.id.as_str()));
        place.message = thread
            .filter(|root| root.removed.is_some())
            .and(latest_id.clone());
        place.beside_home = self.beside;
        let is_open = self.open.as_ref().is_some_and(|(open, inside)| {
            *open == room.id && inside.as_deref() == thread.map(|root| root.id.as_str())
        });
        let words = match thread {
            Some(root) => {
                let first = said_by(&root.sender, root.line(cx), cx);
                let last = latest.and_then(|latest| {
                    let text = latest.text.clone().filter(|text| !text.is_empty());
                    let text =
                        text.map_or_else(|| kind_words(latest.kind.as_deref(), cx), Into::into);
                    Some(said_by(latest.sender.as_ref()?, text, cx))
                });
                let last = last.unwrap_or_else(|| cx.text("chat.messageUnavailable"));
                vec![first, last]
            }
            None => last_words(room, cx).into_iter().collect(),
        };
        let target = match thread {
            Some(_) => latest_id,
            None => room.last.as_ref().and_then(|last| last.id.clone()),
        };
        let toggle = (unread > 0 || target.is_some()).then(|| {
            let (icon, label) = if unread > 0 {
                ("mark_chat_read", "chat.markAsRead")
            } else {
                ("mark_chat_unread", "chat.markAsUnread")
            };
            let (id, root) = (room.id.clone(), thread.map(|root| root.id.clone()));
            icon_button(
                SharedString::from(format!("toggle {at}", at = entry.at)),
                icon,
                cx.text(label),
            )
            .small()
            .on_click(cx.listener(move |this, _, window, cx| {
                cx.stop_propagation();
                let target = target.clone().filter(|_| unread == 0);
                this.book.update(cx, |book, cx| {
                    book.turn(&id, root.as_deref(), target, window, cx)
                });
            }))
            .named(format!("toggle {name}"))
        });
        let id = SharedString::from(match thread {
            Some(root) => root.id.clone(),
            None => room.id.clone(),
        });
        let (route, asked) = (place.route(), room.id.clone());
        let mark = |words: &str| {
            chip(
                cx.text(words),
                paint.surface_container_high,
                paint.on_surface_variant,
            )
        };
        let face = div()
            .relative()
            .child(room_face(room, 40., cx))
            .children(thread.map(|_| {
                row()
                    .absolute()
                    .right(px(-4.))
                    .bottom(px(-4.))
                    .size(px(18.))
                    .justify_center()
                    .rounded_full()
                    .bg(paint.surface)
                    .text_color(paint.on_surface_variant)
                    .child(symbol("forum").size(px(13.)))
            }));
        let bold = unread > 0;
        let head = row()
            .gap(px(6.))
            .child(
                div()
                    .truncate()
                    .when(bold, |name| name.font_weight(FontWeight::BOLD))
                    .child(name.clone()),
            )
            .children(
                (thread.is_none() && room.pinned_at.is_some())
                    .then(|| symbol("keep").size(px(13.))),
            )
            .children(room.ephemeral.as_ref().map(|ends| {
                mark(if ends.ended_at.is_some() {
                    "chat.ephemeral.endedBadge"
                } else {
                    "chat.ephemeral.badge"
                })
            }))
            .children((room.peer_departed == Some(true)).then(|| {
                let erased = room.peer_state.as_deref() == Some("erased");
                mark(if erased {
                    "chat.deletedUser"
                } else {
                    "chat.formerMember"
                })
            }))
            .children((room.external == Some(true)).then(|| {
                chip(
                    cx.text("chat.external"),
                    paint.warning_container,
                    paint.on_warning_container,
                )
            }));
        let words = words.into_iter().map(|words| quiet(words, cx).truncate());
        let end = column()
            .flex_none()
            .items_end()
            .gap(px(4.))
            .child(quiet(cx.clock().short(entry.at), cx))
            .child(
                row()
                    .gap(px(4.))
                    .children((mentions > 0).then(|| chip("@", paint.error, paint.surface)))
                    .children(count(usize::try_from(unread).unwrap_or(0), cx)),
            );
        let named = if thread.is_some() {
            "home-thread"
        } else {
            "home"
        };
        row()
            .id(id)
            .group("line")
            .relative()
            .w_full()
            .gap(px(12.))
            .px(px(16.))
            .py(px(8.))
            .cursor_pointer()
            .when(is_open, |line| line.bg(paint.primary_container))
            .hover(|line| line.bg(paint.surface_hover))
            .child(face)
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .gap(px(1.))
                    .child(head)
                    .children(words),
            )
            .child(
                div()
                    .invisible()
                    .group_hover("line", |more| more.visible())
                    .children(toggle),
            )
            .child(end)
            .on_click(move |_, window, cx| open(route.clone(), window, cx))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |_, event: &MouseDownEvent, _, cx| {
                    let (room, at) = (asked.clone(), event.position);
                    cx.emit(Asked { room, at });
                }),
            )
            .named(format!("{named} {name}"))
            .into_any_element()
    }
}

/// Who said something, in front of what it was.
fn said_by(sender: &chat::message_get::Sender, words: SharedString, cx: &App) -> SharedString {
    let me = &Workspace::of(cx).me.user.id;
    let name = if sender.kind == "person" && sender.id == *me {
        cx.text("chat.you").to_string()
    } else if sender.state.as_deref() == Some("erased") {
        cx.text("chat.deletedUser").to_string()
    } else if sender.kind == "person" {
        sender.name.split(' ').next().unwrap_or_default().to_owned()
    } else {
        sender.name.clone()
    };
    format!("{name}: {words}").into()
}
/// What a message without words is.
fn kind_words(kind: Option<&str>, cx: &App) -> SharedString {
    cx.text(match kind {
        Some("voice") => "chat.voice.message",
        Some("meeting") => "chat.meeting",
        _ => "chat.attachment",
    })
}
/// What was said last in a conversation.
fn last_words(room: &Room, cx: &App) -> Option<SharedString> {
    if let Some(ephemeral) = &room.ephemeral {
        return Some(match (&ephemeral.ended_at, &room.last) {
            (Some(_), _) => cx.text("chat.ephemeral.endedPreview"),
            (None, Some(_)) => cx.text("chat.ephemeral.preview"),
            (None, None) => return None,
        });
    }
    let last = room.last.as_ref()?;
    let words = match (&last.card, &last.snippet) {
        (Some(card), _) if card.state == "ok" => {
            let kind = format!("chat.kind.{}", card.kind.as_deref().unwrap_or("upload"));
            let kind = cx
                .language()
                .text_if(&kind)
                .unwrap_or_else(|| cx.text("chat.kind.upload"));
            let (kind, title) = (kind.to_string(), card.name.clone().unwrap_or_default());
            cx.text_with(
                "chat.preview.card",
                &[("kind", (&kind).into()), ("title", (&title).into())],
            )
        }
        (Some(_), _) => cx.text("chat.preview.sharedFile"),
        (None, Some(words)) if !words.is_empty() => words.clone().into(),
        _ => kind_words((last.voice == Some(true)).then_some("voice"), cx),
    };
    Some(said_by(last.sender.as_ref()?, words, cx))
}

impl Render for Home {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let unread = Switch::new("only-unread")
            .checked(self.unread)
            .label(cx.text("chat.unreadOnly"))
            .on_click(cx.listener(|this, on: &bool, _, cx| {
                this.unread = *on;
                this.arrange(cx);
            }));
        let threads = Button::new("only-threads")
            .small()
            .icon(symbol("forum"))
            .label(cx.text("chat.threads"))
            .selected(self.only_threads)
            .on_click(cx.listener(|this, _, _, cx| {
                this.show_threads(!this.only_threads, cx);
            }));
        let head = main_head(cx)
            .child(heading(cx.text("chat.home")).flex_1())
            .child(div().relative().child(unread).named("only-unread"))
            .child(threads.named("only-threads"));
        let rooms = &self.book.read(cx).rooms;
        let body = match rooms {
            Loaded::Waiting => waiting(cx).into_any_element(),
            Loaded::Failed(error) => {
                let again = cx.listener(|this, _, _, cx| {
                    this.book.update(cx, |book, cx| book.read(cx));
                });
                failed(error, again, cx).into_any_element()
            }
            Loaded::Ready(_) if self.lines.is_empty() => {
                let words = if self.unread {
                    "chat.allRead"
                } else if self.only_threads {
                    "chat.noThreads"
                } else {
                    "chat.noConversations"
                };
                empty("chat", cx.text(words), None, cx).into_any_element()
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
            .child(head)
            .child(div().flex_1().min_h_0().child(body))
            .named("home-list")
    }
}
