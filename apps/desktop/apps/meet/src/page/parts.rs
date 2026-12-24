//! Parts this app draws more than once.

use gpui::{
    AnyElement, App, ClickEvent, ClipboardItem, Div, ElementId, FontWeight, InteractiveElement,
    IntoElement, ParentElement, Role, SharedString, Stateful, StatefulInteractiveElement, Styled,
    Window, div, prelude::*, px,
};
use gpui_component::switch::Switch;
use ows_ui::{
    Named, Paints, Words,
    parts::{column, quiet, row, symbol, toast},
};

/// Whether the window has no room for two columns beside the app's list. The client may be as narrow as 860.
pub fn is_narrow(window: &Window) -> bool {
    window.viewport_size().width < px(1080.)
}

/// One of the places a pane has, over it.
pub fn tab(
    id: &'static str,
    label: impl Into<SharedString>,
    open: bool,
    cx: &App,
) -> Stateful<Div> {
    let paint = cx.paint();
    row()
        .id(id)
        .role(Role::Tab)
        .aria_selected(open)
        .relative()
        .h(px(40.))
        .px(px(10.))
        .cursor_pointer()
        .border_b_2()
        .map(|tab| {
            if open {
                tab.border_color(paint.primary)
                    .text_color(paint.primary)
                    .font_weight(FontWeight::MEDIUM)
            } else {
                tab.border_color(gpui::transparent_black())
                    .text_color(paint.on_surface_variant)
                    .hover(|tab| tab.bg(paint.surface_container))
            }
        })
        .child(label.into())
        .named(format!("tab {id}"))
}

/// The head of a part of a pane.
pub fn section(title: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(13.))
        .font_weight(FontWeight::BOLD)
        .child(title.into())
}

/// A choice that is on or off, with what it means under it.
pub fn switch_line(
    id: &'static str,
    label: impl Into<SharedString>,
    hint: Option<SharedString>,
    on: bool,
    changed: impl Fn(&bool, &mut Window, &mut App) + 'static,
    cx: &App,
) -> Div {
    let label = label.into();
    row()
        .gap(px(12.))
        .items_start()
        .child(
            column()
                .flex_1()
                .min_w_0()
                .gap(px(2.))
                .child(label.clone())
                .children(hint.map(|hint| quiet(hint, cx))),
        )
        .child(
            div().relative().named(id).child(
                Switch::new(id)
                    .checked(on)
                    .accessibility_label(label)
                    .on_click(changed),
            ),
        )
}

/// An icon and what it says, as the lines of a meeting's details have it.
pub fn fact(icon: &str, value: impl IntoElement, cx: &App) -> Div {
    row()
        .items_start()
        .gap(px(12.))
        .child(
            symbol(icon)
                .size(px(20.))
                .flex_none()
                .text_color(cx.paint().on_surface_variant),
        )
        .child(div().flex_1().min_w_0().child(value))
}

/// Words that lead somewhere.
pub fn link(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    then: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    cx: &App,
) -> Stateful<Div> {
    div()
        .id(id)
        .role(Role::Link)
        .relative()
        .cursor_pointer()
        .text_color(cx.paint().primary)
        .hover(|link| link.underline())
        .child(label.into())
        .on_click(then)
}

/// A line that says something about what is under it.
pub fn note(icon: &str, text: impl Into<SharedString>, cx: &App) -> Div {
    let paint = cx.paint();
    row()
        .items_start()
        .gap(px(8.))
        .p(px(10.))
        .rounded(px(8.))
        .bg(paint.surface_container)
        .text_size(px(13.))
        .child(symbol(icon).size(px(18.)).flex_none())
        .child(div().min_w_0().child(text.into()))
}

/// Something small that went wrong, in its place.
pub fn trouble(text: impl Into<SharedString>, cx: &App) -> AnyElement {
    div()
        .text_size(px(13.))
        .text_color(cx.paint().error)
        .child(text.into())
        .into_any_element()
}

/// Puts text on the clipboard, and says so.
pub fn copy(text: String, window: &mut Window, cx: &mut App) {
    cx.write_to_clipboard(ClipboardItem::new_string(text));
    toast(cx.text("meet.home.copied"), window, cx);
}
