//! A button that shows what is chosen and offers the rest, for the calendar's forms.

use gpui::{AnyElement, App, IntoElement, SharedString, Styled, Window, div, prelude::*, px};
use gpui_component::{
    Disableable, Selectable, Sizable,
    button::{Button, ButtonVariants},
    menu::{DropdownMenu, PopupMenuItem},
};
use ows_ui::{Named, Paints};

/// One of several faces of the same thing; the shown one stands out in every look.
pub fn tab(name: &'static str, label: impl Into<SharedString>, on: bool, cx: &App) -> Button {
    let paint = cx.paint();
    Button::new(name)
        .ghost()
        .small()
        .selected(on)
        .label(label)
        .when(on, |tab| {
            tab.bg(paint.secondary_container)
                .text_color(paint.on_secondary_container)
        })
}

pub fn choice<T: Clone + PartialEq + 'static>(
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    options: Vec<(T, SharedString)>,
    chosen: &T,
    enabled: bool,
    choose: impl Fn(T, &mut Window, &mut App) + Clone + 'static,
) -> AnyElement {
    let id = id.into();
    let shown = options
        .iter()
        .find(|(value, _)| value == chosen)
        .map_or_else(SharedString::default, |(_, text)| text.clone());
    let chosen = chosen.clone();
    div()
        .relative()
        .max_w_full()
        .named(id.clone())
        .child(
            Button::new(id.clone())
                .outline()
                .small()
                .label(shown)
                .accessibility_label(label)
                .dropdown_caret(true)
                .disabled(!enabled)
                .dropdown_menu(move |menu, _, _| {
                    let menu = menu.scrollable(true).max_h(px(320.));
                    options.iter().fold(menu, |menu, (value, text)| {
                        let (choose, value) = (choose.clone(), value.clone());
                        let (shown, read) = (text.clone(), text.clone());
                        let name = format!("{id} {text}");
                        menu.item(
                            PopupMenuItem::element(move |_, _| {
                                div().relative().child(shown.clone()).named(name.clone())
                            })
                            .accessibility_label(read)
                            .checked(value == chosen)
                            .on_click(move |_, window, cx| choose(value.clone(), window, cx)),
                        )
                    })
                }),
        )
        .into_any_element()
}
