//! Small parts several sections draw alike.

use gpui::{
    AnyElement, App, Div, Entity, FontWeight, IntoElement, ParentElement, SharedString, Styled,
    Window, div, prelude::*, px,
};
use gpui_component::{
    Sizable,
    button::{Button, ButtonVariants},
};
use ows_ui::{
    Named, Paints, Route, Words, open,
    parts::{Pressed, chip, column, icon_button, row, symbol},
};

use crate::goal::Goal;

/// A section of a project.
pub fn place(id: &str, section: &str) -> Route {
    Route::of(["projects", "p", id]).with("section", section)
}

/// The workspace's assistant with a new conversation that begins with these words, for a person to change and send.
pub fn assistant(words: impl Into<String>) -> Route {
    Route::of(["copilot"])
        .with("new", "1")
        .with("prompt", words)
}

/// The title of a part with what leads on from it.
pub fn head(title: impl Into<SharedString>, end: impl IntoElement) -> Div {
    // Where there is no room for both, what leads on goes below the title.
    row()
        .flex_wrap()
        .justify_between()
        .gap(px(8.))
        .child(
            div()
                .max_w_full()
                .truncate()
                .text_size(px(15.))
                .font_weight(FontWeight::BOLD)
                .child(title.into()),
        )
        .child(row().flex_none().gap(px(6.)).child(end))
}
/// Leads to another section of the project.
pub fn leads(id: &str, section: &'static str, label: &str, cx: &App) -> impl IntoElement + use<> {
    let to = place(id, section);
    Button::new(SharedString::from(format!("to {section} {label}")))
        .ghost()
        .small()
        .label(cx.text(label))
        .icon(symbol("chevron_right").size(px(14.)))
        .on_click(move |_, window, cx| open(to.clone(), window, cx))
        .named(format!("to {section}"))
}
/// One line of a list: an icon or a face, what it is with something under it, and what stands at its end. With a
/// route it opens that.
pub fn line(
    name: String,
    start: impl IntoElement,
    title: impl Into<SharedString>,
    under: Option<AnyElement>,
    end: Option<AnyElement>,
    to: Option<Route>,
    cx: &App,
) -> AnyElement {
    let paint = cx.paint();
    let line = row()
        .id(SharedString::from(name.clone()))
        .relative()
        .min_h(px(40.))
        .gap(px(10.))
        .px(px(8.))
        .py(px(6.))
        .rounded(px(8.))
        .child(row().flex_none().w(px(24.)).justify_center().child(start))
        .child(
            column()
                .flex_1()
                .min_w_0()
                .child(div().truncate().child(title.into()))
                .children(under),
        )
        .children(end.map(|end| row().flex_none().gap(px(6.)).child(end)));
    let line = match to {
        Some(to) => line
            .pressed(paint.focus_ring)
            .hover(|line| line.bg(paint.surface_hover))
            .on_click(move |_, window: &mut Window, cx: &mut App| open(to.clone(), window, cx)),
        None => line,
    };
    line.named(name).into_any_element()
}
/// Words in the small type, in a color that says how it stands.
pub fn small(text: impl Into<SharedString>, urgent: bool, cx: &App) -> Div {
    let paint = cx.paint();
    div()
        .text_size(px(12.))
        .truncate()
        .text_color(if urgent {
            paint.error
        } else {
            paint.on_surface_variant
        })
        .child(text.into())
}
pub fn plain_chip(text: impl Into<SharedString>, cx: &App) -> Div {
    let paint = cx.paint();
    chip(text, paint.surface_container_high, paint.on_surface_variant)
}
/// How a request stands, in the color that says it at a glance.
pub fn request_chip(status: &str, cx: &App) -> Div {
    let paint = cx.paint();
    let (ground, ink) = match status {
        "approved" => (paint.success_container, paint.on_success_container),
        "declined" => (paint.error_container, paint.on_error_container),
        "returned" => (paint.warning_container, paint.on_warning_container),
        "pending" => (paint.primary_container, paint.on_primary_container),
        _ => (paint.surface_container_high, paint.on_surface_variant),
    };
    chip(
        cx.text(&format!("projects.approval.state.{status}")),
        ground,
        ink,
    )
}

/// Gives the schedule or the graph the whole window, and takes it back.
pub fn wide_button(
    goal: &Entity<Goal>,
    expand: &str,
    collapse: &str,
    cx: &App,
) -> impl IntoElement + use<> {
    let (goal, wide) = (goal.clone(), goal.read(cx).wide);
    let (icon, label) = if wide {
        ("fullscreen_exit", collapse)
    } else {
        ("fullscreen", expand)
    };
    icon_button("wide", icon, cx.text(label))
        .on_click(move |_, _, cx| goal.update(cx, |goal, cx| goal.widen(!wide, cx)))
        .named("wide")
}
