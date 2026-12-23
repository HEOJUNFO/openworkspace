//! What stands in the cells of a list, beside plain words.

use crate::{
    cards::{Tone, state},
    parts::{column, quiet, row},
};
use gpui::{AnyElement, App, SharedString, div, prelude::*, px};

/// Someone in a list: their face, their name, and a word under it.
pub fn who(
    id: &str,
    name: &str,
    picture: Option<&String>,
    under: Option<&String>,
    cx: &App,
) -> AnyElement {
    row()
        .min_w_0()
        .gap(px(10.))
        .child(crate::people::person(
            id,
            name.to_owned(),
            picture.cloned(),
            28.,
            cx,
        ))
        .child(
            column()
                .min_w_0()
                .child(div().truncate().child(name.to_owned()))
                .children(
                    under
                        .filter(|under| !under.is_empty())
                        .map(|under| quiet(under.clone(), cx).text_size(px(12.)).truncate()),
                ),
        )
        .into_any_element()
}

/// Two lines in a list: what it is, and a word under it.
pub fn two(title: impl Into<SharedString>, under: impl Into<SharedString>, cx: &App) -> AnyElement {
    let under: SharedString = under.into();
    column()
        .min_w_0()
        .child(div().truncate().child(title.into()))
        .children((!under.is_empty()).then(|| quiet(under, cx).text_size(px(12.)).truncate()))
        .into_any_element()
}

/// A chip in a list.
pub fn chip_in(text: impl Into<SharedString>, tone: Tone, cx: &App) -> AnyElement {
    row().child(state(text, tone, cx)).into_any_element()
}
