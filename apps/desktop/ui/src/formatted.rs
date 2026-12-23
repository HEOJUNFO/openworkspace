//! Text with a little form: the page's `FormattedText`, which answers to a form and an approval's message are written
//! in. It is plain text with marks a person can read as they are: `**bold**`, `_italic_`, `++underlined++`, `## ` for a
//! heading, `- ` and `1. ` for lists, and a backslash before a mark that is meant as itself. Each line stands alone.

use crate::Off;
use crate::{
    look::Paints,
    parts::{Named, column, icon_button, row},
    workspace::Words,
};
use gpui::{
    App, Context, Div, Entity, FontStyle, FontWeight, HighlightStyle, IntoElement, ParentElement,
    Render, SharedString, Styled, StyledText, UnderlineStyle, Window, div, prelude::*, px,
};
use gpui_component::{
    Sizable,
    input::{Textarea, TextareaState},
};
use std::ops::Range;

#[derive(Clone, Copy, Default, PartialEq, Debug)]
struct Marks {
    bold: bool,
    italic: bool,
    underline: bool,
}
#[derive(Debug, PartialEq)]
enum Kind {
    Plain,
    Heading,
    Item(String),
}
struct Line {
    kind: Kind,
    text: String,
    marked: Vec<(Range<usize>, Marks)>,
}

fn kind_of(line: &str) -> (Kind, &str) {
    if let Some(rest) = line.strip_prefix("## ") {
        return (Kind::Heading, rest);
    }
    if let Some(rest) = line.strip_prefix("- ") {
        return (Kind::Item("\u{2022}".into()), rest);
    }
    let digits = line.bytes().take_while(u8::is_ascii_digit).count();
    match line[digits..].strip_prefix(". ") {
        Some(rest) if digits > 0 => (Kind::Item(format!("{}.", &line[..digits])), rest),
        _ => (Kind::Plain, line),
    }
}

fn read(line: &str) -> Line {
    let (kind, body) = kind_of(line);
    let (mut text, mut marked) = (String::new(), vec![]);
    let (mut marks, mut from, mut at) = (Marks::default(), 0, 0);
    while at < body.len() {
        let rest = &body[at..];
        if let Some(letter) = rest
            .strip_prefix('\\')
            .and_then(|rest| rest.chars().next())
            .filter(|letter| "\\*_+".contains(*letter))
        {
            text.push(letter);
            at += 2;
            continue;
        }
        let token = ["**", "++", "_"]
            .into_iter()
            .find(|token| rest.starts_with(token));
        if let Some(token) = token {
            let mut next = marks;
            let flag = match token {
                "**" => &mut next.bold,
                "++" => &mut next.underline,
                _ => &mut next.italic,
            };
            // A mark opens where it closes again, and an underscore only where a word begins.
            let begins = token != "_" || !body[..at].ends_with(|c: char| c.is_alphanumeric());
            if *flag || (begins && rest[token.len()..].contains(token)) {
                *flag = !*flag;
                if marks != Marks::default() && from < text.len() {
                    marked.push((from..text.len(), marks));
                }
                (marks, from) = (next, text.len());
                at += token.len();
                continue;
            }
        }
        let letter = rest.chars().next().expect("there is a rest");
        text.push(letter);
        at += letter.len_utf8();
    }
    if marks != Marks::default() && from < text.len() {
        marked.push((from..text.len(), marks));
    }
    Line { kind, text, marked }
}

/// Draws it.
pub fn formatted(text: &str, _: &App) -> Div {
    let lines = text.lines().map(|line| {
        let line = read(line);
        let styles = line.marked.into_iter().map(|(range, marks)| {
            let style = HighlightStyle {
                font_weight: marks.bold.then_some(FontWeight::BOLD),
                font_style: marks.italic.then_some(FontStyle::Italic),
                underline: marks.underline.then(|| UnderlineStyle {
                    thickness: px(1.),
                    ..Default::default()
                }),
                ..Default::default()
            };
            (range, style)
        });
        let words = StyledText::new(line.text).with_highlights(styles);
        match line.kind {
            Kind::Plain => div().min_h(px(20.)).child(words),
            Kind::Heading => div()
                .pt(px(4.))
                .text_size(px(15.))
                .font_weight(FontWeight::BOLD)
                .child(words),
            Kind::Item(mark) => row()
                .items_start()
                .gap(px(6.))
                .pl(px(6.))
                .child(div().flex_none().min_w(px(12.)).child(mark))
                .child(div().min_w_0().flex_1().child(words)),
        }
    });
    column().gap(px(2.)).children(lines)
}

/// The same without its marks, for one line of a list.
pub fn unformatted(text: &str) -> String {
    let lines: Vec<_> = text.lines().map(|line| read(line).text).collect();
    lines.join(" ")
}

