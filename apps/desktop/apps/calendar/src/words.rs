//! Writing a description with marks, and drawing one.

use crate::marks::{addresses, has_marks, is_link, plain, read, write};
use gpui::{
    AppContext, Context, Div, Entity, FontStyle, FontWeight, HighlightStyle, InteractiveText,
    Render, SharedString, StyledText, UnderlineStyle, Window, div, prelude::*, px,
};
use gpui_component::{
    Sizable,
    button::Button,
    input::{Input, InputState, Textarea, TextareaState},
    menu::{DropdownMenu, PopupMenuItem},
};
use ows_api::calendar::event_create::DescriptionLine as Line;
use ows_ui::{
    Named, Paints, Words as _, open_link,
    parts::{Ask, column, icon_button, row, symbol},
};

pub struct Words {
    text: Entity<TextareaState>,
    /// Who may be named with `@`: their name and their id.
    people: Vec<(String, String)>,
    before: String,
}

impl Words {
    pub fn new(lines: &[Line], text: &str, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let before = if has_marks(lines) {
            write(lines)
        } else {
            text.to_owned()
        };
        // Someone who is named in it already stays named.
        let named = lines.iter().flat_map(|line| &line.runs).filter_map(|run| {
            let name = run.text.strip_prefix('@')?;
            Some((name.to_owned(), run.person.clone()?))
        });
        let people = named.collect();
        let hint = cx.text("calendar.addDescription");
        let value = before.clone();
        let text = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(2, 10)
                .placeholder(hint)
                .default_value(value)
        });
        Self {
            text,
            people,
            before,
        }
    }
    /// Who is invited, and may be named.
    pub fn name(&mut self, people: impl IntoIterator<Item = (String, String)>) {
        for one in people {
            if !self.people.contains(&one) {
                self.people.push(one);
            }
        }
    }
    pub fn changed(&self, cx: &gpui::App) -> bool {
        *self.text.read(cx).value() != *self.before
    }
    pub fn plain(&self, cx: &gpui::App) -> String {
        plain(&self.lines(cx))
    }
    pub fn lines(&self, cx: &gpui::App) -> Vec<Line> {
        read(self.text.read(cx).value().trim_end(), &self.people)
    }

    /// Puts signs around what is selected, or where the cursor is.
    fn mark(&mut self, before: &str, after: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.text.update(cx, |text, cx| {
            let chosen = text.selected_value();
            let start = text.selected_range().start;
            text.replace(format!("{before}{chosen}{after}"), window, cx);
            let from = start + before.len();
            text.set_selected_range(from..from + chosen.len(), cx);
            text.focus(window, cx);
        });
    }
    /// Makes the lines that are selected a list, or lines again.
    fn list(&mut self, numbered: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.text.update(cx, |field, cx| {
            let text = field.value().to_string();
            let chosen = field.selected_range();
            let start = text[..chosen.start].rfind('\n').map_or(0, |at| at + 1);
            let end = text[chosen.end..]
                .find('\n')
                .map_or(text.len(), |at| chosen.end + at);
            let lines: Vec<_> = text[start..end].split('\n').collect();
            let plain = |line: &str| {
                let rest = line.strip_prefix("- ").or_else(|| {
                    let (number, rest) = line.split_once(". ")?;
                    number
                        .bytes()
                        .all(|byte| byte.is_ascii_digit())
                        .then_some(rest)
                });
                rest.map(str::to_owned)
            };
            let whole = lines.iter().all(|line| plain(line).is_some());
            let lines: Vec<_> = lines
                .iter()
                .enumerate()
                .map(|(at, line)| {
                    let words = plain(line).unwrap_or_else(|| (*line).to_owned());
                    match (whole, numbered) {
                        (true, _) => words,
                        (false, true) => format!("{}. {words}", at + 1),
                        (false, false) => format!("- {words}"),
                    }
                })
                .collect();
            field.set_selected_range(start..end, cx);
            field.replace(lines.join("\n"), window, cx);
            field.focus(window, cx);
        });
    }

    fn ask_link(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let chosen = self.text.read(cx).selected_value();
        let (say_text, say_address) = (
            cx.text("calendar.schedule.linkText"),
            cx.text("calendar.schedule.address"),
        );
        let label = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(say_text)
                .default_value(chosen)
        });
        let address = cx.new(|cx| InputState::new(window, cx).placeholder(say_address));
        let (shown_label, shown_address) = (label.clone(), address.clone());
        let this = cx.entity();
        let ask = Ask::new(
            cx.text("calendar.schedule.link"),
            cx.text("calendar.schedule.apply"),
        );
        ask.width(420.).open(
            move |_, _| {
                column()
                    .gap(px(10.))
                    .child(Input::new(&shown_label))
                    .child(
                        div()
                            .relative()
                            .child(Input::new(&shown_address))
                            .named("link-address"),
                    )
                    .into_any_element()
            },
            move |window, cx| {
                let address = address.read(cx).value().trim().to_owned();
                if !is_link(&address) {
                    return false;
                }
                let label = label.read(cx).value().trim().to_owned();
                let label = if label.is_empty() {
                    address.clone()
                } else {
                    label
                };
                this.update(cx, |this, cx| {
                    this.text.update(cx, |text, cx| {
                        text.replace(format!("[{label}]({address})"), window, cx);
                    });
                });
                true
            },
            window,
            cx,
        );
    }
}

