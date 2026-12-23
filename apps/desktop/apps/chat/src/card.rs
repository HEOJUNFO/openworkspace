//! Files in messages and lists: pictures as they are, everything else as a card, and what can be done with them.

use gpui::{
    AnyElement, App, ClickEvent, Div, IntoElement, ObjectFit, ParentElement, SharedString,
    Stateful, Styled, Window, div, prelude::*, px,
};
use gpui_component::{Sizable, WindowExt, button::ButtonVariants};
use ows_api::chat;
use ows_client::transfer;
use ows_ui::{
    Named, Paints, Route, Words, Workspace, files, open,
    parts::{chip, column, icon_button, quiet, row, symbol, toast, toast_problem},
    picture::picture,
    when, work,
};
use std::path::Path;

/// Where a file opens: in the app that shows it.
pub fn route_of(file: &str, kind: &str) -> Route {
    if kind == "folder" {
        Route::of(["drive", "folder", file])
    } else {
        Route::of(["file", file])
    }
}
fn has(file: &chat::message_get::File) -> bool {
    file.state == "ok"
}
pub fn name_of(file: &chat::message_get::File, cx: &App) -> SharedString {
    let name = file.name.clone().map(SharedString::from);
    name.unwrap_or_else(|| cx.text("chat.file.unavailable"))
}
fn is_upload(file: &chat::message_get::File) -> bool {
    file.kind.as_deref() == Some("upload")
}
/// The path of a file's picture, where it is one.
pub fn picture_of(file: &chat::message_get::File) -> Option<String> {
    let kind = file.media_type.as_deref().unwrap_or_default();
    let is_picture = has(file) && is_upload(file) && kind.starts_with("image/");
    is_picture.then(|| {
        file.preview
            .clone()
            .unwrap_or_else(|| transfer::content_of(&file.id))
    })
}
/// What kind of file it is, and how large.
pub fn about(file: &chat::message_get::File, cx: &App) -> SharedString {
    if !has(file) {
        return cx.text("chat.file.noAccess");
    }
    let kind = format!("chat.kind.{}", file.kind.as_deref().unwrap_or("upload"));
    let kind = cx
        .language()
        .text_if(&kind)
        .unwrap_or_else(|| cx.text("chat.kind.upload"));
    match file.size {
        Some(size) if is_upload(file) => {
            format!("{kind} \u{b7} {}", when::size(size as i64)).into()
        }
        _ => kind,
    }
}

/// Saves a file on this computer, where the person says.
pub fn save(file: &chat::message_get::File, window: &mut Window, cx: &mut App) {
    let (id, name) = (file.id.clone(), file.name.clone().unwrap_or_default());
    let api = Workspace::of(cx).api.clone();
    // The question where to save belongs to a view of its own: a card has none.
    let keeper = cx.new(|_| Keeper);
    keeper.update(cx, |_, cx| {
        files::place(&name, window, cx, move |_, to, window, cx| {
            let saved = work::aside(move || {
                let route = transfer::content_of(&id);
                transfer::download(&api, &route, Path::new(&to), |_, _| true)
            });
            let kept = cx.entity();
            cx.spawn_in(window, async move |_, cx| {
                let Ok(answer) = saved.await else { return };
                let _ = cx.update(|window, cx| match answer {
                    Ok(_) => toast(cx.text("chat.file.saved"), window, cx),
                    Err(error) => toast_problem(&error, window, cx),
                });
                drop(kept);
            })
            .detach();
        });
    });
}
struct Keeper;

/// What a click on a file does: a picture grows, everything else opens in the app it belongs to.
fn open_file(file: &chat::message_get::File, window: &mut Window, cx: &mut App) {
    if picture_of(file).is_some() {
        view_picture(file, window, cx);
    } else if has(file) {
        open(
            route_of(&file.id, file.kind.as_deref().unwrap_or_default()),
            window,
            cx,
        );
    }
}

/// A picture as large as the window allows, with its name and what can be done with it.
pub fn view_picture(file: &chat::message_get::File, window: &mut Window, cx: &mut App) {
    let file = file.clone();
    let size = window.viewport_size();
    window.open_dialog(cx, move |dialog, window, cx| {
        let path = transfer::content_of(&file.id);
        let shown = picture(&path, window, cx).map(|picture| {
            picture
                .size_full()
                .object_fit(ObjectFit::Contain)
                .into_any_element()
        });
        let shown = shown.unwrap_or_else(|| ows_ui::parts::waiting(cx).into_any_element());
        let (saved, there) = (file.clone(), route_of(&file.id, "upload"));
        let actions = row()
            .gap(px(4.))
            .child(
                icon_button("save-picture", "download", cx.text("chat.media.download"))
                    .on_click(move |_, window, cx| save(&saved, window, cx))
                    .named("save-picture"),
            )
            .child(
                icon_button(
                    "picture-in-drive",
                    "open_in_new",
                    cx.text("chat.media.openInDrive"),
                )
                .on_click(move |_, window, cx| {
                    window.close_dialog(cx);
                    open(there.clone(), window, cx);
                })
                .named("picture-in-drive"),
            );
        dialog
            .w(size.width * 0.86)
            .title(row().gap(px(12.)).child(name_of(&file, cx)).child(actions))
            .child(
                div()
                    .relative()
                    .w_full()
                    .h(size.height * 0.68)
                    .child(shown)
                    .named("picture-viewer"),
            )
    });
}

