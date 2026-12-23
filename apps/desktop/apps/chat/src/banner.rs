//! What holds for a conversation while one reads and writes there, in lines above it: that nobody outside is listening
//! or somebody is, that messages do not stay, that the connection is gone, and that a link led to something removed.

use crate::{Chat, new::span, place::RoomPlace, wire::Room};
use gpui::{
    AnyElement, Context, Div, IntoElement, ParentElement, SharedString, Styled, Window, prelude::*,
    px,
};
use ows_api::chat;
use ows_ui::{
    Calls, Named, Paints, Words, Workspace,
    parts::{Parts, column, icon_button, quiet, row, symbol},
};

/// How long messages stay where no history is kept, unless the conversation says otherwise.
const HOURS: i64 = 24;

fn line(icon: &str, words: impl IntoElement, cx: &Context<Chat>) -> Div {
    let paint = cx.paint();
    row()
        .w_full()
        .flex_none()
        .gap(px(10.))
        .px(px(20.))
        .py(px(8.))
        .bg(paint.surface_container)
        .text_color(paint.on_surface_variant)
        .child(symbol(icon).size(px(18.)).flex_none())
        .child(column().flex_1().min_w_0().child(words))
}

impl Chat {
    pub fn banners(&self, room: &Room, unsent: usize, cx: &mut Context<Self>) -> Parts {
        let mut lines: Parts = vec![];
        if let Some(ends) = &room.ephemeral {
            let words = if ends.ended_at.is_some() {
                column().child(cx.text("chat.ephemeral.endedBanner"))
            } else {
                let read = span(ends.read_seconds, cx).to_string();
                let unread = span(ends.unread_seconds, cx).to_string();
                let given = [("read", (&read).into()), ("unread", (&unread).into())];
                let timers = cx.text_with("chat.ephemeral.bannerTimers", &given);
                let rights = cx.text("chat.ephemeral.bannerEndRights");
                column()
                    .child(format!("{timers} {rights}"))
                    .child(quiet(cx.text("chat.ephemeral.bannerLimits"), cx))
            };
            lines.push(
                line("schedule", words, cx)
                    .named("banner-timers")
                    .into_any_element(),
            );
        }
        if !Workspace::hub(cx).read(cx).online {
            let words = if unsent > 0 {
                let count = i64::try_from(unsent).unwrap_or(i64::MAX);
                cx.text_with("chat.offline.queued", &[("count", count.into())])
            } else {
                cx.text("chat.offline.banner")
            };
            lines.push(
                line("cloud_off", words, cx)
                    .named("banner-offline")
                    .into_any_element(),
            );
        }
        if room.external == Some(true) {
            let words = cx.text("chat.externalConversation");
            lines.push(
                line("public", words, cx)
                    .named("banner-external")
                    .into_any_element(),
            );
        }
        let keeps =
            matches!(room.kind(), "self" | "ephemeral") || room.history_enabled != Some(false);
        if !keeps {
            let hours = room.history_off_expiry_hours.unwrap_or(HOURS);
            let words = cx.text_with("chat.history.offBanner", &[("hours", hours.into())]);
            lines.push(
                line("history", words, cx)
                    .named("banner-history")
                    .into_any_element(),
            );
        }
        let open = self.room.ready();
        if let Some(reason) = open.and_then(|open| open.read(cx).untranslated.clone()) {
            let reason = reason.to_string();
            let words = cx.text_with("chat.translationRefused", &[("reason", (&reason).into())]);
            let close = icon_button("close-untranslated", "close", cx.text("chat.dismiss"));
            let close = close.on_click(cx.listener(|this, _, _, cx| {
                if let Some(open) = this.room.ready() {
                    open.update(cx, |open, _| open.untranslated = None);
                }
                cx.notify();
            }));
            lines.push(
                line("translate", words, cx)
                    .child(close.named("close-untranslated"))
                    .named("banner-untranslated")
                    .into_any_element(),
            );
        }
        let rules = self.rules.as_ref();
        let rules = rules.map(|rules| rules.read(cx).lines(room.manages(), cx));
        for (name, words) in rules.into_iter().flatten() {
            let room = room.clone();
            lines.push(
                line("forward", words, cx)
                    .id(name)
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.show_forwarding(&room, window, cx);
                    }))
                    .named(name)
                    .into_any_element(),
            );
        }
        lines.extend(self.gone.clone().map(|words| self.gone_line(words, cx)));
        lines
    }

    fn gone_line(&self, words: SharedString, cx: &mut Context<Self>) -> AnyElement {
        let close = icon_button("close-gone", "close", cx.text("chat.dismiss"));
        let close = close.on_click(cx.listener(|this, _, _, cx| {
            this.gone = None;
            cx.notify();
        }));
        line("info", words, cx)
            .child(close.named("close-gone"))
            .named("banner-gone")
            .into_any_element()
    }

    /// Follows an address into a conversation. One that names a thread or a message is asked about first: what was
    /// removed opens what is left of it, and says so.
    pub fn follow_link(
        &mut self,
        place: RoomPlace,
        window: &mut Window,
        cx: &mut Context<Self>,
        then: fn(&mut Self, RoomPlace, &mut Window, &mut Context<Self>),
    ) {
        self.gone = None;
        if place.thread.is_none() && place.message.is_none() {
            return then(self, place, window, cx);
        }
        let input = chat::MessageLocateInput {
            conversation: place.room.clone(),
            thread: place.thread.clone(),
            message: place.message.clone(),
        };
        cx.call_in::<chat::MessageLocate>(window, input, move |this, answer, window, cx| {
            if !this.is_at(&place) {
                return;
            }
            let Ok(found) = answer else {
                return then(this, place, window, cx);
            };
            let left = place.left(&found.thread, &found.message);
            if found.reason.is_some() {
                this.gone = Some(cx.text(if left.thread.is_none() && place.thread.is_some() {
                    "chat.link.threadGone"
                } else {
                    "chat.link.messageGone"
                }));
            }
            then(this, left, window, cx);
        });
    }
}