/// A field for it: a text with a bar that puts the marks around what is chosen, or takes them away.
pub struct Writing {
    pub text: Entity<TextareaState>,
    pub disabled: bool,
    name: SharedString,
}
impl Writing {
    pub fn new(name: impl Into<SharedString>, text: Entity<TextareaState>) -> Self {
        Self {
            text,
            disabled: false,
            name: name.into(),
        }
    }
    fn wrap(&mut self, mark: &'static str, window: &mut Window, cx: &mut Context<Self>) {
        self.text.update(cx, |state, cx| {
            let chosen = state.selected_range();
            let text = state.value();
            let length = mark.len();
            let marked =
                text[..chosen.start].ends_with(mark) && text[chosen.end..].starts_with(mark);
            let words = text[chosen.clone()].to_owned();
            if marked {
                state.set_selected_range(chosen.start - length..chosen.end + length, cx);
                state.replace(words, window, cx);
                state.set_selected_range(chosen.start - length..chosen.end - length, cx);
            } else {
                state.replace(format!("{mark}{words}{mark}"), window, cx);
                state.set_selected_range(chosen.start + length..chosen.end + length, cx);
            }
            state.focus(window, cx);
        });
    }
    fn begin(&mut self, mark: &'static str, window: &mut Window, cx: &mut Context<Self>) {
        self.text.update(cx, |state, cx| {
            let chosen = state.selected_range();
            let text = state.value();
            let from = text[..chosen.start].rfind('\n').map_or(0, |at| at + 1);
            let to = text[chosen.end..]
                .find('\n')
                .map_or(text.len(), |at| chosen.end + at);
            let lines: Vec<_> = text[from..to].split('\n').collect();
            let counted = mark == "1. ";
            let has = |line: &str| match kind_of(line).0 {
                Kind::Heading => mark == "## ",
                Kind::Item(sign) => counted != (sign == "\u{2022}"),
                Kind::Plain => false,
            };
            let all = lines.iter().all(|line| has(line));
            let changed: Vec<_> = lines
                .iter()
                .enumerate()
                .map(|(at, line)| {
                    let words = kind_of(line).1;
                    match (all, counted) {
                        (true, _) => words.to_owned(),
                        (false, true) => format!("{}. {words}", at + 1),
                        (false, false) => format!("{mark}{words}"),
                    }
                })
                .collect();
            let changed = changed.join("\n");
            let end = from + changed.len();
            state.set_selected_range(from..to, cx);
            state.replace(changed, window, cx);
            state.set_selected_range(end..end, cx);
            state.focus(window, cx);
        });
    }
}
impl Render for Writing {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let around = [
            ("format_bold", "ui.bold", "**"),
            ("format_italic", "ui.italic", "_"),
            ("format_underlined", "ui.underline", "++"),
        ];
        let before = [
            ("title", "ui.heading", "## "),
            ("format_list_bulleted", "ui.bullets", "- "),
            ("format_list_numbered", "ui.numbers", "1. "),
        ];
        let around = around.map(|(icon, label, mark)| {
            icon_button(icon, icon, cx.text(label))
                .small()
                .on_click(cx.listener(move |this, _, window, cx| this.wrap(mark, window, cx)))
                .named(format!("{icon} {}", self.name))
        });
        let before = before.map(|(icon, label, mark)| {
            icon_button(icon, icon, cx.text(label))
                .small()
                .on_click(cx.listener(move |this, _, window, cx| this.begin(mark, window, cx)))
        });
        column()
            .gap(px(4.))
            .when(!self.disabled, |field| {
                field.child(row().gap(px(2.)).children(around).children(before))
            })
            .child(
                div()
                    .relative()
                    .child(
                        Textarea::new(&self.text)
                            .off(self.disabled, cx)
                            .when(self.disabled, |field| {
                                field.bg(cx.paint().surface_container)
                            }),
                    )
                    .named(self.name.to_string()),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_as_the_page_reads_them() {
        let line = read("a **b _c_** d");
        assert_eq!(line.text, "a b c d");
        let bold = Marks {
            bold: true,
            ..Default::default()
        };
        let both = Marks {
            italic: true,
            ..bold
        };
        assert_eq!(line.marked, [(2..4, bold), (4..5, both)]);
        // A name with underscores is a name, and a mark that never closes is itself.
        assert_eq!(read("file_name_here").text, "file_name_here");
        assert_eq!(read("2 ** 3 \\*").text, "2 ** 3 *");
        assert_eq!(read("## Title").kind, Kind::Heading);
        assert_eq!(read("12. x").kind, Kind::Item("12.".into()));
        assert_eq!(unformatted("- one\n- **two**"), "one two");
    }
}
