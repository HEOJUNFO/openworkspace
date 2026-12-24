//! What a page of facts and choices is drawn with: cards with a heading, lines in them, facts, states, figures, and a
//! secret that is shown once.

use crate::{
    look::Paints,
    parts::{Named, Parts, chip, column, heading, icon_button, quiet, row, symbol, toast},
    workspace::Words,
};
use gpui::{
    AnyElement, App, ClipboardItem, Div, ElementId, FontWeight, IntoElement, ParentElement,
    SharedString, Styled, Window, div, prelude::*, px,
};
use gpui_component::{
    ActiveTheme, WindowExt,
    button::{Button, ButtonVariants},
    chart::BarChart,
    scroll::ScrollableElement,
};
use std::panic::Location;

/// A card: what it is about, a word on it, what can be done with all of it, and its content.
pub fn block(
    title: impl Into<SharedString>,
    lead: Option<SharedString>,
    actions: Parts,
    cx: &App,
) -> Div {
    let paint = cx.paint();
    column()
        .w_full()
        .p(px(16.))
        .gap(px(12.))
        .bg(paint.surface)
        .border_1()
        .border_color(paint.outline_variant)
        .rounded(px(8.))
        .child(
            // What can be done goes under the title where a narrow card has no room beside it.
            row()
                .flex_wrap()
                .items_start()
                .justify_between()
                .gap(px(12.))
                .child(
                    column()
                        .min_w(px(if actions.is_empty() { 0. } else { 160. }))
                        .flex_1()
                        .gap(px(3.))
                        .child(heading(title))
                        .children(lead.map(|lead| quiet(lead, cx))),
                )
                .when(!actions.is_empty(), |head| {
                    head.child(row().flex_wrap().max_w_full().gap(px(8.)).children(actions))
                }),
        )
}

/// Lines under each other with a rule between them.
///
/// A button is told from the others by the ids around it: one that stands in every line works in each only because the
/// lines have ids of their own, and the lists of a page too. Where one list stands once for each of several things, what
/// is around it has an id for the thing.
#[track_caller]
pub fn lines(lines: Parts, cx: &App) -> Div {
    let rule = cx.paint().outline_variant;
    let here = ElementId::CodeLocation(*Location::caller());
    let lines = lines.into_iter().enumerate().map(|(at, line)| {
        div()
            .id(at)
            .w_full()
            .when(at > 0, |line| line.border_t_1().border_color(rule))
            .child(line)
    });
    column()
        .w_full()
        .child(column().id(here).w_full().children(lines))
}

/// A line: a picture or an icon, what it is, words under it, and what can be done with it.
pub fn line(
    front: Option<AnyElement>,
    title: impl Into<SharedString>,
    under: impl IntoIterator<Item = SharedString>,
    back: Parts,
    cx: &App,
) -> Div {
    row()
        .relative()
        .w_full()
        .py(px(8.))
        .gap(px(12.))
        .children(front)
        .child(
            column()
                .flex_1()
                .min_w_0()
                .gap(px(2.))
                .child(div().font_weight(FontWeight::MEDIUM).child(title.into()))
                .children(
                    under
                        .into_iter()
                        .filter(|text| !text.is_empty())
                        .map(|text| quiet(text, cx)),
                ),
        )
        .when(!back.is_empty(), |line| {
            line.child(row().flex_none().gap(px(6.)).children(back))
        })
}

