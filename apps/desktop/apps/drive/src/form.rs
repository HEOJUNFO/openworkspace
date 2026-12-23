//! Pieces the dialogs of Drive share: a dialog around a view, a field that chooses one of several, a box to tick.

use gpui::{AnyView, App, IntoElement, Role, SharedString, Window, div, prelude::*, px};
use gpui_component::{
    Disableable, Sizable, WindowExt, button::Button, checkbox::Checkbox, menu::DropdownMenu,
};
use ows_ui::{
    Named, Paints,
    parts::{menu_item, quiet},
};
use std::rc::Rc;

/// A dialog around a view that does things as they are clicked: there is nothing to agree to at its end, and Enter
/// in one of its fields does not close it. The title may change with what the view shows.
pub fn panel(
    title: impl Fn(&App) -> SharedString + 'static,
    width: f32,
    view: impl Into<AnyView>,
    window: &mut Window,
    cx: &mut App,
) {
    let view = view.into();
    window.open_dialog(cx, move |dialog, window, cx| {
        // As high as the window lets it, and scrolling inside.
        let most = window.viewport_size().height - px(200.);
        dialog
            .w(px(width))
            .title(title(cx))
            .child(
                div()
                    .id("panel")
                    .relative()
                    .max_h(most)
                    .overflow_y_scroll()
                    .child(view.clone())
                    .named("panel"),
            )
            .on_ok(|_, _, _| false)
    });
}

/// One of the values a field offers.
#[derive(Clone)]
pub struct Offer {
    pub value: String,
    pub text: SharedString,
    pub allowed: bool,
}
impl Offer {
    pub fn new(value: impl Into<String>, text: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            text: text.into(),
            allowed: true,
        }
    }
    pub fn allowed(mut self, allowed: bool) -> Self {
        self.allowed = allowed;
        self
    }
}

/// A field that holds one of several values, and offers them in a menu. The tour finds the field by `name`, and a
/// value as `choose <value>`.
pub fn select(
    name: impl Into<SharedString>,
    value: &str,
    offered: Vec<Offer>,
    disabled: bool,
    set: impl Fn(String, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let (name, set) = (name.into(), Rc::new(set));
    let value = value.to_owned();
    let shown = offered
        .iter()
        .find(|offer| offer.value == value)
        .map_or_else(
            || SharedString::from(value.clone()),
            |offer| offer.text.clone(),
        );
    div()
        .relative()
        .flex_none()
        .max_w_full()
        .child(
            Button::new(name.clone())
                .outline()
                .small()
                .label(shown)
                .dropdown_caret(true)
                .disabled(disabled)
                .dropdown_menu(move |menu, _, _| {
                    offered
                        .iter()
                        .fold(menu.max_h(px(360.)).scrollable(true), |menu, offer| {
                            let (set, chosen) = (set.clone(), offer.value.clone());
                            let icon = if offer.value == value { "check" } else { "" };
                            menu.item(
                                menu_item(
                                    format!("choose {}", offer.value),
                                    icon,
                                    offer.text.clone(),
                                )
                                .disabled(!offer.allowed)
                                .on_click(move |_, window, cx| set(chosen.clone(), window, cx)),
                            )
                        })
                }),
        )
        .named(name)
}

/// A box to tick, with what it means.
pub fn tick(
    name: &'static str,
    text: SharedString,
    on: bool,
    disabled: bool,
    set: impl Fn(bool, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .relative()
        .child(
            Checkbox::new(name)
                .label(text)
                .checked(on)
                .disabled(disabled)
                .on_click(move |on, window, cx| set(*on, window, cx)),
        )
        .named(name)
}

/// A line that went wrong, in the form it is about.
pub fn problem(text: impl Into<SharedString>, cx: &App) -> impl IntoElement {
    let paint = cx.paint();
    div()
        .relative()
        .id("problem")
        .role(Role::Alert)
        .px(px(10.))
        .py(px(6.))
        .rounded(px(6.))
        .bg(paint.error_container)
        .text_color(paint.on_error_container)
        .child(text.into())
        .named("problem")
}

/// The small words under a field.
pub fn hint(text: impl Into<SharedString>, cx: &App) -> gpui::Div {
    quiet(text, cx).text_size(px(12.))
}
