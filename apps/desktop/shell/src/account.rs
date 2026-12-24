//! The menu under the person's picture: who they are here, do not disturb, and the settings. The page's is
//! `AccountPanel` of `platform/client-core`.

use gpui::{App, FontWeight, SharedString, Window, div, prelude::*, px};
use gpui_component::{
    button::{Button, ButtonCustomVariant, ButtonVariants},
    menu::{DropdownMenu, PopupMenuItem},
};
use ows_ui::{
    Named, Paints, Route, When, Words, Workspace, open,
    parts::{column, menu_item, quiet as small, row, symbol},
    people::person,
    quiet::{self, Quiet},
};

/// The person's picture on the bar, with a moon on it while nothing disturbs them.
pub fn account_button(cx: &mut App) -> impl IntoElement + use<> {
    let me = Workspace::of(cx).me.user.clone();
    let quiet = Quiet::of(cx);
    let until = quiet.read(cx).until(cx.clock());
    let paint = cx.paint();
    let label = match until {
        Some(_) => format!("{}, {}", me.name, cx.text("ui.quiet.on")),
        None => me.name.clone(),
    };
    let moon = until.map(|_| {
        row()
            .justify_center()
            .absolute()
            .right(px(-2.))
            .bottom(px(-2.))
            .size(px(14.))
            .rounded_full()
            .bg(paint.chrome)
            .text_color(paint.on_chrome)
            .child(symbol("bedtime").size(px(11.)))
            .named("quiet-moon")
    });
    let on = paint.on_chrome;
    let picture = person(&me.id, me.name, me.picture, 26., cx);
    div().relative().named("me").child(
        Button::new("me")
            .custom(
                ButtonCustomVariant::new(cx)
                    .foreground(on)
                    .hover(on.opacity(0.14))
                    .active(on.opacity(0.24)),
            )
            .compact()
            .px(px(3.))
            .accessibility_label(SharedString::from(label))
            .child(div().relative().child(picture).children(moon))
            .dropdown_menu_with_anchor(gpui::Anchor::TopRight, |menu, _, cx| {
                // It may have been changed on another device.
                Quiet::of(cx).update(cx, |quiet, cx| quiet.read(cx));
                let menu = menu
                    .min_w(px(280.))
                    .item(PopupMenuItem::element(|_, cx| who(cx)).on_click(settings("account")))
                    .separator();
                let menu = if Workspace::of(cx).has("notifications") {
                    menu.item(
                        PopupMenuItem::element(|_, cx| disturb(cx))
                            .on_click(|_, window, cx| quiet::ask(window, cx)),
                    )
                } else {
                    menu
                };
                menu.item(
                    menu_item("account-settings", "settings", cx.text("shell.settings"))
                        .on_click(settings("look")),
                )
            }),
    )
}

fn settings(part: &'static str) -> impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static {
    move |_, window, cx| open(Route::of(["settings", part]), window, cx)
}

/// Who is signed in, and where. It leads to the account, where they sign out.
fn who(cx: &mut App) -> impl IntoElement + use<> {
    let me = Workspace::of(cx).me.clone();
    let place = me.workspace.map(|here| here.name);
    row()
        .relative()
        .w_full()
        .gap(px(10.))
        .py(px(6.))
        .child(person(
            &me.user.id,
            me.user.name.clone(),
            me.user.picture,
            36.,
            cx,
        ))
        .child(
            column()
                .flex_1()
                .min_w_0()
                .child(
                    div()
                        .truncate()
                        .font_weight(FontWeight::MEDIUM)
                        .child(me.user.name),
                )
                .children(place.map(|place| small(place, cx).truncate())),
        )
        .named("account-person")
}

/// Whether anything disturbs the person now, and how long that still lasts.
fn disturb(cx: &mut App) -> impl IntoElement + use<> {
    let quiet = Quiet::of(cx);
    let until = quiet.read(cx).until(cx.clock());
    let label = if until.is_some() {
        "ui.quiet.on"
    } else {
        "ui.quiet"
    };
    row()
        .relative()
        .w_full()
        .gap(px(10.))
        .child(symbol("bedtime").size(px(18.)))
        .child(div().flex_1().child(cx.text(label)))
        .children(until.map(|until| small(quiet::left(cx, until), cx)))
        .named(if until.is_some() {
            "account-quiet on"
        } else {
            "account-quiet"
        })
}