impl Render for Words {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let sign = |name: &'static str, icon: &str, id: &str, sign: &'static str| {
            icon_button(name, icon, cx.text(id))
                .xsmall()
                .on_click(cx.listener(move |this, _, window, cx| this.mark(sign, sign, window, cx)))
                .named(name)
        };
        let people = (!self.people.is_empty()).then(|| {
            let (this, people) = (cx.entity(), self.people.clone());
            div().relative().named("mention").child(
                icon_button(
                    "mention",
                    "alternate_email",
                    cx.text("calendar.mentionGuest"),
                )
                .xsmall()
                .dropdown_menu(move |menu, _, _| {
                    people.iter().fold(menu, |menu, (name, _)| {
                        let (this, name) = (this.clone(), name.clone());
                        menu.item(PopupMenuItem::new(name.clone()).on_click(
                            move |_, window, cx| {
                                this.update(cx, |this, cx| {
                                    this.mark(&format!("@{name} "), "", window, cx);
                                });
                            },
                        ))
                    })
                }),
            )
        });
        column()
            .gap(px(4.))
            .child(
                row()
                    .gap(px(2.))
                    .text_color(paint.on_surface_variant)
                    .child(sign("bold", "format_bold", "calendar.schedule.bold", "**"))
                    .child(sign(
                        "italic",
                        "format_italic",
                        "calendar.schedule.italic",
                        "_",
                    ))
                    .child(sign(
                        "underline",
                        "format_underlined",
                        "calendar.schedule.underline",
                        "__",
                    ))
                    .child(
                        icon_button(
                            "numbers",
                            "format_list_numbered",
                            cx.text("calendar.schedule.numbered"),
                        )
                        .xsmall()
                        .on_click(cx.listener(|this, _, window, cx| this.list(true, window, cx)))
                        .named("numbers"),
                    )
                    .child(
                        icon_button(
                            "bullets",
                            "format_list_bulleted",
                            cx.text("calendar.schedule.bullets"),
                        )
                        .xsmall()
                        .on_click(cx.listener(|this, _, window, cx| this.list(false, window, cx)))
                        .named("bullets"),
                    )
                    .child(
                        icon_button("link", "link", cx.text("calendar.schedule.link"))
                            .xsmall()
                            .on_click(cx.listener(|this, _, window, cx| this.ask_link(window, cx)))
                            .named("link"),
                    )
                    .children(people),
            )
            .child(
                div()
                    .relative()
                    .child(Textarea::new(&self.text))
                    .named("description"),
            )
    }
}

/// Draws a description. A link opens where it leads.
pub fn draw(name: &'static str, lines: &[Line], cx: &gpui::App) -> Div {
    let paint = cx.paint();
    let mut number = 0;
    let lines: Vec<_> = lines
        .iter()
        .enumerate()
        .map(|(at, line)| {
            let sign = match line.list.as_deref() {
                Some("ordered") => {
                    number += 1;
                    Some(SharedString::from(format!("{number}.")))
                }
                other => {
                    number = 0;
                    other.map(|_| "\u{2022}".into())
                }
            };
            let mut text = String::new();
            let (mut marks, mut ranges, mut links) = (vec![], vec![], vec![]);
            let pieces = line.runs.iter().flat_map(|run| {
                let cut = match run.href {
                    Some(_) => vec![(run.text.as_str(), false)],
                    None => addresses(&run.text),
                };
                cut.into_iter().map(move |piece| (run, piece))
            });
            for (run, (piece, is_address)) in pieces {
                let range = text.len()..text.len() + piece.len();
                text.push_str(piece);
                let typed = is_address.then(|| piece.to_owned());
                let link = run.href.clone().or(typed);
                let link = link.filter(|address| is_link(address));
                let colored = link.is_some() || run.person.is_some();
                marks.push((
                    range.clone(),
                    HighlightStyle {
                        color: colored.then_some(paint.primary),
                        font_weight: (run.bold == Some(true)).then_some(FontWeight::BOLD),
                        font_style: (run.italic == Some(true)).then_some(FontStyle::Italic),
                        underline: (run.underline == Some(true) || link.is_some()).then_some(
                            UnderlineStyle {
                                thickness: px(1.),
                                ..Default::default()
                            },
                        ),
                        ..Default::default()
                    },
                ));
                if let Some(address) = link {
                    ranges.push(range);
                    links.push(address);
                }
            }
            if text.is_empty() {
                text.push(' ');
            }
            let text =
                InteractiveText::new((name, at), StyledText::new(text).with_highlights(marks))
                    .on_click(ranges, move |at, window, cx| {
                        open_link(&links[at], window, cx)
                    });
            row()
                .items_start()
                .gap(px(6.))
                .children(sign.map(|sign| div().w(px(16.)).flex_none().child(sign)))
                .child(div().flex_1().min_w_0().child(text))
        })
        .collect();
    column().gap(px(2.)).children(lines)
}

/// A small button with an icon and words, for what a form offers.
pub fn offer(name: &'static str, icon: &str, label: impl Into<SharedString>) -> Button {
    Button::new(name)
        .outline()
        .small()
        .icon(symbol(icon).size(px(16.)))
        .label(label)
}
