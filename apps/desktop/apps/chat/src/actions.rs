//! What can be done with a message: the buttons that show over it, the menu behind them, and what each one does.

use crate::{
    draft::Draft,
    picker::{Picked, Picker},
    place::RoomPlace,
    stickers,
    timeline::Timeline,
    wire::{Post, React, Room, Unreact},
};
use gpui::{
    AnyElement, AnyView, AppContext, ClipboardItem, Context, DismissEvent, Entity, Focusable,
    IntoElement, ParentElement, Pixels, Point, SharedString, Styled, Subscription, Window,
    anchored, deferred, div, prelude::*, px,
};
use gpui_component::menu::PopupMenu;
use ows_api::chat;
use ows_ui::{
    Answer, Calls, Named, Paints, When, Words, Workspace, open,
    parts::{icon_button, menu_item, row, toast, toast_problem},
};
use std::time::Duration;

/// Something that is open over a message, and keeps its buttons there meanwhile.
pub struct Held {
    pub post: String,
    at: Point<Pixels>,
    view: AnyView,
    _subscriptions: Vec<Subscription>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Act {
    Thread,
    Quote,
    Edit,
    Unread,
    Star,
    Pin,
    Inbox,
    Task,
    Link,
    Copy,
    Translate,
    Forward,
    Readers,
    Remove,
}

struct Offer {
    act: Act,
    name: &'static str,
    icon: &'static str,
    label: SharedString,
    /// Why it cannot be done now.
    why: Option<SharedString>,
}

/// How long ago a message may be changed, in the unit that says it best: `Days`, `Hours` or `Minutes`.
fn span(minutes: i64) -> (&'static str, i64) {
    if minutes >= 2880 && minutes % 1440 == 0 {
        ("Days", minutes / 1440)
    } else if minutes >= 60 && minutes % 60 == 0 && minutes <= 2880 {
        ("Hours", minutes / 60)
    } else {
        ("Minutes", minutes)
    }
}

/// Whether a time that began with the message is over. No minutes are no limit.
fn is_over(sent_at: i64, minutes: i64, now: i64) -> bool {
    minutes > 0 && now > sent_at + minutes * 60_000
}

impl Timeline {
    fn too_late(&self, what: &str, minutes: i64, cx: &Context<Self>) -> SharedString {
        let (unit, count) = span(minutes);
        cx.text_with(
            &format!("chat.{what}.expired{unit}"),
            &[("count", count.into())],
        )
    }

    fn why_no_edit(&self, post: &Post, cx: &Context<Self>) -> Option<SharedString> {
        let windows = self.room.message_windows.as_ref()?;
        if !windows.edit_enabled {
            return Some(cx.text("chat.edit.disabled"));
        }
        let (minutes, now) = (windows.edit_window_minutes, now(cx));
        is_over(post.sent_at, minutes, now).then(|| self.too_late("edit", minutes, cx))
    }

    fn why_no_removal(&self, post: &Post, cx: &Context<Self>) -> Option<SharedString> {
        let windows = self.room.message_windows.as_ref()?;
        if self.room.kind() == "ephemeral" {
            return None;
        }
        if !windows.delete_enabled {
            return Some(cx.text("chat.delete.disabled"));
        }
        let (minutes, now) = (windows.delete_window_minutes, now(cx));
        is_over(post.sent_at, minutes, now).then(|| self.too_late("delete", minutes, cx))
    }

    /// How the person may take a message back: their own by recalling or deleting it, anyone's as a manager.
    fn removal(&self, post: &Post, cx: &Context<Self>) -> Option<Offer> {
        if post.approval_card.is_some() || post.meeting_proposal.is_some() {
            return None;
        }
        let mine = post.is_mine(&Workspace::of(cx).me.user.id);
        let manages = self.room.manages();
        if !mine && !manages {
            return None;
        }
        let take_back = self.room.take_back.as_ref();
        let recall = take_back.filter(|_| self.room.kind() != "ephemeral" && mine);
        let recall = recall.filter(|take_back| take_back.mode == "recall");
        let why = mine.then(|| self.why_no_removal(post, cx)).flatten();
        let why = why.or_else(|| {
            let minutes = recall?.window_minutes;
            is_over(post.sent_at, minutes, now(cx)).then(|| self.too_late("recall", minutes, cx))
        });
        let (icon, label) = match recall {
            Some(_) if why.is_none() || !manages => ("undo", "chat.recall"),
            _ => ("delete", "chat.deleteMessage"),
        };
        Some(Offer {
            act: Act::Remove,
            name: "act remove",
            icon,
            label: cx.text(label),
            why: why.filter(|_| !manages),
        })
    }

