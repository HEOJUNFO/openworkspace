//! The bar under the field: how words look, what lines are, colors, links and small pictures.

use super::{BAR, Editor, Menu};
use crate::{
    body::{Align, draw},
    compose::rich::{self, Kind, Look},
};
use gpui::{
    AnyElement, App, AppContext, Context, Div, Entity, IntoElement, SharedString, Window, div,
    prelude::*, px,
};
use gpui_component::{
    Disableable, Selectable, Sizable,
    button::{Button, ButtonVariants},
    input::{Input, InputState},
    menu::DropdownMenu,
    popover::Popover,
};
use ows_ui::{
    Named, Paints, Words, Workspace,
    parts::{Ask, column, field, icon_button, menu_item, row},
};

/// The colors the page offers for words, and for what is behind them.
const INKS: [u32; 24] = [
    0x000000, 0x434343, 0x666666, 0x999999, 0xb7b7b7, 0xcccccc, 0xd9d9d9, 0xffffff, 0x980000,
    0xff0000, 0xff9900, 0xf1c232, 0x38761d, 0x134f5c, 0x1155cc, 0x674ea7, 0xcc0000, 0xe69138,
    0x6aa84f, 0x45818e, 0x3c78d8, 0x8e7cc3, 0xa64d79, 0x0b57d0,
];

const GROUNDS: [u32; 16] = [
    0xffffff, 0xf3f3f3, 0xfce5cd, 0xfff2cc, 0xd9ead3, 0xd0e0e3, 0xcfe2f3, 0xd9d2e9, 0xf4cccc,
    0xf9cb9c, 0xffe599, 0xb6d7a8, 0xa2c4c9, 0x9fc5e8, 0xb4a7d6, 0xead1dc,
];

/// The sizes of the page, by how much larger than ordinary text they are.
const SIZES: [(&str, Option<f32>); 4] = [
    ("small", Some(0.75)),
    ("normal", None),
    ("large", Some(1.5)),
    ("huge", Some(2.)),
];

const EMOJI: [&str; 32] = [
    "\u{1f600}",
    "\u{1f60a}",
    "\u{1f604}",
    "\u{1f609}",
    "\u{1f60d}",
    "\u{1f914}",
    "\u{1f605}",
    "\u{1f64f}",
    "\u{1f44d}",
    "\u{1f44e}",
    "\u{1f44f}",
    "\u{1f64c}",
    "\u{1f91d}",
    "\u{1f4aa}",
    "\u{1f389}",
    "\u{1f973}",
    "\u{2728}",
    "\u{1f525}",
    "\u{2764}\u{fe0f}",
    "\u{2b50}",
    "\u{2705}",
    "\u{274c}",
    "\u{26a0}\u{fe0f}",
    "\u{1f4a1}",
    "\u{1f4cc}",
    "\u{1f4ce}",
    "\u{1f4c5}",
    "\u{1f4dd}",
    "\u{1f680}",
    "\u{1f3af}",
    "\u{1f4c8}",
    "\u{1f4ac}",
];

/// An address a link may lead to: a web page, or somebody's mail. One without a scheme is a web page or an address.
pub fn safe_link(typed: &str) -> Option<String> {
    let typed = typed.trim();
    if typed.is_empty() || typed.contains([' ', '\n', '<', '>', '"']) {
        return None;
    }
    let lower = typed.to_lowercase();
    if lower.starts_with("https://") || lower.starts_with("http://") {
        let host = typed.split("//").nth(1).unwrap_or_default();
        return (!host.is_empty() && !host.starts_with('/')).then(|| typed.to_owned());
    }
    if let Some(address) = lower.strip_prefix("mailto:") {
        return crate::told::is_address(address).then(|| typed.to_owned());
    }
    if crate::told::is_address(typed) {
        return Some(format!("mailto:{typed}"));
    }
    let host = typed.split(['/', '?', '#']).next().unwrap_or_default();
    let plain = host.contains('.') && !host.contains(':') && !host.ends_with('.');
    plain.then(|| format!("https://{typed}"))
}