/// A file as a line: its icon, its name and what is known of it. A click opens it.
pub fn line(file: &chat::message_get::File, lead: SharedString, cx: &App) -> Stateful<Div> {
    let name = name_of(file, cx);
    let opened = file.clone();
    let there = has(file);
    let icon = crate::attach::icon_of(&name);
    let saves = (there && is_upload(file)).then(|| save_button(file, cx));
    row()
        .id(SharedString::from(format!("file {} {lead}", file.id)))
        .relative()
        .w_full()
        .gap(px(10.))
        .px(px(12.))
        .py(px(6.))
        .when(there, |line| {
            line.cursor_pointer()
                .hover(|line| line.bg(cx.paint().surface_hover))
                .on_click(move |_: &ClickEvent, window, cx| open_file(&opened, window, cx))
        })
        .child(symbol(icon).size(px(22.)))
        .child(
            column()
                .flex_1()
                .min_w_0()
                .child(div().truncate().child(name.clone()))
                .child(quiet(lead, cx).truncate()),
        )
        .children(saves)
}
fn save_button(file: &chat::message_get::File, cx: &App) -> AnyElement {
    let (saved, name) = (file.clone(), name_of(file, cx));
    icon_button(
        SharedString::from(format!("save {}", file.id)),
        "download",
        cx.text("chat.media.download"),
    )
    .small()
    .ghost()
    .on_click(move |_, window, cx| {
        cx.stop_propagation();
        save(&saved, window, cx);
    })
    .named(format!("save {name}"))
    .into_any_element()
}

/// A file as it stands in a message.
pub fn draw(
    file: &chat::message_get::File,
    access: Option<AnyElement>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let paint = cx.paint();
    let name = name_of(file, cx);
    let opened = file.clone();
    if let Some(path) = picture_of(file) {
        let shown = picture(&path, window, cx).map(|picture| {
            picture
                .max_w(px(360.))
                .max_h(px(280.))
                .object_fit(ObjectFit::Contain)
                .rounded(px(8.))
        });
        let waits = shown.is_none().then(|| {
            div()
                .w(px(240.))
                .h(px(160.))
                .rounded(px(8.))
                .bg(paint.surface_container)
        });
        return column()
            .id(SharedString::from(format!("picture {}", file.id)))
            .relative()
            .items_start()
            .gap(px(2.))
            .child(
                div()
                    .id("grow")
                    .cursor_pointer()
                    .children(shown)
                    .children(waits)
                    .on_click(move |_, window, cx| view_picture(&opened, window, cx)),
            )
            .child(
                row()
                    .gap(px(6.))
                    .child(quiet(name.clone(), cx))
                    .child(save_button(file, cx)),
            )
            .children(access)
            .named(format!("picture {name}"))
            .into_any_element();
    }
    let there = has(file);
    let saves = (there && is_upload(file)).then(|| save_button(file, cx));
    // The cover of a document, where Drive has drawn one.
    let cover = file
        .card
        .as_ref()
        .and_then(|card| card.cover.as_ref()?.image.clone());
    let cover = cover
        .and_then(|cover| picture(&cover, window, cx))
        .map(|cover| {
            div()
                .h(px(120.))
                .w_full()
                .overflow_hidden()
                .child(cover.w_full().object_fit(ObjectFit::Cover))
        });
    let shared = (file.shared.is_some() && access.is_none()).then(|| {
        chip(
            cx.text("chat.file.shared"),
            paint.surface_container_high,
            paint.on_surface_variant,
        )
    });
    column()
        .id(SharedString::from(format!("file {}", file.id)))
        .relative()
        .w(px(320.))
        .rounded(px(8.))
        .border_1()
        .border_color(paint.outline_variant)
        .overflow_hidden()
        .when(there, |card| {
            card.cursor_pointer()
                .hover(|card| card.bg(paint.surface_hover))
                .on_click(move |_, window, cx| open_file(&opened, window, cx))
        })
        .children(cover)
        .child(
            row()
                .gap(px(10.))
                .p(px(10.))
                .child(symbol(crate::attach::icon_of(&name)).size(px(24.)))
                .child(
                    column()
                        .flex_1()
                        .min_w_0()
                        .child(div().truncate().child(name.clone()))
                        .child(quiet(about(file, cx), cx))
                        .children(access),
                )
                .children(shared)
                .children(saves),
        )
        .named(format!("file {name}"))
        .into_any_element()
}
