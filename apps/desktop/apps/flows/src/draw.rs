//! Small parts several of the app's screens share.

use crate::{chart::state_colors, words};
use gpui::{App, Div, Entity, IntoElement, SharedString, div, prelude::*, px};
use gpui_component::input::{Input, InputState};
use ows_ui::{
    Named, Paints, Words,
    parts::{row, symbol},
};
use serde_json::Value;

/// A field to type in, with a name for the tour.
pub fn typed(name: &str, input: &Entity<InputState>) -> Div {
    div()
        .relative()
        .w_full()
        .child(Input::new(input))
        .named(name)
}
pub fn searched(name: &str, input: &Entity<InputState>) -> Div {
    let icon = symbol("search").size(px(18.));
    div()
        .relative()
        .child(Input::new(input).prefix(icon).cleanable(true))
        .named(name)
}

/// How a run or a step stands, in its color.
pub fn state(kind: &str, cx: &App) -> Div {
    let (ground, ink) = state_colors(kind, &cx.paint());
    div()
        .flex_none()
        .px(px(8.))
        .py(px(1.))
        .rounded(px(10.))
        .text_size(px(12.))
        .bg(ground)
        .text_color(ink)
        .child(cx.text(&format!("flows.state.{kind}")))
}

/// The icons of what starts a flow and of its first steps.
pub fn marks(definition: &Value, most: usize, cx: &App) -> Div {
    let paint = cx.paint();
    let marks = words::marks(definition);
    let more = marks.len().saturating_sub(most);
    let shown = marks.into_iter().take(most).enumerate().map(|(at, icon)| {
        row()
            .gap(px(4.))
            .when(at == 1, |mark| {
                mark.child(
                    symbol("chevron_right")
                        .size(px(14.))
                        .text_color(paint.outline),
                )
            })
            .child(
                row()
                    .justify_center()
                    .size(px(28.))
                    .rounded(px(8.))
                    .bg(paint.surface_container)
                    .text_color(paint.on_surface_variant)
                    .child(symbol(icon).size(px(17.))),
            )
    });
    row()
        .gap(px(4.))
        .flex_none()
        .children(shown)
        .when(more > 0, |marks| {
            marks.child(
                div()
                    .text_size(px(12.))
                    .text_color(paint.on_surface_variant)
                    .child(SharedString::from(format!("+{more}"))),
            )
        })
}

/// A round choice among a few, as a filter shows it.
pub fn pill(
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    on: bool,
    cx: &App,
) -> gpui::Stateful<Div> {
    let paint = cx.paint();
    let id = id.into();
    row()
        .id(id.clone())
        .role(gpui::Role::Button)
        .relative()
        .aria_selected(on)
        .h(px(30.))
        .px(px(12.))
        .rounded_full()
        .border_1()
        .border_color(if on {
            paint.primary
        } else {
            paint.outline_variant
        })
        .text_size(px(13.))
        .cursor_pointer()
        .map(|pill| {
            if on {
                pill.bg(paint.primary_container)
                    .text_color(paint.on_primary_container)
            } else {
                pill.hover(|pill| pill.bg(paint.surface_hover))
            }
        })
        .child(label.into())
        .named(id)
}

/// Text as it was written, such as JSON or an address.
pub fn code(text: impl Into<SharedString>, cx: &App) -> Div {
    let paint = cx.paint();
    div()
        .w_full()
        .min_w_0()
        .p(px(10.))
        .rounded(px(8.))
        .bg(paint.surface_container)
        .font_family("Menlo")
        .text_size(px(12.))
        .child(text.into())
}

/// The middle of a screen: scrolled, and no wider than can be read.
pub fn page(content: impl IntoElement) -> Div {
    div().flex_1().min_h_0().child(
        div().id("page").size_full().overflow_y_scroll().child(
            div()
                .w_full()
                .max_w(px(1080.))
                .mx_auto()
                .p(px(24.))
                .child(content),
        ),
    )
}