    fn offers(&self, post: &Post, cx: &Context<Self>) -> Vec<Vec<Offer>> {
        let offer = |act, name, icon, label: &str| Offer {
            act,
            name,
            icon,
            label: cx.text(label),
            why: None,
        };
        let status = &self.book.read(cx).status;
        let mut answer = vec![];
        if self.thread.is_none() && self.room.allows("reply") {
            answer.push(offer(
                Act::Thread,
                "act thread",
                "forum",
                "chat.replyInThread",
            ));
        }
        if self.room.allows("post") {
            answer.push(offer(
                Act::Quote,
                "act quote",
                "format_quote",
                "chat.quote.action",
            ));
        }
        if self.room.kind() != "ephemeral" && self.room.encrypted != Some(true) {
            answer.push(offer(
                Act::Forward,
                "act forward",
                "forward",
                "chat.forward.action",
            ));
        }
        if post.is_mine(&Workspace::of(cx).me.user.id) && post.voice.is_none() {
            let mut edit = offer(Act::Edit, "act edit", "edit", "chat.edit");
            edit.why = self.why_no_edit(post, cx);
            answer.push(edit);
        }
        let mut keep = vec![offer(
            Act::Unread,
            "act unread",
            "mark_chat_unread",
            "chat.markAsUnread",
        )];
        keep.push(if post.starred == Some(true) {
            offer(Act::Star, "act star", "star-fill", "chat.message.unstar")
        } else {
            offer(Act::Star, "act star", "star", "chat.message.star")
        });
        if self.room.kind() != "self" {
            keep.push(offer(Act::Pin, "act pin", "keep", "chat.pin.action"));
        }
        if status.has_mailbox == Some(true) {
            keep.push(offer(
                Act::Inbox,
                "act inbox",
                "move_to_inbox",
                "chat.forwardToInbox",
            ));
        }
        if status.has_tasks == Some(true) {
            keep.push(offer(Act::Task, "act task", "task_alt", "chat.addToTasks"));
        }
        keep.push(offer(Act::Link, "act link", "link", "chat.copyLink"));
        let said = !post.text.trim().is_empty() && post.voice.is_none();
        if said {
            keep.push(offer(
                Act::Copy,
                "act copy",
                "content_copy",
                "chat.copyText",
            ));
        }
        if said && self.translates(cx) && !self.read_in.contains_key(&post.id) {
            keep.push(offer(
                Act::Translate,
                "act translate",
                "language",
                "chat.translateMessage",
            ));
        }
        let grouped = matches!(self.room.kind(), "group" | "space");
        if grouped && !post.is_mine(&Workspace::of(cx).me.user.id) {
            keep.push(offer(
                Act::Readers,
                "act readers",
                "visibility",
                "chat.receipts.show",
            ));
        }
        let removal = self.removal(post, cx).into_iter().collect();
        vec![answer, keep, removal]
    }

