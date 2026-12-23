//! Messages that vanish: in an ephemeral conversation each has a time to be read in and a time after it was read. The
//! workspace is told which were in sight, and what has ended is taken away at once.

use crate::timeline::Timeline;
use gpui::{Context, Window};
use ows_api::chat;
use ows_ui::{Calls, When, Workspace};
use std::time::Duration;

impl Timeline {
    pub fn watch_end(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.room.kind() != "ephemeral" {
            return;
        }
        cx.spawn_in(window, async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(1)).await;
                let gone = this.update_in(cx, |this, window, cx| {
                    this.let_end(cx);
                    if window.is_window_active() {
                        this.tell_seen(cx);
                    }
                });
                if gone.is_err() {
                    return;
                }
            }
        })
        .detach();
    }
    fn let_end(&mut self, cx: &mut Context<Self>) {
        let now = cx.clock().now().timestamp().as_millisecond();
        let before = self.posts().count();
        self.keep_posts(|post| {
            let state = post.ephemeral.as_ref();
            let ends = state.map(|state| state.expires_at).or(post.expires_at);
            ends.is_none_or(|ends| ends > now)
        });
        if self.posts().count() < before {
            self.lay(cx);
        }
    }
    /// The time after reading begins once the workspace knows that a message was seen.
    fn tell_seen(&mut self, cx: &mut Context<Self>) {
        let me = Workspace::of(cx).me.user.id.clone();
        let unseen = self.posts().filter(|post| {
            let waits = post
                .ephemeral
                .as_ref()
                .is_some_and(|state| state.read_triggered_at.is_none());
            waits && !post.is_mine(&me) && !self.busy.contains(&post.id)
        });
        let messages: Vec<_> = unseen.map(|post| post.id.clone()).collect();
        if messages.is_empty() {
            return;
        }
        self.busy.extend(messages.iter().cloned());
        let input = chat::EphemeralDisplayInput {
            conversation: self.room.id.clone(),
            messages,
        };
        cx.call::<chat::EphemeralDisplay>(input, |this, answer, cx| {
            for one in answer.map(|answer| answer.updated).unwrap_or_default() {
                this.read_one(&one.id, cx);
            }
        });
    }
}
