//! Draws a body. Its colors are the sender's as long as they can be read on the client's own ground.

use super::{Align, Block, Body, Cell, Picture, Source, Style, Text};
use gpui::{
    App, Div, FontStyle, FontWeight, HighlightStyle, Hsla, Rgba, SharedString, StrikethroughStyle,
    UnderlineStyle, Window, div, prelude::*, px, relative,
};
use gpui_component::ActiveTheme;
use ows_ui::{
    Named, Paints, Route, Words, Workspace, open, open_link,
    parts::{column, row, symbol},
    picture::picture,
    prose::Prose,
};
use std::{collections::HashMap, ops::Range, rc::Rc};

/// How many blocks are drawn before the reader asks for the whole.
const FIRST: usize = 400;

/// The pictures that are here, as `data:` addresses. What is asked for and not here yet is not in the maps.
#[derive(Clone, Default)]
pub struct Pictures {
    pub carried: HashMap<String, SharedString>,
    pub remote: HashMap<i64, SharedString>,
}

pub type Over = Rc<dyn Fn(Option<&SharedString>, &mut Window, &mut App)>;
pub type Turn = Rc<dyn Fn(&mut Window, &mut App)>;

/// What is drawn of a body, and what is told to who shows it.
pub struct Shown<'a> {
    /// Tells one message's text from another's.
    pub id: &'a str,
    pub pictures: &'a Pictures,
    /// Whether the message that is answered is shown under the answer, and what turns that.
    pub quoted: bool,
    pub turn_quoted: Turn,
    /// Whether a very long message is shown to its end.
    pub whole: bool,
    pub show_whole: Turn,
    /// Told of the link the mouse is over.
    pub over: Over,
}

/// The address a picture is drawn from: the kinds browsers show in a mail, and never drawings that can hold scripts.
pub fn address(kind: &str, content: &str) -> Option<SharedString> {
    let kind = kind.to_lowercase();
    let known = [
        "image/png",
        "image/gif",
        "image/jpeg",
        "image/jpg",
        "image/webp",
        "image/bmp",
    ];
    known
        .contains(&kind.as_str())
        .then(|| format!("data:{kind};base64,{content}").into())
}

/// Whether a link leads to a place of the client.
pub fn leads_here(link: &str, cx: &App) -> bool {
    let mail = link.get(..7);
    mail.is_some_and(|scheme| scheme.eq_ignore_ascii_case("mailto:"))
        || Route::parse(link, &Workspace::of(cx).api.address().to_string()).is_some()
}

