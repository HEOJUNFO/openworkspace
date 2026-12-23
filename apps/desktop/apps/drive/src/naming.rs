//! The field over the shared drives that lists those whose names hold what is typed.

use crate::{Drive, place::Place};
use gpui::{AppContext, Context, Div, Entity, Subscription, Window, div, prelude::*, px};
use gpui_component::{
    Sizable,
    input::{Input, InputEvent, InputState},
};
use ows_ui::{
    Named, Words,
    parts::{row, symbol},
};

pub struct Naming {
    field: Entity<InputState>,
    _typed: Subscription,
}
impl Naming {
    pub fn draw(&self) -> Div {
        let field = Input::new(&self.field)
            .small()
            .prefix(symbol("search").size(px(16.)))
            .cleanable(true);
        row()
            .child(
                div()
                    .relative()
                    .w(px(280.))
                    .child(field)
                    .named("name-drives"),
            )
            .child(div().flex_1())
    }
}

impl Drive {
    /// The field where the place that is open has one, empty.
    pub fn name_drives(&self, window: &mut Window, cx: &mut Context<Self>) -> Option<Naming> {
        (self.place == Place::Drives).then(|| {
            let says = cx.text("drive.filterDrivesByName");
            let field = cx.new(|cx| InputState::new(window, cx).placeholder(says));
            let _typed = cx.subscribe(&field, |this, field, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    this.filter.words = vec![field.read(cx).value().to_string()];
                    this.filter.words.retain(|words| !words.is_empty());
                    this.choice.clear();
                    this.arrange(cx);
                }
            });
            Naming { field, _typed }
        })
    }
}
