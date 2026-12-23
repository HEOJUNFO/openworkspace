//! What is written about somebody, line by line: each with its name, a link where it leads somewhere, and a way to
//! copy it.

use gpui::{App, ClipboardItem, Div, Window, div, prelude::*, px};
use gpui_component::Sizable;
use ows_ui::{
    Named, Paints, Route, Words, Workspace, open, open_link,
    parts::{column, icon_button, quiet, row, toast},
};

#[derive(Default)]
pub struct Facts(Vec<(Label, String, Option<String>)>);
enum Label {
    Text(&'static str),
    Own(String),
}
impl Facts {
    pub fn text(&mut self, label: &'static str, value: Option<String>) {
        if let Some(value) = value.filter(|value| !value.trim().is_empty()) {
            self.0.push((Label::Text(label), value, None));
        }
    }
    pub fn link(&mut self, label: &'static str, value: &str, link: String) {
        self.0
            .push((Label::Text(label), value.to_owned(), Some(link)));
    }
    /// A field the person named.
    pub fn named(&mut self, label: &str, value: &str) {
        self.0
            .push((Label::Own(label.to_owned()), value.to_owned(), None));
    }

    pub fn draw(self, cx: &App) -> Div {
        let paint = cx.paint();
        let rows = self
            .0
            .into_iter()
            .enumerate()
            .map(|(at, (label, value, link))| {
                let label = match label {
                    Label::Text(id) => cx.text(id),
                    Label::Own(label) => label.into(),
                };
                let copied = value.clone();
                row()
                    .group("fact")
                    .items_start()
                    .gap(px(8.))
                    .child(
                        column()
                            .flex_1()
                            .min_w_0()
                            .child(quiet(label, cx))
                            .child(match link {
                                Some(link) => div()
                                    .id(("fact", at))
                                    .role(gpui::Role::Link)
                                    .relative()
                                    .cursor_pointer()
                                    .text_color(paint.primary)
                                    .hover(|text| text.underline())
                                    .child(value.clone())
                                    .on_click(move |_, window, cx| follow(&link, window, cx))
                                    .named(format!("fact {value}"))
                                    .into_any_element(),
                                None => div().child(value.clone()).into_any_element(),
                            }),
                    )
                    .child(
                        div()
                            .invisible()
                            .group_hover("fact", |button| button.visible())
                            .child(
                                icon_button(("copy", at), "content_copy", cx.text("contacts.copy"))
                                    .small()
                                    .on_click(move |_, window, cx| {
                                        cx.write_to_clipboard(ClipboardItem::new_string(
                                            copied.clone(),
                                        ));
                                        toast(cx.text("contacts.copied"), window, cx);
                                    }),
                            ),
                    )
            });
        column().gap(px(12.)).children(rows.collect::<Vec<_>>())
    }
}

/// An address is written to in Mail where the workspace has it.
pub fn follow(link: &str, window: &mut Window, cx: &mut App) {
    match link.strip_prefix("mailto:") {
        Some(to) if Workspace::of(cx).has("mail") => {
            open(Route::of(["mail"]).with("composeTo", to), window, cx);
        }
        _ => open_link(link, window, cx),
    }
}
