//! Formatting what is written: the marks around words, the beginnings of lines, links, and the bar that offers them.

use crate::{composer::Composer, rich::shade, text::Color};
use gpui::{
    AnyElement, App, AppContext, Context, IntoElement, ParentElement, SharedString, Styled, Window,
    actions, div, prelude::*, px,
};
use gpui_component::{
    Selectable,
    button::Button,
    input::{Input, InputState},
    menu::{DropdownMenu, PopupMenuItem},
};
use ows_ui::{
    Named, Words, main_key,
    parts::{Ask, column, field, icon_button, row, symbol},
};
use std::ops::Range;

actions!(chat, [Bold, Italic, Underline, Strike, Bullets, Link]);
pub const CONTEXT: &str = "ChatField";

pub fn keys(cx: &mut App) {
    let bold = gpui::KeyBinding::new(main_key!("b"), Bold, Some(CONTEXT));
    let italic = gpui::KeyBinding::new(main_key!("i"), Italic, Some(CONTEXT));
    let underline = gpui::KeyBinding::new(main_key!("u"), Underline, Some(CONTEXT));
    let link = gpui::KeyBinding::new(main_key!("k"), Link, Some(CONTEXT));
    let strike = gpui::KeyBinding::new(main_key!("shift-x"), Strike, Some(CONTEXT));
    let bullets = gpui::KeyBinding::new(main_key!("shift-8"), Bullets, Some(CONTEXT));
    cx.bind_keys([bold, italic, underline, link, strike, bullets]);
}

const COLORS: [(&str, Color); 6] = [
    ("black", Color::Black),
    ("red", Color::Red),
    ("blue", Color::Blue),
    ("green", Color::Green),
    ("yellow", Color::Yellow),
    ("grey", Color::Grey),
];

/// What a line begins with.
#[derive(Clone, Copy, PartialEq)]
pub enum Line {
    Bullet,
    Number,
    Quote,
}
impl Line {
    fn mark(self, at: usize) -> String {
        match self {
            Self::Bullet => "- ".into(),
            Self::Number => format!("{}. ", at + 1),
            Self::Quote => "> ".into(),
        }
    }
    /// How long the mark is that a line has already.
    fn found(self, line: &str) -> Option<usize> {
        match self {
            Self::Bullet => line.starts_with("- ").then_some(2),
            Self::Quote => line.starts_with("> ").then_some(2),
            Self::Number => {
                let digits = line.bytes().take_while(u8::is_ascii_digit).count();
                (digits > 0 && line[digits..].starts_with(". ")).then_some(digits + 2)
            }
        }
    }
}

/// Where each line begins that a selection touches.
fn lines(text: &str, chosen: &Range<usize>) -> Vec<usize> {
    let first = text[..chosen.start].rfind('\n').map_or(0, |at| at + 1);
    let within = text[first..chosen.end].match_indices('\n');
    let more = within.map(|(at, _)| first + at + 1);
    std::iter::once(first).chain(more).collect()
}

impl Composer {
    /// Puts a mark around what is chosen, or takes it away where it is there.
    pub fn wrap(&mut self, open: &str, close: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.field.update(cx, |state, cx| {
            let chosen = state.selected_range();
            let text = state.value();
            let inside =
                text[..chosen.start].ends_with(open) && text[chosen.end..].starts_with(close);
            if inside {
                state.set_selected_range(chosen.end..chosen.end + close.len(), cx);
                state.replace("", window, cx);
                state.set_selected_range(chosen.start - open.len()..chosen.start, cx);
                state.replace("", window, cx);
                let start = chosen.start - open.len();
                state.set_selected_range(start..chosen.end - open.len(), cx);
            } else {
                // From the end, so that the names inside stay the pieces they are.
                state.set_selected_range(chosen.end..chosen.end, cx);
                state.insert(close.to_owned(), window, cx);
                state.set_selected_range(chosen.start..chosen.start, cx);
                state.insert(open.to_owned(), window, cx);
                state.set_selected_range(chosen.start + open.len()..chosen.end + open.len(), cx);
            }
            state.focus(window, cx);
        });
        self.changed(window, cx);
    }

    /// Makes the chosen lines a list or a quote, or plain again where all of them are one.
    pub fn line(&mut self, line: Line, window: &mut Window, cx: &mut Context<Self>) {
        self.field.update(cx, |state, cx| {
            let (chosen, text) = (state.selected_range(), state.value());
            let starts = lines(&text, &chosen);
            let all = starts.iter().all(|at| line.found(&text[*at..]).is_some());
            let mut end = chosen.end;
            for (at, start) in starts.into_iter().enumerate().rev() {
                if let (true, Some(length)) = (all, line.found(&text[start..])) {
                    state.set_selected_range(start..start + length, cx);
                    state.replace("", window, cx);
                    end = end.saturating_sub(length);
                } else {
                    let mark = line.mark(at);
                    state.set_selected_range(start..start, cx);
                    end += mark.len();
                    state.insert(mark, window, cx);
                }
            }
            state.set_selected_range(end..end, cx);
            state.focus(window, cx);
        });
        self.changed(window, cx);
    }