/// Opens what a mail links to: an address is written to here, and all else goes to the workspace or the browser.
pub fn follow(link: &str, window: &mut Window, cx: &mut App) {
    match link.get(..7) {
        Some(scheme) if scheme.eq_ignore_ascii_case("mailto:") => {
            let address = link[7..].split('?').next().unwrap_or_default();
            open(
                Route::of(["mail"]).with("composeTo", decoded(address)),
                window,
                cx,
            );
        }
        _ => open_link(link, window, cx),
    }
}
/// An address as it reads, without the codes a link writes some letters with.
fn decoded(address: &str) -> String {
    let bytes = address.as_bytes();
    let mut out = vec![];
    let mut at = 0;
    while at < bytes.len() {
        let code = address.get(at + 1..at + 3).filter(|_| bytes[at] == b'%');
        match code.and_then(|code| u8::from_str_radix(code, 16).ok()) {
            Some(byte) => {
                out.push(byte);
                at += 3;
            }
            None => {
                out.push(bytes[at]);
                at += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

pub fn body(body: &Body, shown: &Shown, window: &mut Window, cx: &mut App) -> Div {
    let quoted_from = body.quoted_from();
    let mut end = body.blocks.len();
    if let Some(from) = quoted_from.filter(|_| !shown.quoted) {
        end = from;
    }
    let cut = end > FIRST && !shown.whole;
    if cut {
        end = FIRST;
    }
    let mut out = blocks(&body.blocks[..end], shown, "", window, cx);
    if cut {
        let show = shown.show_whole.clone();
        out = out.child(
            div().mt(px(12.)).child(
                gpui_component::button::Button::new(format!("whole {}", shown.id))
                    .label(cx.text("mail.body.whole"))
                    .named("body-whole")
                    .on_click(move |_, window, cx| show(window, cx)),
            ),
        );
    }
    if quoted_from.is_some() {
        let turn = shown.turn_quoted.clone();
        let label = cx.text(if shown.quoted {
            "mail.body.hideQuoted"
        } else {
            "mail.body.showQuoted"
        });
        out = out.child(
            div().mt(px(8.)).flex().child(
                ows_ui::parts::icon_button(format!("quoted {}", shown.id), "more_horiz", label)
                    .named(format!("quoted {}", shown.id))
                    .on_click(move |_, window, cx| turn(window, cx)),
            ),
        );
    }
    out
}

fn blocks(all: &[Block], shown: &Shown, path: &str, window: &mut Window, cx: &mut App) -> Div {
    let paint = cx.paint();
    let mut out = column().min_w_0().w_full();
    let mut apart = false;
    for (at, block) in all.iter().enumerate() {
        let id = format!("{path}.{at}");
        let (space, next, drawn) = match block {
            Block::Text(text) => {
                let space = if text.heading.is_some() { 16. } else { 12. };
                let apart = text.apart || text.heading.is_some();
                (apart.then_some(space), apart, line(text, shown, &id, cx))
            }
            Block::List { first, items } => {
                let list = items
                    .iter()
                    .enumerate()
                    .fold(column(), |list, (number, item)| {
                        let sign = match first {
                            Some(first) => format!("{}.", first + number as i64),
                            None => "\u{2022}".to_owned(),
                        };
                        let inner = blocks(item, shown, &format!("{id}.{number}"), window, cx);
                        list.child(
                            row()
                                .items_start()
                                .gap(px(8.))
                                .child(
                                    div()
                                        .min_w(px(24.))
                                        .flex_none()
                                        .text_right()
                                        .line_height(px(21.))
                                        .child(sign),
                                )
                                .child(div().flex_1().min_w_0().child(inner)),
                        )
                    });
                (Some(8.), true, list.gap(px(3.)))
            }
            Block::Quote { blocks: inner, .. } => {
                let inner = blocks(inner, shown, &id, window, cx);
                let quote = div()
                    .min_w_0()
                    .pl(px(12.))
                    .border_l_2()
                    .border_color(paint.outline_variant)
                    .text_color(paint.on_surface_variant)
                    .child(inner);
                (Some(8.), true, quote)
            }
            Block::Code(code) => {
                let mono = cx.theme().mono_font_family.clone();
                let all = 0..code.len();
                let prose = Prose::new(name(shown, &id), code.clone()).fonts(vec![(all, mono)]);
                let code = div()
                    .min_w_0()
                    .px(px(12.))
                    .py(px(8.))
                    .rounded(px(8.))
                    .bg(paint.surface_container)
                    .text_size(px(13.))
                    .line_height(px(20.))
                    .child(prose);
                (Some(8.), true, code)
            }
            Block::Table(rows) => (Some(12.), true, table(rows, shown, &id, cx)),
            Block::Pictures(pictures) => {
                let drawn = pictures
                    .iter()
                    .enumerate()
                    .map(|(number, one)| {
                        self::pictured(one, shown, format!("{id}.{number}"), window, cx)
                    })
                    .collect::<Vec<_>>();
                let all = row().flex_wrap().items_end().gap(px(8.)).children(drawn);
                (Some(6.), true, all)
            }
            Block::Rule => {
                let rule = div().h(px(1.)).w_full().bg(paint.outline_variant);
                (Some(12.), true, rule)
            }
        };
        // Two neighbors keep the larger distance either of them asks for.
        let gap = space.unwrap_or(if apart { 12. } else { 0. });
        out = out.child(drawn.mt(px(if at == 0 { 0. } else { gap })));
        apart = next;
    }
    out
}

fn name(shown: &Shown, id: &str) -> SharedString {
    format!("{} {id}", shown.id).into()
}

fn line(text: &Text, shown: &Shown, id: &str, cx: &App) -> Div {
    let size = match text.heading {
        Some(1) => 24.,
        Some(2) => 20.,
        Some(3) => 17.,
        Some(_) => 15.,
        None => 14. * scale(text),
    };
    let line = div()
        .min_w_0()
        .min_h(px(21.))
        .text_size(px(size))
        .line_height(px((size * 1.5).round()))
        .map(|line| match text.align {
            Align::Start => line,
            Align::Center => line.text_center(),
            Align::End => line.text_right(),
        })
        .when(text.heading.is_some(), |line| {
            line.font_weight(FontWeight::BOLD)
        });
    if text.words().is_empty() {
        return line;
    }
    let mut whole = String::new();
    let (mut styles, mut links, mut fonts) = (vec![], vec![], vec![]);
    for run in &text.runs {
        let place = whole.len()..whole.len() + run.text.len();
        whole.push_str(&run.text);
        styles.push((place.clone(), dressed(&run.style, cx)));
        if run.style.code {
            fonts.push((place.clone(), cx.theme().mono_font_family.clone()));
        }
        if let Some(link) = &run.style.link {
            join(&mut links, place, link);
        }
    }
    let over = shown.over.clone();
    line.child(
        Prose::new(name(shown, id), whole)
            .styles(styles)
            .fonts(fonts)
            .links(links)
            .on_open(|link, window, cx| follow(link, window, cx))
            .on_over(move |link, window, cx| over(link, window, cx)),
    )
}
/// A link whose words look different is still one link.
fn join(links: &mut Vec<(Range<usize>, SharedString)>, place: Range<usize>, link: &str) {
    match links.last_mut() {
        Some((last, to)) if last.end == place.start && to.as_ref() == link => last.end = place.end,
        _ => links.push((place, link.to_owned().into())),
    }
}

/// One line has one size: the one most of its letters are in.
fn scale(text: &Text) -> f32 {
    let mut sizes: Vec<(f32, usize)> = vec![];
    for run in &text.runs {
        let size = run.style.scale.unwrap_or(1.);
        match sizes.iter_mut().find(|(known, _)| *known == size) {
            Some((_, letters)) => *letters += run.text.len(),
            None => sizes.push((size, run.text.len())),
        }
    }
    let most = sizes.iter().max_by_key(|(_, letters)| *letters);
    most.map_or(1., |(size, _)| *size)
}

pub fn dressed(style: &Style, cx: &App) -> HighlightStyle {
    let paint = cx.paint();
    let thin = |on: bool| {
        on.then(|| UnderlineStyle {
            thickness: px(1.),
            ..Default::default()
        })
    };
    let ground = style.ground.map(solid);
    let on = ground.unwrap_or(paint.surface);
    let color = match (style.color, ground, &style.link) {
        // Black, white and the grays between are the sender's ordinary ink: here that is the client's own.
        (Some(color), None, _) if is_gray(color) => None,
        (Some(color), _, _) => Some(legible(solid(color), on)),
        (None, _, Some(_)) => Some(legible(paint.primary, on)),
        (None, Some(_), None) => Some(legible(paint.on_surface, on)),
        (None, None, None) => None,
    };
    HighlightStyle {
        color: color.or(style.link.as_ref().map(|_| paint.primary)),
        background_color: ground,
        font_weight: style.bold.then_some(FontWeight::BOLD),
        font_style: style.italic.then_some(FontStyle::Italic),
        underline: thin(style.underline || style.link.is_some()),
        strikethrough: style.strike.then(|| StrikethroughStyle {
            thickness: px(1.),
            ..Default::default()
        }),
        ..Default::default()
    }
}

pub fn solid(color: u32) -> Hsla {
    gpui::rgb(color).into()
}
fn is_gray(color: u32) -> bool {
    let channels = [color >> 16 & 0xff, color >> 8 & 0xff, color & 0xff];
    let (most, least) = (channels.iter().max(), channels.iter().min());
    most.zip(least)
        .is_some_and(|(most, least)| most - least < 24)
}

fn brightness(color: Hsla) -> f32 {
    let color: Rgba = color.into();
    let part = |channel: f32| {
        if channel <= 0.04 {
            channel / 12.92
        } else {
            ((channel + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * part(color.r) + 0.7152 * part(color.g) + 0.0722 * part(color.b)
}
pub fn contrast(one: Hsla, other: Hsla) -> f32 {
    let (one, other) = (brightness(one), brightness(other));
    (one.max(other) + 0.05) / (one.min(other) + 0.05)
}
/// The color itself where it can be read on the ground, or the same hue as much lighter or darker as it takes.
pub fn legible(color: Hsla, ground: Hsla) -> Hsla {
    let step = if brightness(ground) > 0.18 {
        -0.04
    } else {
        0.04
    };
    let mut out = color;
    while contrast(out, ground) < 4.5 {
        out.l += step;
        if !(0. ..=1.).contains(&out.l) {
            out.l = out.l.clamp(0., 1.);
            break;
        }
    }
    out
}

fn table(rows: &[Vec<Cell>], shown: &Shown, id: &str, cx: &App) -> Div {
    let paint = cx.paint();
    let columns = rows
        .first()
        .map_or(0, |row| row.iter().map(|cell| cell.span).sum());
    let mut widths = vec![56_f32; columns];
    for row in rows {
        let mut at = 0;
        for cell in row {
            if cell.span == 1 {
                widths[at] = widths[at].max(wide(cell));
            }
            at += cell.span;
        }
    }
    let all: f32 = widths.iter().sum();
    let count = rows.len();
    let drawn = rows.iter().enumerate().map(|(number, cells)| {
        let mut at = 0;
        let cells = cells.iter().enumerate().map(|(place, cell)| {
            let width: f32 = widths[at..at + cell.span].iter().sum();
            at += cell.span;
            let ground = cell.ground.map(solid);
            let lines = cell.lines.iter().enumerate().map(|(line_at, text)| {
                line(text, shown, &format!("{id}.{number}.{place}.{line_at}"), cx)
            });
            column()
                .w(relative(width / all))
                .min_w_0()
                .px(px(10.))
                .py(px(6.))
                .when(place > 0, |cell| {
                    cell.border_l_1().border_color(paint.outline_variant)
                })
                .when(cell.head, |cell| cell.bg(paint.surface_container))
                .when_some(ground, |cell, ground| {
                    cell.bg(ground)
                        .text_color(legible(paint.on_surface, ground))
                })
                .children(lines.collect::<Vec<_>>())
        });
        div()
            .flex()
            .flex_row()
            .w_full()
            .when(number + 1 < count, |row| {
                row.border_b_1().border_color(paint.outline_variant)
            })
            .children(cells.collect::<Vec<_>>())
    });
    column()
        .w_full()
        .max_w(px(all))
        .border_1()
        .border_color(paint.outline_variant)
        .rounded(px(6.))
        .overflow_hidden()
        .children(drawn.collect::<Vec<_>>())
}
/// About how wide a cell's longest line is.
fn wide(cell: &Cell) -> f32 {
    let lines = cell.lines.iter().map(|text| {
        let letters = text.words();
        letters
            .chars()
            .map(|letter| if letter > '\u{2e80}' { 14.5 } else { 7.8 })
            .sum::<f32>()
    });
    // Bold letters are wider.
    let bold = if cell.head { 1.12 } else { 1. };
    (lines.fold(0., f32::max) * bold + 26.).clamp(56., 420.)
}

fn pictured(
    one: &Picture,
    shown: &Shown,
    id: String,
    window: &mut Window,
    cx: &mut App,
) -> gpui::AnyElement {
    let paint = cx.paint();
    let here = match &one.source {
        Source::Carried(cid) => shown.pictures.carried.get(cid).cloned(),
        Source::Remote(at) => shown.pictures.remote.get(at).cloned(),
        Source::Data(data) => {
            let known = data[5..].split_once(";base64,");
            known.and_then(|(kind, content)| address(kind, content))
        }
    };
    let id = name(shown, &id);
    let drawn = here.and_then(|address| picture(&address, window, cx));
    let there = drawn.is_some();
    let frame = div()
        .id(id.clone())
        .relative()
        .max_w_full()
        .map(|frame| match drawn {
            Some(drawn) => frame.child(
                drawn
                    .max_w_full()
                    .rounded(px(4.))
                    .when_some(one.width, |drawn, width| drawn.w(px(width)))
                    .when(one.width.is_none(), |drawn| {
                        drawn.when_some(one.height, |drawn, height| drawn.h(px(height)))
                    }),
            ),
            None => frame.child(
                row()
                    .gap(px(8.))
                    .justify_center()
                    .w(px(one.width.unwrap_or(220.).clamp(40., 480.)))
                    .h(px(one.height.unwrap_or(90.).clamp(36., 220.)))
                    .max_w_full()
                    .px(px(8.))
                    .border_1()
                    .border_dashed()
                    .border_color(paint.outline)
                    .rounded(px(4.))
                    .text_size(px(12.))
                    .text_color(paint.on_surface_variant)
                    .child(symbol("image").size(px(18.)))
                    .child(div().min_w_0().truncate().child(one.label.clone())),
            ),
        })
        .named(if there {
            format!("picture {id}")
        } else {
            format!("held {id}")
        });
    match one.link.clone() {
        None => frame.into_any_element(),
        Some(link) => {
            let over = shown.over.clone();
            let to = SharedString::from(link.clone());
            frame
                .cursor_pointer()
                .on_hover(move |on, window, cx| over(on.then_some(&to), window, cx))
                .on_click(move |_, window, cx| follow(&link, window, cx))
                .into_any_element()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colors_can_be_read_on_every_ground() {
        let (paper, night) = (solid(0xff_ff_ff), solid(0x1a_1d_21));
        for color in [
            0xff_ff_00, 0x00_00_80, 0xff_00_00, 0x90_ee_90, 0xff_ff_ff, 0,
        ] {
            for ground in [paper, night, solid(0xff_ff_00)] {
                let read = contrast(legible(solid(color), ground), ground);
                assert!(read >= 4.4, "{color:x} on {ground:?} is {read}");
            }
        }
        // What can be read already is left as it is.
        assert_eq!(legible(solid(0x00_00_80), paper), solid(0x00_00_80));
    }

    #[test]
    fn an_address_is_written_as_it_reads() {
        assert_eq!(decoded("ada%2Bnews@example.com"), "ada+news@example.com");
        assert_eq!(decoded("%e6%9d%8e@example.com"), "\u{674e}@example.com");
        assert_eq!(decoded("100%"), "100%");
    }

    #[test]
    fn only_pictures_are_drawn() {
        assert!(address("image/PNG", "AAAA").is_some());
        assert!(address("image/svg+xml", "AAAA").is_none());
        assert!(address("text/html", "AAAA").is_none());
    }
}
