//! Messages in the reader's own language: one at a time when asked for, or all of them where the person wants so. The
//! translation stands in place of the words, and the original is one click away.

use crate::{
    timeline::Timeline,
    wire::{Post, named},
};
use gpui::{AnyElement, Context, IntoElement, ParentElement, SharedString, Window, prelude::*};
use gpui_component::{
    Sizable,
    button::{Button, ButtonVariants},
};
use ows_api::{chat, translation};
use ows_ui::{
    Calls, Named, Words, Workspace,
    parts::{quiet, symbol, toast_problem},
};
use serde::{Serialize, de::DeserializeOwned};

/// What is known of a message in the reader's language.
pub enum Read {
    /// The translator has it.
    Asked,
    /// It reads as it was written.
    AsWritten,
    Translated {
        text: String,
        mentions: Vec<chat::message_get::Mention>,
        from: Option<String>,
        /// The person wants to see what was written.
        original: bool,
    },
}

/// The same thing as another module's type names it.
fn again<T: Serialize, U: DeserializeOwned + Default>(thing: &T) -> U {
    let value = serde_json::to_value(thing).unwrap_or_default();
    serde_json::from_value(value).unwrap_or_default()
}

impl Timeline {
    pub fn translates(&self, cx: &gpui::App) -> bool {
        let status = self.book.read(cx).translation.as_ref();
        status.is_some_and(|status| status.message.state == "ready")
            && self.room.encrypted != Some(true)
    }
    /// The words of a message as they are to be shown: translated where they are, and else as written.
    pub fn shown_blocks(&self, post: &Post) -> Vec<crate::text::Block> {
        match self.read_in.get(&post.id) {
            Some(Read::Translated {
                text,
                mentions,
                original: false,
                ..
            }) => crate::text::blocks(text, &named(text, mentions), post.everyone),
            _ => post.blocks(),
        }
    }

    pub fn translate(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let input = translation::MessageTranslateInput {
            conversation: self.room.id.clone(),
            message: Some(id.to_owned()),
            to: cx.language().tag().to_owned(),
            ..Default::default()
        };
        self.read_in.insert(id.to_owned(), Read::Asked);
        let id = id.to_owned();
        cx.call_in::<translation::MessageTranslate>(
            window,
            input,
            move |this, answer, window, cx| {
                match answer {
                    Ok(read) => {
                        let read = Read::Translated {
                            text: read.text.unwrap_or_default(),
                            mentions: again(&read.mentions.unwrap_or_default()),
                            from: read.from,
                            original: false,
                        };
                        this.read_in.insert(id.clone(), read);
                    }
                    Err(error) => {
                        this.read_in.remove(&id);
                        toast_problem(&error, window, cx);
                    }
                }
                this.measure(&id, cx);
            },
        );
        cx.notify();
    }
    /// Translates what others wrote, where the person wants everything in their own language.
    pub fn translate_all(&mut self, cx: &mut Context<Self>) {
        let status = self.book.read(cx).translation.as_ref();
        let wants = status.is_some_and(|status| status.automatic.value);
        if !wants || !self.translates(cx) {
            return;
        }
        let me = Workspace::of(cx).me.user.id.clone();
        let unread = self.posts().filter(|post| {
            let known = self.read_in.contains_key(&post.id);
            !known && post.is_whole() && !post.is_mine(&me) && !post.text.trim().is_empty()
        });
        // The workspace takes fifty at once. The latest go first.
        let mut messages: Vec<_> = unread.map(|post| post.id.clone()).collect();
        messages = messages.split_off(messages.len().saturating_sub(50));
        if messages.is_empty() {
            return;
        }
        for id in &messages {
            self.read_in.insert(id.clone(), Read::Asked);
        }
        let input = translation::MessageTranslateInput {
            conversation: self.room.id.clone(),
            messages: Some(messages.clone()),
            to: cx.language().tag().to_owned(),
            ..Default::default()
        };
        cx.call::<translation::MessageTranslate>(input, move |this, answer, cx| {
            for id in &messages {
                this.read_in.insert(id.clone(), Read::AsWritten);
            }
            let Ok(answer) = answer else { return };
            for one in answer.messages.into_iter().flatten() {
                if let Some(text) = one.text.filter(|_| one.state == "translated") {
                    let read = Read::Translated {
                        text,
                        mentions: again(&one.mentions.unwrap_or_default()),
                        from: one.from,
                        original: false,
                    };
                    this.read_in.insert(one.message.clone(), read);
                    this.measure(&one.message, cx);
                }
            }
            this.translate_all(cx);
        });
    }

    /// The line under a translated message that shows what was written, and the translation again.
    pub fn translation_line(&self, post: &Post, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (from, original) = match self.read_in.get(&post.id)? {
            Read::Asked => return Some(quiet(cx.text("chat.translating"), cx).into_any_element()),
            Read::AsWritten => return None,
            Read::Translated { from, original, .. } => (from, *original),
        };
        let language = from.as_ref().and_then(|from| {
            let tag = from.split('-').next().unwrap_or(from);
            cx.language().text_if(&format!("chat.language.{tag}"))
        });
        let label = match language {
            _ if original => cx.text("chat.showTranslation"),
            Some(language) => {
                let language = language.to_string();
                cx.text_with("chat.viewOriginalIn", &[("language", (&language).into())])
            }
            None => cx.text("chat.viewOriginal"),
        };
        let id = post.id.clone();
        let toggle = Button::new(SharedString::from(format!("original {id}")))
            .link()
            .small()
            .icon(symbol("language"))
            .label(label)
            .on_click(cx.listener(move |this, _, _, cx| {
                if let Some(Read::Translated { original, .. }) = this.read_in.get_mut(&id) {
                    *original = !*original;
                }
                this.measure(&id, cx);
            }))
            .named("translation");
        Some(gpui::div().flex().child(toggle).into_any_element())
    }
}