impl Editor {
    pub(super) fn ask_link(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let chosen = self.chosen(cx);
        let words = self.rich.text[chosen.clone()].to_owned();
        let known = self.rich.look_at(chosen.end).link.unwrap_or_default();
        let text = cx.new(|cx| InputState::new(window, cx).default_value(words));
        let hint = cx.text("mail.compose.linkPlaceholder");
        let link = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(known)
                .placeholder(hint)
        });
        link.update(cx, |link, cx| link.focus(window, cx));
        let problem = cx.new(|_| false);
        let (shown, wrong, view) = ((text.clone(), link.clone()), problem.clone(), cx.entity());
        Ask::new(
            cx.text("mail.compose.insertLink"),
            cx.text("mail.compose.linkApply"),
        )
        .open(
            move |_, cx| {
                let (text, link) = (Input::new(&shown.0), Input::new(&shown.1));
                let bad = *wrong.read(cx);
                column()
                    .gap(px(12.))
                    .child(field(
                        cx.text("mail.compose.linkText"),
                        row().relative().child(text).named("link-text"),
                        cx,
                    ))
                    .child(field(
                        cx.text("mail.compose.linkUrl"),
                        row().relative().child(link).named("link-address"),
                        cx,
                    ))
                    .children(bad.then(|| {
                        div()
                            .text_color(cx.paint().error)
                            .child(cx.text("mail.compose.linkInvalid"))
                            .named("link-invalid")
                    }))
                    .into_any_element()
            },
            move |window, cx| {
                let Some(address) = safe_link(&link.read(cx).value()) else {
                    problem.update(cx, |problem, cx| {
                        *problem = true;
                        cx.notify();
                    });
                    return false;
                };
                let words = text.read(cx).value().trim().to_owned();
                let words = if words.is_empty() {
                    link.read(cx).value().trim().to_owned()
                } else {
                    words
                };
                view.update(cx, |this, cx| {
                    let chosen = chosen.clone();
                    this.change(window, cx, |rich, _| {
                        let look = Look {
                            link: Some(address),
                            ..rich.look_at(chosen.start)
                        };
                        let end = chosen.start + words.len();
                        rich.replace(chosen, &words, look);
                        end..end
                    });
                });
                true
            },
            window,
            cx,
        );
    }

    pub(super) fn turn_bar(&mut self, cx: &mut Context<Self>) {
        self.bar = !self.bar;
        Workspace::of(cx).store.choose(BAR, &self.bar);
        cx.notify();
    }

    /// The button that opens the bar, and what is put in beside it.
    pub fn draw_tools(&mut self, formats: bool, cx: &mut Context<Self>) -> AnyElement {
        let bar = icon_button(
            "formatting",
            "text_format",
            cx.text("mail.compose.formatting"),
        )
        .selected(self.bar)
        .on_click(cx.listener(|this, _, _, cx| this.turn_bar(cx)))
        .named("formatting");
        let link = icon_button("insert-link", "link", cx.text("mail.compose.insertLink"))
            .on_click(cx.listener(|this, _, window, cx| this.ask_link(window, cx)))
            .named("insert-link");
        // Each of many gets plain text.
        let rich = [bar, link].into_iter().filter(|_| formats);
        row()
            .gap(px(2.))
            .children(rich)
            .child(self.draw_emoji(cx))
            .into_any_element()
    }

    fn popover(
        &self,
        name: &'static str,
        icon: &str,
        text: &str,
        menu: Menu,
        cx: &mut Context<Self>,
        content: impl Fn(&Entity<Self>, &mut App) -> Div + 'static,
    ) -> Div {
        let this = cx.entity();
        let turn = cx.listener(move |this: &mut Self, open: &bool, _, cx| {
            this.menu = open.then_some(menu);
            cx.notify();
        });
        div().relative().named(name).child(
            Popover::new(name)
                .anchor(gpui::Anchor::BottomLeft)
                .open(self.menu == Some(menu))
                .on_open_change(turn)
                .trigger(icon_button(
                    SharedString::from(format!("{name} button")),
                    icon,
                    cx.text(text),
                ))
                .content(move |_, _, cx| content(&this, cx)),
        )
    }

    fn draw_emoji(&self, cx: &mut Context<Self>) -> Div {
        let text = "mail.compose.insertEmoji";
        self.popover("insert-emoji", "mood", text, Menu::Emoji, cx, |this, _| {
            let glyphs = EMOJI.iter().enumerate().map(|(at, glyph)| {
                let this = this.clone();
                Button::new(("emoji", at))
                    .ghost()
                    .small()
                    .w(px(34.))
                    .child(div().text_size(px(18.)).child(*glyph))
                    .on_click(move |_, window, cx| {
                        this.update(cx, |this, cx| {
                            this.menu = None;
                            this.insert(glyph, window, cx);
                        });
                    })
                    .named(format!("emoji {at}"))
            });
            row()
                .flex_wrap()
                .w(px(290.))
                .children(glyphs.collect::<Vec<_>>())
        })
    }

    fn draw_colors(&self, menu: Menu, cx: &mut Context<Self>) -> Div {
        let (name, icon, text, colors): (_, _, _, &'static [u32]) = match menu {
            Menu::Ink => ("ink", "format_color_text", "mail.compose.textColor", &INKS),
            _ => (
                "ground",
                "format_color_fill",
                "mail.compose.highlightColor",
                &GROUNDS,
            ),
        };
        self.popover(name, icon, text, menu, cx, move |this, cx| {
            let pick = |color: Option<u32>| {
                let this = this.clone();
                move |window: &mut Window, cx: &mut App| {
                    this.update(cx, |this, cx| {
                        this.menu = None;
                        this.dress(window, cx, |look| match menu {
                            Menu::Ink => look.color = color,
                            _ => look.ground = color,
                        });
                    });
                }
            };
            let outline = cx.paint().outline;
            let swatches = colors.iter().map(|color| {
                let choose = pick(Some(*color));
                div()
                    .id(SharedString::from(format!("{color:06x}")))
                    .relative()
                    .size(px(22.))
                    .rounded(px(4.))
                    .border_1()
                    .border_color(outline)
                    .bg(draw::solid(*color))
                    .cursor_pointer()
                    .role(gpui::Role::Button)
                    .aria_label(format!("#{color:06x}"))
                    .on_click(move |_, window, cx| choose(window, cx))
                    .named(format!("{name} {color:06x}"))
            });
            let none = pick(None);
            column()
                .gap(px(8.))
                .child(
                    row()
                        .flex_wrap()
                        .gap(px(4.))
                        .w(px(212.))
                        .children(swatches.collect::<Vec<_>>()),
                )
                .child(
                    Button::new("no-color")
                        .small()
                        .label(cx.text("mail.compose.colorDefault"))
                        .on_click(move |_, window, cx| none(window, cx))
                        .named(format!("{name} none")),
                )
        })
    }

    /// The size of what is chosen, and where its lines stand. The field shows neither: the preview does.
    fn draw_shape(&self, cx: &mut Context<Self>) -> Div {
        let chosen = self.chosen(cx);
        let look = self.rich.look_at(chosen.end);
        let view = cx.entity();
        let sizes = SIZES.map(|(name, scale)| {
            let on = look.scale == scale;
            (
                name,
                cx.text(&format!("mail.compose.size.{name}")),
                on,
                scale,
            )
        });
        let sides = [
            (
                "align-left",
                "format_align_left",
                "mail.compose.alignLeft",
                Align::Start,
            ),
            (
                "align-center",
                "format_align_center",
                "mail.compose.alignCenter",
                Align::Center,
            ),
            (
                "align-right",
                "format_align_right",
                "mail.compose.alignRight",
                Align::End,
            ),
        ];
        let sides = sides.map(|(name, icon, text, align)| {
            (name, icon, cx.text(text), look.align == align, align)
        });
        let button = icon_button("shape", "format_size", cx.text("mail.compose.fontSize"));
        div()
            .relative()
            .named("shape")
            .child(button.dropdown_menu(move |menu, _, _| {
                let mut menu = menu;
                for (name, label, on, scale) in sizes.clone() {
                    let view = view.clone();
                    let entry = menu_item(name, if on { "check" } else { "format_size" }, label);
                    menu = menu.item(entry.on_click(move |_, window, cx| {
                        view.update(cx, |this, cx| {
                            this.dress(window, cx, |look| look.scale = scale);
                        });
                    }));
                }
                menu = menu.separator();
                for (name, icon, label, on, align) in sides.clone() {
                    let view = view.clone();
                    let entry = menu_item(name, if on { "check" } else { icon }, label);
                    menu = menu.item(entry.on_click(move |_, window, cx| {
                        view.update(cx, |this, cx| {
                            this.change(window, cx, |rich, chosen| {
                                for start in rich.lines(&chosen) {
                                    let end = start + rich.line_at(start).len();
                                    rich.set(start..end, |look| look.align = align);
                                }
                                chosen
                            });
                        });
                    }));
                }
                menu
            }))
    }

    /// The bar with everything that formats.
    pub fn draw_bar(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.bar {
            return None;
        }
        type Do = fn(&mut Editor, &mut Window, &mut Context<Editor>);
        let chosen = self.chosen(cx);
        let here = self.rich.lines(&chosen);
        let lines = |kind| {
            here.iter()
                .all(|at| rich::begin(self.rich.line_at(*at)).kind == kind)
        };
        let buttons: [(&'static str, &str, &str, bool, Do); 9] = [
            (
                "bold",
                "format_bold",
                "mail.compose.bold",
                self.looks(|look| look.bold, cx),
                |this, window, cx| this.turn(|look| &mut look.bold, window, cx),
            ),
            (
                "italic",
                "format_italic",
                "mail.compose.italic",
                self.looks(|look| look.italic, cx),
                |this, window, cx| this.turn(|look| &mut look.italic, window, cx),
            ),
            (
                "underline",
                "format_underlined",
                "mail.compose.underline",
                self.looks(|look| look.underline, cx),
                |this, window, cx| this.turn(|look| &mut look.underline, window, cx),
            ),
            (
                "strike",
                "strikethrough_s",
                "mail.compose.strikethrough",
                self.looks(|look| look.strike, cx),
                |this, window, cx| this.turn(|look| &mut look.strike, window, cx),
            ),
            (
                "numbers",
                "format_list_numbered",
                "mail.compose.numberedList",
                lines(Kind::Number),
                |this, window, cx| this.turn_lines(Kind::Number, window, cx),
            ),
            (
                "bullets",
                "format_list_bulleted",
                "mail.compose.bulletedList",
                lines(Kind::Bullet),
                |this, window, cx| this.turn_lines(Kind::Bullet, window, cx),
            ),
            (
                "outdent",
                "format_indent_decrease",
                "mail.compose.decreaseIndent",
                false,
                |this, window, cx| this.change(window, cx, |rich, at| rich.indent(at, false)),
            ),
            (
                "indent",
                "format_indent_increase",
                "mail.compose.increaseIndent",
                false,
                |this, window, cx| this.change(window, cx, |rich, at| rich.indent(at, true)),
            ),
            (
                "quote",
                "format_quote",
                "mail.compose.quote",
                lines(Kind::Quote),
                |this, window, cx| this.turn_lines(Kind::Quote, window, cx),
            ),
        ];
        let buttons = buttons.map(|(name, icon, text, on, act)| {
            icon_button(name, icon, cx.text(text))
                .selected(on)
                .on_click(cx.listener(move |this, _, window, cx| act(this, window, cx)))
                .named(name)
        });
        let [bold, italic, underline, strike, rest @ ..] = buttons;
        let undo = icon_button("undo-edit", "undo", cx.text("mail.compose.undo"))
            .disabled(self.past.is_empty())
            .on_click(cx.listener(|this, _, window, cx| this.step(true, window, cx)))
            .named("undo-edit");
        let redo = icon_button("redo-edit", "redo", cx.text("mail.compose.redo"))
            .disabled(self.future.is_empty())
            .on_click(cx.listener(|this, _, window, cx| this.step(false, window, cx)))
            .named("redo-edit");
        let shape = self.draw_shape(cx);
        let clear = icon_button(
            "no-format",
            "format_clear",
            cx.text("mail.compose.removeFormatting"),
        )
        .on_click(cx.listener(|this, _, window, cx| {
            this.dress(window, cx, |look| {
                *look = Look {
                    picture: look.picture,
                    ..Look::default()
                };
            });
        }))
        .named("no-format");
        Some(
            row()
                .relative()
                .flex_wrap()
                .mx(px(12.))
                .p(px(2.))
                .gap(px(1.))
                .rounded(px(8.))
                .bg(cx.paint().surface_container)
                .child(undo)
                .child(redo)
                .children([bold, italic, underline, strike])
                .child(self.draw_colors(Menu::Ink, cx))
                .child(self.draw_colors(Menu::Ground, cx))
                .children(rest)
                .child(shape)
                .child(clear)
                .named("format-bar")
                .into_any_element(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_link_leads_to_a_page_or_a_person() {
        assert_eq!(safe_link("example.com/a").unwrap(), "https://example.com/a");
        assert_eq!(
            safe_link("ada@example.com").unwrap(),
            "mailto:ada@example.com"
        );
        assert_eq!(
            safe_link(" https://a.example ").unwrap(),
            "https://a.example"
        );
        for bad in [
            "javascript:alert(1)",
            "file:///etc/passwd",
            "data:text/html,x",
            "words",
            "a b.c",
            "https://",
        ] {
            assert_eq!(safe_link(bad), None, "{bad}");
        }
    }
}
