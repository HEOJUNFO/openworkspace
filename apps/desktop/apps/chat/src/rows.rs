//! One conversation in the list on the left, and the threads that are open in it, which unfold below it.

use crate::{
    Chat,
    faces::room_face,
    place::RoomPlace,
    secretary,
    wire::{ListThreads, Post, Room},
};
use gpui::{
    AnyElement, AppContext, Context, FontWeight, IntoElement, MouseButton, MouseDownEvent,
    ParentElement, Pixels, Point, Render, SharedString, Styled, Subscription, Window, div,
    prelude::*, px,
};
use gpui_component::{Sizable, tooltip::Tooltip};
use ows_api::chat;
use ows_ui::{
    Calls, Loaded, Named, Paints, Words, Workspace, open,
    parts::{Parts, chip, count, quiet, side_button, side_row, symbol, waiting_rows},
};
use std::collections::HashMap;

/// How many threads unfold. All of them are a click further.
const FEW: i64 = 5;

/// The conversations whose threads are unfolded in the list, and those threads.
pub struct Branches {
    open: HashMap<String, Loaded<Vec<Post>>>,
    _follows: Subscription,
}
impl Branches {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let follows = cx.follow(
            &["chat.message.", "chat.thread.", "chat.read."],
            |this, cx| {
                let open: Vec<_> = this.open.keys().cloned().collect();
                open.into_iter().for_each(|room| this.read(room, cx));
            },
        );
        Self {
            open: HashMap::new(),
            _follows: follows,
        }
    }
    fn toggle(&mut self, room: &str, cx: &mut Context<Self>) {
        if self.open.remove(room).is_none() {
            self.open.insert(room.to_owned(), Loaded::Waiting);
            self.read(room.to_owned(), cx);
        }
        cx.notify();
    }
    fn read(&mut self, room: String, cx: &mut Context<Self>) {
        let input = chat::ThreadListInput {
            conversation: Some(room.clone()),
            resolution: Some("open".into()),
            followed_first: Some(true),
            limit: Some(FEW),
            ..Default::default()
        };
        cx.call::<ListThreads>(input, move |this, answer, cx| {
            if let Some(threads) = this.open.get_mut(&room) {
                threads.take(answer);
                cx.notify();
            }
        });
    }
}

/// A conversation that is dragged to another section.
#[derive(Clone)]
pub struct Dragged {
    pub id: String,
    name: SharedString,
}
impl Render for Dragged {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        div()
            .px(px(10.))
            .py(px(4.))
            .rounded(px(6.))
            .bg(paint.chrome_selected)
            .text_color(paint.on_chrome_selected)
            .child(self.name.clone())
    }
}