    /// Asks for an address and what it is called.
    pub fn ask_link(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let state = self.field.read(cx);
        let chosen = state.selected_range();
        let words = state.value()[chosen.clone()].to_owned();
        let is_address = |text: &str| {
            let web = text.starts_with("http://") || text.starts_with("https://");
            web && text.len() > 10 && !text.contains([' ', '\n', '<', '>', '"', '`'])
        };
        let (label, address) = if is_address(&words) {
            (String::new(), words)
        } else {
            (words, "https://".into())
        };
        let label = cx.new(|cx| InputState::new(window, cx).default_value(label));
        let address = cx.new(|cx| InputState::new(window, cx).default_value(address));
        let (shown, view) = ((label.clone(), address.clone()), cx.entity());
        let ask = Ask::new(cx.text("chat.insertLink"), cx.text("chat.insert"));
        ask.open(
            move |_, cx| {
                let name = Input::new(&shown.0);
                let to = Input::new(&shown.1);
                let form = column().gap(px(12.));
                form.child(field(
                    cx.text("chat.linkText"),
                    row().relative().child(name).named("link-text"),
                    cx,
                ))
                .child(field(
                    cx.text("chat.webAddress"),
                    row().relative().child(to).named("link-address"),
                    cx,
                ))
                .into_any_element()
            },
            move |window, cx| {
                let address = address.read(cx).value().trim().to_owned();
                let label = label.read(cx).value().trim().to_owned();
                if !is_address(&address) || label.contains(['[', ']', '\n']) {
                    return false;
                }
                let link = if label.is_empty() {
                    address
                } else {
                    let address = address.replace('(', "%28").replace(')', "%29");
                    format!("[{label}]({address})")
                };
                view.update(cx, |this, cx| {
                    this.field.update(cx, |state, cx| {
                        state.set_selected_range(chosen.clone(), cx);
                        state.replace(link, window, cx);
                    });
                    this.changed(window, cx);
                });
                true
            },
            window,
            cx,
        );
    }

    /// The bar with everything that formats.
    pub fn formats(&self, cx: &mut Context<Self>) -> AnyElement {
        let wrapping = |name: &'static str,
                        icon,
                        label: &str,
                        open: &'static str,
                        close,
                        cx: &mut Context<Self>| {
            icon_button(name, icon, cx.text(label))
                .on_click(
                    cx.listener(move |this, _, window, cx| this.wrap(open, close, window, cx)),
                )
                .named(name)
                .into_any_element()
        };
        let lining = |name: &'static str, icon, label: &str, line, cx: &mut Context<Self>| {
            icon_button(name, icon, cx.text(label))
                .on_click(cx.listener(move |this, _, window, cx| this.line(line, window, cx)))
                .named(name)
                .into_any_element()
        };
        let link = icon_button("link", "link", cx.text("chat.insertLink"))
            .on_click(cx.listener(|this, _, window, cx| this.ask_link(window, cx)))
            .named("link");
        row()
            .relative()
            .flex_wrap()
            .gap(px(2.))
            .child(wrapping("bold", "format_bold", "chat.bold", "*", "*", cx))
            .child(wrapping(
                "italic",
                "format_italic",
                "chat.italic",
                "_",
                "_",
                cx,
            ))
            .child(wrapping(
                "underline",
                "format_underlined",
                "chat.underline",
                "[u]",
                "[/u]",
                cx,
            ))
            .child(self.colors(cx))
            .child(wrapping(
                "strike",
                "strikethrough_s",
                "chat.strikethrough",
                "~",
                "~",
                cx,
            ))
            .child(lining(
                "bullets",
                "format_list_bulleted",
                "chat.bulletedList",
                Line::Bullet,
                cx,
            ))
            .child(lining(
                "numbers",
                "format_list_numbered",
                "chat.numberedList",
                Line::Number,
                cx,
            ))
            .child(lining(
                "quote-line",
                "format_quote",
                "chat.blockQuote",
                Line::Quote,
                cx,
            ))
            .child(link)
            .child(wrapping("code", "code", "chat.code", "`", "`", cx))
            .child(wrapping(
                "code-block",
                "code_blocks",
                "chat.codeBlock",
                "```\n",
                "\n```",
                cx,
            ))
            .named("formats")
            .into_any_element()
    }

    fn colors(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let view = cx.entity();
        let label = cx.text("chat.textColor");
        let button = icon_button("color", "format_color_text", label).selected(false);
        div()
            .relative()
            .named("color")
            .child(Button::dropdown_menu(button, move |menu, _, cx| {
                COLORS.into_iter().fold(menu, |menu, (color, ink)| {
                    let view = view.clone();
                    let label = cx.text(&format!("chat.color.{color}"));
                    let read: SharedString = label.clone();
                    let item = PopupMenuItem::element(move |_, cx| {
                        let ink = shade(ink, cx);
                        row()
                            .relative()
                            .gap(px(8.))
                            .child(symbol("format_color_text").size(px(18.)).text_color(ink))
                            .child(label.clone())
                            .named(format!("color {color}"))
                    });
                    menu.item(
                        item.accessibility_label(read)
                            .on_click(move |_, window, cx| {
                                let open = format!("[color={color}]");
                                view.update(cx, |this, cx| {
                                    this.wrap(&open, "[/color]", window, cx)
                                });
                            }),
                    )
                })
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_selection_touches_whole_lines() {
        let text = "one\ntwo\nthree";
        assert_eq!(lines(text, &(1..2)), [0]);
        assert_eq!(lines(text, &(5..9)), [4, 8]);
        assert_eq!(lines(text, &(3..3)), [0]);
        assert_eq!(Line::Number.found("12. twelve"), Some(4));
        assert_eq!(Line::Number.found("12 twelve"), None);
        assert_eq!(Line::Bullet.found("-none"), None);
    }
}