/// A small table in a page: its titles, each with a width where it does not take the room that is left, and its rows.
/// Records that are searched, sorted or chosen are a list of their own ([`crate::records`]).
#[track_caller]
pub fn table(titles: Vec<(SharedString, Option<f32>)>, rows: Vec<Parts>, cx: &App) -> Div {
    let paint = cx.paint();
    let cell = |width: Option<f32>| match width {
        Some(width) => div().flex_none().w(px(width)),
        None => div().flex_1().min_w_0(),
    };
    let here = ElementId::CodeLocation(*Location::caller());
    let widths: Vec<_> = titles.iter().map(|(_, width)| *width).collect();
    let line = move || row().w_full().items_start().gap(px(12.)).py(px(8.));
    let head = titles
        .into_iter()
        .map(|(title, width)| cell(width).child(title));
    column()
        .w_full()
        .child(
            line()
                .text_size(px(12.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(paint.on_surface_variant)
                .children(head),
        )
        .child(
            column()
                .id(here)
                .w_full()
                .children(rows.into_iter().enumerate().map(|(row, parts)| {
                    // A row with less to say gives its last words the room that is left.
                    let last = parts.len().saturating_sub(1);
                    let whole = parts.len() == widths.len();
                    let cells = parts.into_iter().zip(&widths).enumerate();
                    line()
                        .id(row)
                        .border_t_1()
                        .border_color(paint.outline_variant)
                        .children(cells.map(|(at, (part, width))| {
                            let width = width.filter(|_| whole || at < last);
                            cell(width).child(part)
                        }))
                })),
        )
}
/// Words in a table.
pub fn words(words: impl Into<SharedString>) -> AnyElement {
    div().child(words.into()).into_any_element()
}

/// An icon at the front of a line.
pub fn front(icon: &str, cx: &App) -> AnyElement {
    let paint = cx.paint();
    row()
        .justify_center()
        .flex_none()
        .size(px(32.))
        .rounded(px(8.))
        .bg(paint.surface_container)
        .text_color(paint.on_surface_variant)
        .child(symbol(icon).size(px(18.)))
        .into_any_element()
}

/// Facts under each other: what each is, and what it holds. One that holds nothing is left out.
pub fn facts(facts: Vec<(SharedString, SharedString)>, cx: &App) -> Div {
    column().w_full().gap(px(8.)).children(
        facts
            .into_iter()
            .filter(|(_, fact)| !fact.is_empty())
            .map(|(name, fact)| {
                row()
                    .items_start()
                    .gap(px(12.))
                    .child(quiet(name, cx).w(px(150.)).flex_none().pt(px(2.)))
                    .child(div().flex_1().min_w_0().child(fact))
            }),
    )
}

/// How something stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Good,
    Look,
    Bad,
    Plain,
}
pub fn state(text: impl Into<SharedString>, tone: Tone, cx: &App) -> Div {
    let paint = cx.paint();
    let (ground, ink) = match tone {
        Tone::Good => (paint.success_container, paint.on_success_container),
        Tone::Look => (paint.warning_container, paint.on_warning_container),
        Tone::Bad => (paint.error_container, paint.on_error_container),
        Tone::Plain => (paint.surface_container_high, paint.on_surface),
    };
    chip(text, ground, ink)
}

/// A strip inside a page that says something about what is under it.
pub fn note(icon: &str, text: impl Into<SharedString>, tone: Tone, cx: &App) -> Div {
    let paint = cx.paint();
    let (ground, ink) = match tone {
        Tone::Good => (paint.success_container, paint.on_success_container),
        Tone::Look => (paint.warning_container, paint.on_warning_container),
        Tone::Bad => (paint.error_container, paint.on_error_container),
        Tone::Plain => (paint.surface_container, paint.on_surface),
    };
    row()
        .relative()
        .w_full()
        .items_start()
        .gap(px(8.))
        .px(px(12.))
        .py(px(10.))
        .rounded(px(8.))
        .bg(ground)
        .text_color(ink)
        .child(symbol(icon).size(px(18.)).mt(px(1.)))
        .child(div().flex_1().min_w_0().child(text.into()))
}

/// A figure with what it counts.
pub fn figure(
    label: impl Into<SharedString>,
    value: impl Into<SharedString>,
    under: Option<SharedString>,
    cx: &App,
) -> Div {
    let paint = cx.paint();
    column()
        .relative()
        .flex_1()
        .min_w(px(150.))
        .p(px(14.))
        .gap(px(4.))
        .bg(paint.surface)
        .border_1()
        .border_color(paint.outline_variant)
        .rounded(px(8.))
        .child(quiet(label, cx))
        .child(
            div()
                .text_size(px(22.))
                .font_weight(FontWeight::BOLD)
                .child(value.into()),
        )
        .children(under.map(|under| quiet(under, cx)))
}
/// Figures beside each other, on as many rows as they need.
pub fn figures(figures: Parts) -> Div {
    row()
        .w_full()
        .items_stretch()
        .flex_wrap()
        .gap(px(12.))
        .children(figures)
}

/// How much of something is used, from nothing to all of it.
pub fn meter(share: f64, tone: Tone, cx: &App) -> Div {
    let paint = cx.paint();
    let ink = match tone {
        Tone::Bad => paint.error,
        Tone::Look => paint.warning,
        _ => paint.primary,
    };
    div()
        .w_full()
        .h(px(6.))
        .rounded_full()
        .bg(paint.surface_container_high)
        .child(
            div()
                .h_full()
                .rounded_full()
                .bg(ink)
                .w(gpui::relative(share.clamp(0., 1.) as f32)),
        )
}

/// Values one after another as bars, such as one for each day. `name` says what they count.
pub fn bars(
    name: impl Into<SharedString>,
    values: Vec<(SharedString, f64)>,
    height: f32,
    cx: &App,
) -> Div {
    let (name, ink) = (name.into(), cx.paint().primary);
    let few = values.len().min(8);
    div().w_full().h(px(height)).child(
        BarChart::new(values)
            .id(SharedString::from(format!("bars {name}")))
            .accessibility_label(name.clone())
            .name(name)
            .band(|(label, _): &(SharedString, f64)| label.clone())
            .value(|(_, value)| *value)
            .band_tick_count(few)
            .value_axis(true)
            .value_tick_count(4)
            .fill(move |_, _, _, _| ink)
            .appear(false),
    )
}

/// A value to take along, such as an address or an id, with a button that copies it.
pub fn copied(id: impl Into<SharedString>, value: impl Into<SharedString>, cx: &App) -> Div {
    let value = value.into();
    draw_copied(id, value.clone(), value, cx)
}
/// The same for a secret, which the pictures of a tour do not show.
pub fn copied_secret(id: impl Into<SharedString>, value: impl Into<SharedString>, cx: &App) -> Div {
    let value = value.into();
    draw_copied(id, covered(value.clone()), value, cx)
}
/// A secret as the screen shows it: itself, and something else in the pictures of a tour, which are kept and passed on.
pub fn covered(secret: impl Into<SharedString>) -> SharedString {
    if cfg!(feature = "testing") {
        "covered in pictures".into()
    } else {
        secret.into()
    }
}
fn draw_copied(
    id: impl Into<SharedString>,
    value: SharedString,
    taken: SharedString,
    cx: &App,
) -> Div {
    let id = id.into();
    let paint = cx.paint();
    row()
        .relative()
        .w_full()
        .gap(px(8.))
        .pl(px(10.))
        .pr(px(4.))
        .py(px(4.))
        .rounded(px(6.))
        .bg(paint.surface_container)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .font_family(cx.theme().mono_font_family.clone())
                .text_size(px(12.5))
                .child(value),
        )
        .child(
            icon_button(id.clone(), "content_copy", cx.text("ui.copy"))
                .on_click(move |_, window, cx| {
                    cx.write_to_clipboard(ClipboardItem::new_string(taken.to_string()));
                    toast(cx.text("ui.copied"), window, cx);
                })
                .named(id.to_string()),
        )
}

/// A dialog that only says something, such as a report or a secret that is shown once.
pub fn tell(
    title: impl Into<SharedString>,
    width: f32,
    body: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
    window: &mut Window,
    cx: &mut App,
) {
    let (title, done) = (title.into(), cx.text("ui.done"));
    let most = window.viewport_size().height - px(220.);
    window.open_dialog(cx, move |dialog, window, cx| {
        dialog
            .w(px(width))
            .title(title.clone())
            .child(
                div()
                    .max_h(most)
                    .overflow_y_scrollbar()
                    .child(body(window, cx)),
            )
            .footer(
                row().w_full().justify_end().child(
                    Button::new("done")
                        .primary()
                        .label(done.clone())
                        .on_click(|_, window, cx| window.close_dialog(cx))
                        .named("done"),
                ),
            )
    });
}

/// A secret the workspace shows this one time: whoever needs it copies it now.
pub fn shown_once(lead: impl Into<SharedString>, secret: impl Into<SharedString>, cx: &App) -> Div {
    column()
        .w_full()
        .gap(px(10.))
        .child(note("lock", lead, Tone::Look, cx))
        .child(copied_secret("copy-secret", secret, cx))
}
