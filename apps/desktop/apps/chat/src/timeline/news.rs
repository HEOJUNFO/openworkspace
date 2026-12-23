//! What the workspace says while a conversation is open: new messages, changed ones, those that are taken away, and
//! what happened to the conversation itself.

use super::Timeline;
use crate::wire::{GetPost, GetRoom, ListPosts, Post};
use gpui::Context;
use ows_api::chat;
use ows_ui::{Calls, News};

/// What happens to a conversation and is said between its messages, in a line of its own or on a card.
const TOLD: [&str; 11] = [
    "agent.",
    "call.",
    "conversation.",
    "ephemeral.timer",
    "faq.",
    "meeting.",
    "member.",
    "membership.",
    "poll.",
    "standup.",
    "survey.",
];
/// What changes who is in a conversation, or what one may do there.
const ABOUT: [&str; 7] = [
    "agent.",
    "conversation.",
    "ephemeral.",
    "member.",
    "membership.",
    "policy.",
    "preference.",
];

impl Timeline {
    pub(super) fn hear(&mut self, news: &News, cx: &mut Context<Self>) {
        let event = match news {
            News::Event(event) => event,
            News::Reread => {
                self.read_room(cx);
                return self.read_newer(cx);
            }
            News::Online(true) => return self.deliver_all(cx),
            _ => return,
        };
        let given = |name: &str| event.data.get(name).and_then(|value| value.as_str());
        if let Some(item) = given("item").filter(|_| event.kind.starts_with("todos.item.")) {
            return self.task_changed(item, cx);
        }
        let Some(kind) = event.kind.strip_prefix("chat.") else {
            return;
        };
        if kind == "policy.changed" {
            return self.read_room(cx);
        }
        if given("conversation") != Some(&self.room.id) {
            return;
        }
        let thread = given("thread");
        match kind {
            "conversation.cleared" => {
                let floor = event.data.get("clearedBeforePosition");
                let floor = floor.and_then(|floor| floor.as_i64()).unwrap_or(0);
                self.keep_posts(|post| post.position > floor);
                self.older = false;
                self.lay(cx);
            }
            "message.removed" if given("by") == Some("expiry") => {
                let gone = given("message").unwrap_or_default().to_owned();
                self.keep_posts(|post| post.id != gone);
                return self.lay(cx);
            }
            "ephemeral.ended" => {
                self.keep_posts(|_| false);
                self.lay(cx);
            }
            "message.created" if thread == self.thread.as_deref() => {
                self.read_newest(cx);
                // Whoever answers follows the thread from then on, and its replies are counted at its root.
                if let Some(root) = thread {
                    self.read_one(root, cx);
                }
                return;
            }
            _ => {}
        }
        let starts = |all: &[&str]| all.iter().any(|one| kind.starts_with(one));
        if starts(&ABOUT) {
            self.read_room(cx);
        }
        // A reply changes what stands under the message its thread began with.
        for id in [given("message"), thread].into_iter().flatten() {
            self.read_one(id, cx);
        }
        if starts(&TOLD) {
            self.read_newest(cx);
        }
    }

    /// Reads what came, unless the person is far above it: there it is read once they come down.
    fn read_newest(&mut self, cx: &mut Context<Self>) {
        if !self.newer {
            self.read_newer(cx);
        }
    }
    /// Reads what came after the last message that is shown.
    pub(super) fn read_newer(&mut self, cx: &mut Context<Self>) {
        if std::mem::replace(&mut self.reading, true) {
            // What is on its way may have been asked for before this one came.
            self.late = true;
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
            this.catch_up(cx);
        });
    }

    /// Reads what was told while something else was on its way.
    pub(super) fn catch_up(&mut self, cx: &mut Context<Self>) {
        if std::mem::take(&mut self.late) {
            self.read_newest(cx);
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
}
