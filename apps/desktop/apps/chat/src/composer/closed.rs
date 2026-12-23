//! What stands in the field's place where nothing can be written: why, and the way back where there is one.

use super::Composer;
use gpui::{AnyElement, App, Context, IntoElement, ParentElement, SharedString, Styled, div, px};
use gpui_component::{Sizable, button::Button};
use ows_api::chat;
use ows_ui::{Named, Paints, Words, parts::row};

impl Composer {
    /// Why nothing can be written here, where that is so.
    fn why_closed(&self, cx: &App) -> Option<SharedString> {
        let refused = self.room.may("post", cx).err();
        let gone = self.room.peer_departed == Some(true);
        let id = if refused.is_some() && self.room.blocked_by_me == Some(true) {
            "chat.dm.blocked"
        } else if gone && self.room.peer_state.as_deref() == Some("erased") {
            "chat.readonly.erased"
        } else if gone {
            "chat.readonly.departed"
        } else {
            return refused;
        };
        let name = self.room.name(cx).to_string();
        Some(cx.text_with(id, &[("name", (&name).into())]))
    }

    pub fn closed(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let why = self.why_closed(cx)?;
        let unblock = (self.room.blocked_by_me == Some(true)).then(|| {
            let button = Button::new("unblock-here").outline().small();
            let button = button.label(cx.text("chat.dm.unblock"));
            let allow = cx.listener(|this, _, window, cx| {
                let change = chat::PreferenceUpdateInput {
                    conversation: Some(this.room.id.clone()),
                    blocked: Some(false),
                    ..Default::default()
                };
                this.book
                    .update(cx, |book, cx| book.prefer(change, window, cx));
            });
            button.on_click(allow).named("unblock-here")
        });
        let paint = cx.paint();
        let line = row()
            .gap(px(10.))
            .p(px(12.))
            .rounded(px(8.))
            .bg(paint.surface_container)
            .text_color(paint.on_surface_variant)
            .child(div().min_w_0().child(why))
            .children(unblock);
        Some(line.named("no-field").into_any_element())
    }
}
