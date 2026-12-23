//! What is written on its way to the workspace. Each message has its id from the beginning, so that a second try never
//! makes a second message, and what did not arrive outlives the client.

use crate::{
    composer::{Composer, Written},
    draft::Draft,
    timeline::Timeline,
    wire::{EditPost, SendPost},
};
use gpui::{App, Context, Entity, Window};
use ows_api::chat;
use ows_ui::{Calls, Words, Workspace, parts::toast_problem};
use serde::{Deserialize, Serialize};

/// A message on its way, or one that did not get through.
#[derive(Serialize, Deserialize)]
pub struct Unsent {
    pub id: String,
    pub draft: Draft,
    pub problem: Option<String>,
}

impl Timeline {
    /// Sends what was written, or saves the message that was written anew.
    pub fn written(
        &mut self,
        _: &Entity<Composer>,
        written: &Written,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let draft = written.draft.clone();
        if let Some(message) = &written.edits {
            let input = draft.change(&home(cx), &self.room.id, message);
            // Where that fails, the text stays in the field.
            return cx.call_in::<EditPost>(
                window,
                input,
                |this, answer, window, cx| match answer {
                    Ok(post) => {
                        this.changed(post, cx);
                        this.composer
                            .update(cx, |composer, cx| composer.stop_editing(window, cx));
                    }
                    Err(error) => toast_problem(&error, window, cx),
                },
            );
        }
        self.kept_unread = false;
        let id = new_id();
        self.unsent.push(Unsent {
            id: id.clone(),
            draft,
            problem: None,
        });
        self.keep_unsent(cx);
        self.lay(cx);
        self.latest(window, cx);
        self.deliver(vec![id], cx);
    }

    pub fn unsent_place(&self) -> String {
        let thread = self.thread.as_deref().unwrap_or_default();
        format!("chat.unsent/{}/{thread}", self.room.id)
    }
    /// What did not arrive yet outlives the client.
    pub fn keep_unsent(&self, cx: &App) {
        if self.room.kind() != "ephemeral" {
            let store = &Workspace::of(cx).store;
            store.choose(&self.unsent_place(), &self.unsent);
        }
    }
    pub fn drop_unsent(&mut self, id: &str, cx: &mut Context<Self>) {
        self.unsent.retain(|unsent| unsent.id != id);
        self.keep_unsent(cx);
        self.lay(cx);
    }

    /// Sends everything that waits, as when the connection is back.
    pub fn deliver_all(&mut self, cx: &mut Context<Self>) {
        let ids = self.unsent.iter().map(|unsent| unsent.id.clone());
        self.deliver(ids.collect(), cx);
    }
    /// Sends what waits, one after the other, so that it arrives in the order it was written in. The ids stay the
    /// same, so that a second try never makes a second message.
    pub fn deliver(&mut self, ids: Vec<String>, cx: &mut Context<Self>) {
        let mut ids = ids.into_iter();
        let Some(id) = ids.next() else { return };
        let rest = ids.collect();
        let Some(unsent) = self.unsent.iter_mut().find(|unsent| unsent.id == id) else {
            return self.deliver(rest, cx);
        };
        unsent.problem = None;
        let input = chat::MessageSendInput {
            thread: self.thread.clone(),
            id: Some(id.clone()),
            ..unsent.draft.message(&home(cx), &self.room.id)
        };
        cx.call::<SendPost>(input, move |this, answer, cx| {
            match answer {
                Ok(post) => this.put(post),
                Err(error) => {
                    let mut unsent = this.unsent.iter_mut();
                    if let Some(unsent) = unsent.find(|unsent| unsent.id == id) {
                        unsent.problem = Some(cx.problem(&error).to_string());
                    }
                }
            }
            this.keep_unsent(cx);
            this.lay(cx);
            this.deliver(rest, cx);
        });
        cx.notify();
    }
}

/// The id of the workspace, as mentions carry it.
fn home(cx: &App) -> String {
    let workspace = Workspace::of(cx).me.workspace.as_ref();
    workspace
        .map(|workspace| workspace.id.clone())
        .unwrap_or_default()
}

/// `m-` and a random UUID, as the page names its messages.
pub fn new_id() -> String {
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