impl Chat {
    /// A conversation, with its threads below it where they are unfolded.
    pub fn room_rows(&self, room: &Room, cx: &Context<Self>) -> Parts {
        let mut out = vec![self.room_row(room, cx)];
        let Some(threads) = self.branches.read(cx).open.get(&room.id) else {
            return out;
        };
        let note = |words: SharedString, cx: &Context<Self>| {
            let words = quiet(words, cx).text_size(px(12.));
            words.pl(px(44.)).py(px(4.)).into_any_element()
        };
        match threads {
            Loaded::Waiting => out.push(waiting_rows(1).into_any_element()),
            Loaded::Failed(error) => out.push(note(cx.problem(error), cx)),
            Loaded::Ready(threads) if threads.is_empty() => {
                out.push(note(cx.text("chat.thread.noOpen"), cx));
            }
            Loaded::Ready(threads) => {
                out.extend(threads.iter().map(|root| self.thread_row(room, root, cx)));
            }
        }
        let all = room.id.clone();
        let all = side_row(SharedString::from(format!("threads of {all}")), false, cx)
            .pl(px(44.))
            .text_size(px(12.))
            .child(cx.text("chat.thread.viewAll"))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.browse_threads(&all, window, cx);
            }))
            .named(format!("all-threads {}", room.name(cx)));
        out.push(all.into_any_element());
        out
    }
    fn thread_row(&self, room: &Room, root: &Post, cx: &Context<Self>) -> AnyElement {
        let place = RoomPlace {
            thread: Some(root.id.clone()),
            ..RoomPlace::of(&room.id)
        };
        let replies = root.replies.as_ref();
        let followed = replies.is_some_and(|replies| replies.following == Some(true));
        let unread = replies.and_then(|replies| replies.unread).unwrap_or(0);
        let here = self
            .thread
            .as_ref()
            .is_some_and(|(open, _)| *open == root.id);
        let hidden = room.blocks(&root.sender.id);
        let title = if hidden {
            cx.text("chat.dm.hiddenPost")
        } else {
            root.line(cx)
        };
        let icon = if followed { "star" } else { "chat_bubble" };
        side_row(SharedString::from(format!("thread {}", root.id)), here, cx)
            .pl(px(44.))
            .child(symbol(icon).size(px(14.)))
            .child(div().flex_1().min_w_0().truncate().child(title.clone()))
            .children(count(usize::try_from(unread).unwrap_or(0), cx))
            .on_click(move |_, window, cx| {
                open(crate::place::Place::Room(place.clone()).route(), window, cx);
            })
            .named(format!("branch {title}"))
            .into_any_element()
    }
    /// The button that unfolds the threads of a conversation.
    fn unfold(&self, room: &Room, name: &str, cx: &Context<Self>) -> Option<AnyElement> {
        let has = room.has_threads == Some(true) && (room.is_space() || room.is_group());
        let unfolded = self.branches.read(cx).open.contains_key(&room.id);
        let label = cx.text_with("chat.thread.inRoom", &[("name", name.into())]);
        let icon = if unfolded {
            "keyboard_arrow_up"
        } else {
            "keyboard_arrow_down"
        };
        let id = room.id.clone();
        has.then(|| {
            side_button(SharedString::from(format!("unfold {id}")), icon, label, cx)
                .small()
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    let id = id.clone();
                    this.branches
                        .update(cx, |branches, cx| branches.toggle(&id, cx));
                }))
                .named(format!("unfold {name}"))
                .into_any_element()
        })
    }

    fn room_row(&self, room: &Room, cx: &Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let name = room.name(cx);
        let bold = !room.muted() && room.is_unread();
        let route = RoomPlace::of(&room.id).route();
        let waiting = if room.muted() { 0 } else { room.unread };
        let id = SharedString::from(room.id.clone());
        let small = |icon: &str, why: &str| {
            let why = cx.text(why);
            div()
                .id(SharedString::from(format!("{icon} {id}")))
                .flex_none()
                .child(symbol(icon).size(px(14.)))
                .tooltip(move |window, cx| Tooltip::new(why.clone()).build(window, cx))
        };
        let me = &Workspace::of(cx).me.user.id;
        let gone = room.is_direct().then(|| room.other(me)).flatten();
        let gone = match gone.and_then(|person| person.state.as_deref()) {
            Some("erased") => Some("chat.deletedUser"),
            Some("departed") => Some("chat.formerMember"),
            _ => None,
        };
        // Something new only in threads is a dot that leads to them.
        let threads = (waiting == 0 && !room.muted() && room.thread_unread > 0).then(|| {
            let why = cx.text_with(
                "chat.unreadThreads",
                &[("count", room.thread_unread.into())],
            );
            let room = room.id.clone();
            div()
                .id(SharedString::from(format!("dot {id}")))
                .relative()
                .flex_none()
                .size(px(10.))
                .rounded_full()
                .bg(paint.error)
                .tooltip(move |window, cx| Tooltip::new(why.clone()).build(window, cx))
                .on_click(cx.listener(move |this, _, window, cx| {
                    cx.stop_propagation();
                    this.browse_threads(&room, window, cx);
                }))
                .named(format!("new-threads {name}"))
        });
        let ends = room.ephemeral.as_ref().map(|ephemeral| {
            let over = ephemeral.ended_at.is_some();
            let why = if over {
                "chat.ephemeral.endedBadge"
            } else {
                "chat.ephemeral.badge"
            };
            small("timer", why)
        });
        let mention = (room.mentions > 0).then(|| chip("@", paint.error, paint.surface));
        let draft = (!self.is_open(&room.id)).then_some(&self.book.read(cx).prepared);
        let draft = draft.and_then(|drafts| secretary::marker(room, drafts, cx));
        let huddle = room.huddle.clone().map(|call| {
            let join = cx.text_with(
                "chat.huddle.joinIn",
                &[("name", (&name.to_string()).into())],
            );
            side_button(
                SharedString::from(format!("huddle {id}")),
                "headphones",
                join,
                cx,
            )
            .small()
            .on_click(move |_, _, cx| {
                cx.stop_propagation();
                ows_ui::workspace::open_in_browser(&crate::head::call_route(&call), cx);
            })
            .named(format!("huddle {name}"))
        });
        let (menu, hint) = (room.id.clone(), room.id.clone());
        let pressed = move |this: &mut Self,
                            at: Point<Pixels>,
                            window: &mut Window,
                            cx: &mut Context<Self>| {
            this.room_menu(&menu, at, window, cx);
        };
        let dragged = Dragged {
            id: room.id.clone(),
            name: name.clone(),
        };
        let more = cx.text_with(
            "chat.sections.conversationActions",
            &[("name", (&name.to_string()).into())],
        );
        let more = side_button(
            SharedString::from(format!("more {id}")),
            "more_vert",
            more,
            cx,
        )
        .small()
        .on_click(
            cx.listener(move |this, event: &gpui::ClickEvent, window, cx| {
                cx.stop_propagation();
                this.room_menu(&hint, event.position(), window, cx);
            }),
        )
        .named(format!("room-menu {name}"));
        side_row(id.clone(), self.is_open(&room.id), cx)
            .group("room")
            .child(room_face(room, 24., cx))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .when(bold, |name| name.font_weight(FontWeight::BOLD))
                    .when(room.muted(), |name| name.opacity(0.7))
                    .child(name.clone()),
            )
            .children(gone.map(|gone| div().text_size(px(11.)).opacity(0.7).child(cx.text(gone))))
            .when(room.pinned_at.is_some(), |row| {
                row.child(small("keep", "chat.pinned"))
            })
            .children(ends)
            .when(room.muted(), |row| {
                row.child(small("notifications_off", "chat.notify.ignored"))
            })
            .when(room.paused_until(cx).is_some() && !room.muted(), |row| {
                row.child(small("notifications_paused", "chat.pauseNotifications"))
            })
            .children(huddle)
            .children(draft)
            .children(mention)
            .children(threads)
            .children(self.unfold(room, &name, cx))
            .children(count(usize::try_from(waiting).unwrap_or(0), cx))
            .child(
                div()
                    .invisible()
                    .group_hover("room", |more| more.visible())
                    .child(more),
            )
            .on_click(move |_, window, cx| open(route.clone(), window, cx))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                    cx.stop_propagation();
                    pressed(this, event.position, window, cx);
                }),
            )
            .on_drag(dragged, |dragged, _, _, cx| cx.new(|_| dragged.clone()))
            .named(format!("room {name}"))
            .into_any_element()
    }
}