    /// The buttons over the message the mouse is on.
    pub fn toolbar(
        &self,
        post: &Post,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let held = self.held.as_ref().is_some_and(|held| held.post == post.id);
        if !post.is_whole() || !(held || self.hovered.as_deref() == Some(&post.id)) {
            return None;
        }
        let paint = cx.paint();
        let quick = self.book.read(cx).quick_reactions();
        let reacts = self.room.allows("react");
        let id = &post.id;
        let quick = quick
            .into_iter()
            .take(if reacts { 3 } else { 0 })
            .map(|emoji| {
                let label = cx.text_with("chat.quickReaction", &[("emoji", (&emoji).into())]);
                let (id, name) = (id.clone(), format!("quick {emoji}"));
                div()
                    .id(SharedString::from(name.clone()))
                    .relative()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(28.))
                    .rounded(px(6.))
                    .cursor_pointer()
                    .hover(|button| button.bg(paint.surface_hover))
                    .tooltip(move |window, cx| {
                        gpui_component::tooltip::Tooltip::new(label.clone()).build(window, cx)
                    })
                    .child(stickers::emoji(&emoji, 16., window, cx))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.react(&id, &emoji, window, cx);
                    }))
                    .named(name)
                    .into_any_element()
            });
        let quick: Vec<_> = quick.collect();
        let pick = reacts.then(|| {
            let id = id.clone();
            icon_button("add-reaction", "add_reaction", cx.text("chat.addReaction"))
                .on_click(
                    cx.listener(move |this, event: &gpui::ClickEvent, window, cx| {
                        this.open_picker(&id, event.position(), window, cx);
                    }),
                )
                .named("add-reaction")
        });
        let direct = self.offers(post, cx).swap_remove(0).into_iter();
        let direct = direct.filter(|offer| offer.why.is_none()).map(|offer| {
            let (id, act) = (id.clone(), offer.act);
            icon_button(offer.name, offer.icon, offer.label)
                .on_click(cx.listener(move |this, _, window, cx| this.act(act, &id, window, cx)))
                .named(format!("button {}", offer.name))
        });
        let direct: Vec<_> = direct.collect();
        let more = {
            let id = id.clone();
            icon_button("more", "more_horiz", cx.text("chat.moreMessageActions"))
                .on_click(
                    cx.listener(move |this, event: &gpui::ClickEvent, window, cx| {
                        this.open_menu(&id, event.position(), window, cx);
                    }),
                )
                .named("more")
        };
        // At a message of one's own it stands beside the mark that says who read it.
        let aside = if post.is_mine(&Workspace::of(cx).me.user.id) {
            46.
        } else {
            20.
        };
        let bar = row()
            .absolute()
            .top(px(-6.))
            .right(px(aside))
            .p(px(2.))
            .gap(px(2.))
            // It must not hide the row from the mouse: the row would no longer be hovered, and take the buttons away
            // from under the mouse, again and again.
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .bg(paint.surface)
            .border_1()
            .border_color(paint.outline_variant)
            .rounded(px(8.))
            .shadow_sm()
            .children(quick)
            .children(pick)
            .children(direct)
            .child(more);
        Some(bar.into_any_element())
    }

    pub fn open_menu(
        &mut self,
        id: &str,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(post) = self.post(id).filter(|post| post.is_whole()).cloned() else {
            return;
        };
        let (offers, view) = (self.offers(&post, cx), cx.entity());
        let menu = PopupMenu::build(window, cx, |menu, _, _| {
            offers
                .into_iter()
                .filter(|group| !group.is_empty())
                .fold(menu, |menu, group| {
                    group.into_iter().fold(menu.separator(), |menu, offer| {
                        let (view, id, act) = (view.clone(), post.id.clone(), offer.act);
                        let disabled = offer.why.is_some();
                        let label = match offer.why {
                            Some(why) => format!("{} \u{b7} {why}", offer.label).into(),
                            None => offer.label,
                        };
                        let item = menu_item(offer.name, offer.icon, label).disabled(disabled);
                        menu.item(item.on_click(move |_, window, cx| {
                            view.update(cx, |this, cx| this.act(act, &id, window, cx));
                        }))
                    })
                })
        });
        self.hold_menu(id, at, menu, window, cx);
    }
    /// Shows a menu over a message until one of its entries was taken.
    pub fn hold_menu(
        &mut self,
        id: &str,
        at: Point<Pixels>,
        menu: Entity<PopupMenu>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        menu.focus_handle(cx).focus(window, cx);
        let gone = cx.subscribe(&menu, |this, _, _: &DismissEvent, cx| this.let_go(cx));
        self.hold(id, at, menu.into(), vec![gone], cx);
    }

    fn open_picker(
        &mut self,
        id: &str,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let picker = cx.new(|cx| Picker::new(window, cx));
        let post = id.to_owned();
        let picked = cx.subscribe_in(
            &picker,
            window,
            move |this, _, picked: &Picked, window, cx| {
                this.react(&post, &picked.0, window, cx);
                this.let_go(cx);
            },
        );
        let gone = cx.subscribe(&picker, |this, _, _: &DismissEvent, cx| this.let_go(cx));
        self.hold(id, at, picker.into(), vec![picked, gone], cx);
    }

    pub fn hold(
        &mut self,
        id: &str,
        at: Point<Pixels>,
        view: AnyView,
        subscriptions: Vec<Subscription>,
        cx: &mut Context<Self>,
    ) {
        self.held = Some(Held {
            post: id.to_owned(),
            at,
            view,
            _subscriptions: subscriptions,
        });
        cx.notify();
    }
    pub fn let_go(&mut self, cx: &mut Context<Self>) {
        self.held = None;
        cx.notify();
    }
    pub fn held_view(&self) -> Option<AnyElement> {
        let held = self.held.as_ref()?;
        let place = anchored()
            .position(held.at)
            .snap_to_window_with_margin(px(8.));
        Some(
            deferred(place.child(held.view.clone()))
                .with_priority(2)
                .into_any_element(),
        )
    }

    fn act(&mut self, act: Act, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let (conversation, message) = (self.room.id.clone(), id.to_owned());
        match act {
            Act::Thread => open(
                RoomPlace::of(&conversation).thread(Some(id)).route(),
                window,
                cx,
            ),
            Act::Quote => self.quote(id, window, cx),
            Act::Forward => self.forward(id, window, cx),
            Act::Translate => self.translate(id, window, cx),
            Act::Readers => {
                // The menu that was clicked goes first.
                let at = window.mouse_position();
                cx.defer_in(window, move |this, window, cx| {
                    this.open_readers(&message, at, window, cx);
                });
            }
            Act::Copy => {
                if let Some(text) = self.post(id).map(|post| post.text.clone()) {
                    cx.write_to_clipboard(gpui::ClipboardItem::new_string(text));
                    toast(cx.text("chat.textCopied"), window, cx);
                }
            }
            Act::Edit => self.edit(id, window, cx),
            Act::Unread => {
                let input = chat::UnreadMarkInput {
                    conversation,
                    message,
                    thread: self.thread.clone(),
                };
                // Else what is in sight would be read again at once.
                self.kept_unread = true;
                self.done::<chat::UnreadMark>(input, "chat.markedAsUnread", window, cx);
            }
            Act::Star => {
                let starred = self.post(id).is_some_and(|post| post.starred == Some(true));
                if let Some(post) = self.post_mut(id) {
                    post.message.starred = Some(!starred);
                }
                if starred {
                    let input = chat::MessageUnstarInput {
                        conversation,
                        message,
                    };
                    self.done::<chat::MessageUnstar>(input, "chat.message.unstarred", window, cx);
                } else {
                    let input = chat::MessageStarInput {
                        conversation,
                        message,
                    };
                    self.done::<chat::MessageStar>(input, "chat.message.starred", window, cx);
                }
            }
            Act::Pin => {
                let input = chat::MessagePinInput {
                    conversation: Some(conversation),
                    message,
                    note: None,
                };
                self.done::<chat::MessagePin>(input, "chat.board.saved", window, cx);
            }
            Act::Inbox => {
                let input = chat::MessageToInboxInput {
                    conversation,
                    message,
                };
                self.done::<chat::MessageToInbox>(input, "chat.forwardedToInbox", window, cx);
            }
            Act::Task => {
                let input = chat::MessageToTaskInput {
                    conversation,
                    message,
                };
                self.done::<chat::MessageToTask>(input, "chat.addedToTasks", window, cx);
            }
            Act::Link => {
                let place = RoomPlace::of(&conversation).thread(self.thread.as_deref());
                let address = Workspace::of(cx).api.address().to_string();
                let link = format!("{address}/{}", place.message(id).route());
                cx.write_to_clipboard(ClipboardItem::new_string(link));
                toast(cx.text("chat.linkCopied"), window, cx);
            }
            Act::Remove => {
                let input = chat::MessageRemoveInput {
                    conversation: Some(conversation),
                    message,
                };
                cx.call_in::<chat::MessageRemove>(window, input, |this, answer, window, cx| {
                    match answer {
                        Ok(removed) => {
                            if let Some(said) = &removed.recalled_text {
                                this.keep_recalled(&removed.message, Draft::recalled(said), cx);
                            }
                            this.read_one(&removed.message, cx);
                        }
                        Err(error) => toast_problem(&error, window, cx),
                    }
                });
            }
        }
    }

    /// What the person recalled can be written again, where the workspace allows it, and for as long as it says.
    fn keep_recalled(&mut self, id: &str, draft: Draft, cx: &mut Context<Self>) {
        let rule = self.room.take_back.as_ref();
        let Some(rule) = rule.filter(|rule| rule.mode == "recall" && rule.reedit) else {
            return;
        };
        let minutes = u64::try_from(rule.reedit_minutes).unwrap_or(0);
        let id = id.to_owned();
        self.recalled.insert(id.clone(), draft);
        cx.spawn(async move |this, cx| {
            let time = Duration::from_secs(minutes * 60);
            cx.background_executor().timer(time).await;
            let _ = this.update(cx, |this, cx| {
                this.recalled.remove(&id);
                this.measure(&id, cx);
            });
        })
        .detach();
    }

    /// Calls something that says when it is done.
    fn done<C: ows_api::Capability>(
        &mut self,
        input: C::Input,
        said: &'static str,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        cx.call_in::<C>(
            window,
            input,
            move |_, answer: Answer<C::Output>, window, cx| match answer {
                Ok(_) => toast(cx.text(said), window, cx),
                Err(error) => toast_problem(&error, window, cx),
            },
        );
        cx.notify();
    }

    fn reacted(&mut self, answer: Answer<Post>, window: &mut Window, cx: &mut Context<Self>) {
        match answer {
            Ok(post) => self.changed(post, cx),
            Err(error) => toast_problem(&error, window, cx),
        }
    }

    /// Adds the person's reaction, or takes it away where it is there already.
    pub fn react(&mut self, id: &str, emoji: &str, window: &Window, cx: &mut Context<Self>) {
        let Some(post) = self.post(id) else { return };
        let given = |given: &chat::message_get::Reaction| {
            given.emoji.as_deref() == Some(emoji) && given.mine == Some(true)
        };
        let mine = post.reactions.iter().any(given);
        let (conversation, message) = (self.room.id.clone(), id.to_owned());
        let emoji = emoji.to_owned();
        if mine {
            let input = chat::ReactionRemoveInput {
                conversation,
                message,
                emoji,
            };
            cx.call_in::<Unreact>(window, input, Self::reacted);
        } else {
            let input = chat::ReactionAddInput {
                conversation,
                message,
                emoji,
            };
            cx.call_in::<React>(window, input, Self::reacted);
        }
    }
}

pub fn now(cx: &gpui::App) -> i64 {
    cx.clock().now().timestamp().as_millisecond()
}

/// Who reacted with an emoji, for the words shown over it.
pub fn who(room: &Room, people: &[String], cx: &gpui::App) -> SharedString {
    let me = &Workspace::of(cx).me.user.id;
    let name = |id: &String| {
        if id == me {
            return cx.text("chat.you").to_string();
        }
        let known = room.people().iter().find(|person| person.id == *id);
        known.map_or_else(
            || cx.text("chat.someone").to_string(),
            |person| person.name.clone(),
        )
    };
    people
        .iter()
        .map(name)
        .collect::<Vec<_>>()
        .join(", ")
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_time_limit_is_said_in_its_best_unit() {
        assert_eq!(span(2), ("Minutes", 2));
        assert_eq!(span(90), ("Minutes", 90));
        assert_eq!(span(1440), ("Hours", 24));
        assert_eq!(span(4320), ("Days", 3));
        assert!(!is_over(0, 0, i64::MAX) && is_over(0, 1, 60_001) && !is_over(0, 1, 60_000));
    }
}
