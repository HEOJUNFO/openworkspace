//! What stands in a list of what was found: messages, conversations, and spaces to join.

use super::{Found, Line, Of};
use crate::faces::{cover, room_face};
use crate::feeds;
use crate::message::sender_face;
use crate::place::RoomPlace;
use crate::wire::{JoinRoom, Post};
use gpui::prelude::*;
use gpui::{
    AnyElement, Context, FontWeight, IntoElement, ParentElement, SharedString, Styled, Window, div,
    px,
};
use gpui_component::Sizable;
use gpui_component::button::{Button, ButtonVariants};
use ows_api::chat;
use ows_ui::parts::{chip, column, count, icon_button, quiet, row, symbol, toast_problem};
use ows_ui::{Calls, Named, Paints, When, Words, open};

impl Found {
    pub(super) fn line(&mut self, at: usize, cx: &mut Context<Self>) -> AnyElement {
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
            Line::Notice(notice) => {
                let view = cx.entity().downgrade();
                let marks: feeds::Marks = std::rc::Rc::new(move |id, read, window, cx| {
                    let _ = view.update(cx, |_, cx| feeds::mark(vec![id], read, window, cx));
                });
                feeds::card(notice, marks, cx)
            }
            Line::Room(room) => self.room_line(room, cx),
            Line::Space(space) => self.space_line(space, cx),
            Line::Post(post, name) => self.post_line(post, name.as_ref(), cx),
        }
    }

    pub(super) fn post_line(
        &self,
        post: &Post,
        name: Option<&String>,
        cx: &Context<Self>,
    ) -> AnyElement {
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
        let where_it_is = (!threads)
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

    pub(super) fn room_line(&self, id: &str, cx: &Context<Self>) -> AnyElement {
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

    pub(super) fn space_line(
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
    pub(super) fn join(
        &mut self,
        id: &str,
        asks: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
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
}
