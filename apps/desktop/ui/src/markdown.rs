//! Markdown as it is read: headings, lists, tables, code that can be copied, and links to places of the workspace. The
//! text may be anyone's, so no picture is fetched for it and a link goes only where `open_link` lets it go.

use crate::{
    look::Paints,
    open_link,
    parts::{Named, icon_button},
    workspace::Words,
};
use gpui::{
    App, ClipboardItem, ElementId, ImageSource, Overflow, Resource, SharedString, StyleRefinement,
    div, prelude::*,
};
use gpui_component::{
    Sizable,
    text::{TextView, TextViewStyle},
};

/// `id` tells the text from others on the screen, and stays while the text grows.
pub fn markdown(id: impl Into<ElementId>, text: impl Into<SharedString>, cx: &App) -> TextView {
    let paint = cx.paint();
    let head = StyleRefinement::default().text_color(paint.on_surface_variant);
    let mut table = StyleRefinement::default();
    table.overflow.x = Some(Overflow::Scroll);
    TextView::markdown(id, text)
        .selectable(true)
        .style(TextViewStyle::default().table(table).table_head(head))
        .image_source(|_| ImageSource::Resource(Resource::Embedded("symbols/image.svg".into())))
        .on_link_click(|link, _, window, cx| open_link(link, window, cx))
        .code_block_actions(|block, _, cx| {
            let code = block.code();
            div()
                .relative()
                .child(
                    icon_button("copy-code", "content_copy", cx.text("ui.copyCode"))
                        .small()
                        .on_click(move |_, _, cx| {
                            cx.write_to_clipboard(ClipboardItem::new_string(code.to_string()));
                        }),
                )
                .named("copy-code")
        })
}
