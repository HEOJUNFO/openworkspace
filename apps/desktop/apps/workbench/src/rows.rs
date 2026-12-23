//! What the cards of the workbench are put together from.

use crate::activity::Kind;
use gpui::{
    App, Div, ElementId, FontWeight, Hsla, Role, SharedString, Stateful, div, prelude::*, px, rgb,
};
use gpui_component::{
    Sizable,
    button::{Button, ButtonVariants},
};
use ows_ui::{
    Named, Paints, open_link,
    parts::{column, row, symbol},
};

/// The color an app's things have here, wherever they stand.
pub fn tone(kind: Kind, cx: &App) -> Hsla {
    let paint = cx.paint();
    match kind {
        Kind::Tasks => paint.success,
        Kind::Calendar => rgb(0x14b3a5).into(),
        Kind::Drive => paint.primary,
        Kind::Mail => rgb(0xe08a00).into(),
        Kind::Chat => rgb(0xec4899).into(),
        Kind::Approvals => rgb(0x8b5cf6).into(),
    }
}

/// An icon on a ground of its own color.
pub fn mark(icon: &str, tone: Hsla, size: f32) -> Div {
    row()
        .flex_none()
        .justify_center()
        .size(px(size))
        .rounded(px(size / 4.))
        .bg(tone.opacity(0.14))
        .child(symbol(icon).size(px(size * 0.58)).text_color(tone))
}

/// A card of the board: its head, with what may be done there, and what it holds.
pub fn card(name: &'static str, cx: &App) -> Stateful<Div> {
    let paint = cx.paint();
    column()
        .id(name)
        .relative()
        .w_full()
        .p(px(16.))
        .gap(px(8.))
        .rounded(px(10.))
        .border_1()
        .border_color(paint.outline_variant)
        .bg(paint.surface)
        .named(name)
}
pub fn head(title: impl Into<SharedString>, count: Option<String>, cx: &App) -> Div {
    let paint = cx.paint();
    row().min_h(px(28.)).gap(px(6.)).child(
        row()
            .flex_1()
            .min_w_0()
            .gap(px(7.))
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .text_size(px(16.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(title.into()),
            )
            .children(count.map(|count| {
                div()
                    .flex_none()
                    .text_size(px(12.))
                    .text_color(paint.on_surface_variant)
                    .child(count)
            })),
    )
}

/// A row that leads somewhere.
pub fn line(id: impl Into<ElementId>, link: &str, cx: &App) -> Stateful<Div> {
    let paint = cx.paint();
    let link = link.to_owned();
    row()
        .id(id)
        .role(Role::Link)
        .relative()
        .tab_index(0)
        .w_full()
        .min_h(px(44.))
        .px(px(6.))
        .py(px(4.))
        .gap(px(10.))
        .rounded(px(7.))
        .cursor_pointer()
        .hover(|line| line.bg(paint.surface_container))
        .focus_visible(|line| line.border_1().border_color(paint.focus_ring))
        .on_click(move |_, window, cx| open_link(&link, window, cx))
}
/// What it is called, and a quieter line under it.
pub fn copy(title: impl Into<SharedString>, under: Option<SharedString>, cx: &App) -> Div {
    let paint = cx.paint();
    column()
        .flex_1()
        .min_w_0()
        .child(div().truncate().child(title.into()))
        .children(under.filter(|under| !under.is_empty()).map(|under| {
            div()
                .truncate()
                .text_size(px(12.))
                .text_color(paint.on_surface_variant)
                .child(under)
        }))
}
/// A few quiet words at the end of a row.
pub fn aside(text: impl Into<SharedString>, late: bool, cx: &App) -> Div {
    let paint = cx.paint();
    div()
        .flex_none()
        .max_w(px(190.))
        .truncate()
        .text_size(px(12.))
        .text_color(if late {
            paint.error
        } else {
            paint.on_surface_variant
        })
        .child(text.into())
}
/// A word on the ground of its color.
pub fn tag(text: impl Into<SharedString>, tone: Hsla, cx: &App) -> Div {
    row()
        .flex_none()
        .h(px(20.))
        .px(px(7.))
        .rounded(px(5.))
        .bg(tone.opacity(0.14))
        .text_size(px(12.))
        .text_color(cx.paint().on_surface)
        .child(text.into())
}
/// The arrow at the end of what opens something larger.
pub fn arrow(cx: &App) -> impl IntoElement {
    symbol("chevron_right")
        .size(px(16.))
        .flex_none()
        .text_color(cx.paint().on_surface_variant)
}

/// A button that leads somewhere, with words.
pub fn link(name: &'static str, label: impl Into<SharedString>, to: &str) -> Button {
    let to = to.to_owned();
    Button::new(name)
        .ghost()
        .small()
        .label(label)
        .on_click(move |_, window, cx| open_link(&to, window, cx))
}
/// One of a few faces of a list. The shown one stands out in every look.
pub fn tab(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    on: bool,
    cx: &App,
) -> Stateful<Div> {
    let paint = cx.paint();
    let label = label.into();
    row()
        .id(id)
        .role(Role::Tab)
        .aria_selected(on)
        .relative()
        .tab_index(0)
        .flex_none()
        .h(px(28.))
        .px(px(10.))
        .gap(px(6.))
        .rounded_full()
        .cursor_pointer()
        .text_size(px(13.))
        .focus_visible(|tab| tab.border_1().border_color(paint.focus_ring))
        .map(|tab| {
            if on {
                tab.bg(paint.secondary_container)
                    .text_color(paint.on_secondary_container)
            } else {
                tab.text_color(paint.on_surface_variant)
                    .hover(|tab| tab.bg(paint.surface_container))
            }
        })
        .child(label)
}
/// Why a list is empty, or what else is to be said about it.
pub fn note(text: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .w_full()
        .py(px(4.))
        .text_size(px(13.))
        .text_color(cx.paint().on_surface_variant)
        .child(text.into())
}
