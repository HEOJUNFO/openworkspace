//! The files in messages of a call: a picture as it is, everything else as a card. Being in the call gives no access
//! to them, and what the person may not open says so.

use gpui::{
    AnyElement, App, Context, Entity, Img, IntoElement, ObjectFit, ParentElement, Pixels,
    SharedString, Styled, Window, div, prelude::*, px,
};
use gpui_component::{Sizable, WindowExt};
use ows_api::drive::{FileList, FileListInput, file_list::File};
use ows_client::transfer::{self, media_type};
use ows_ui::{
    Calls, Named, Paints, Route, Words, Workspace, files, open,
    parts::{column, icon_button, quiet, row, symbol, toast, toast_problem, waiting},
    picture::picture,
    work,
};
use std::collections::HashMap;

/// A picture as large as its place lets the whole of it be. A picture takes the shape of its content unless it is given
/// another, and would stand out of its place and be cut off.
fn whole(picture: Img, width: Pixels, height: Pixels) -> Img {
    picture
        .w(width)
        .h(height)
        .aspect_ratio(width / height)
        .object_fit(ObjectFit::Contain)
}

/// The files that were asked for. One the person may not open, or that is gone, is `None`.
#[derive(Default)]
pub struct Files {
    known: HashMap<String, Option<File>>,
    asked: Vec<String>,
}

impl Files {
    /// Asks for those that are not known. One that could not be opened may be shared by now, and is asked for again.
    pub fn want(&mut self, ids: impl IntoIterator<Item = String>, cx: &mut Context<Self>) {
        let there = |id: &String| matches!(self.known.get(id), Some(Some(_)));
        let new = ids.into_iter();
        let new: Vec<_> = new
            .filter(|id| !there(id) && !self.asked.contains(id))
            .collect();
        if new.is_empty() {
            return;
        }
        self.asked.extend(new.iter().cloned());
        cx.call::<FileList>(FileListInput::default(), move |this, answer, _| {
            this.asked.retain(|id| !new.contains(id));
            let Ok(files) = answer else { return };
            for id in new {
                let file = files.iter().find(|file| file.id == id).cloned();
                this.known.insert(id, file);
            }
        });
    }

    /// Nothing while it is being asked.
    pub fn get(&self, id: &str) -> Option<&Option<File>> {
        self.known.get(id)
    }

    /// Saves a file on this computer, where the person says.
    fn save(&mut self, id: String, name: &str, window: &mut Window, cx: &mut Context<Self>) {
        let api = Workspace::of(cx).api.clone();
        files::place(name, window, cx, move |_, to, window, cx| {
            let saved = work::aside(move || {
                transfer::download(&api, &transfer::content_of(&id), &to, |_, _| true)
            });
            cx.spawn_in(window, async move |_, cx| {
                let Ok(answer) = saved.await else { return };
                let _ = cx.update(|window, cx| match answer {
                    Ok(_) => toast(cx.text("meet.call.fileSaved"), window, cx),
                    Err(error) => toast_problem(&error, window, cx),
                });
            })
            .detach();
        });
    }
}

pub fn icon_of(name: &str) -> &'static str {
    match media_type(name).and_then(|kind| kind.split('/').next()) {
        Some("image") => "image",
        Some("video") => "movie",
        Some("audio") => "graphic_eq",
        _ => "description",
    }
}
fn is_upload(file: &File) -> bool {
    file.kind == "upload"
}
fn is_picture(file: &File) -> bool {
    is_upload(file) && icon_of(&file.name) == "image"
}

/// A picture as large as the window allows.
fn grow(id: &str, name: &str, window: &mut Window, cx: &mut App) {
    let (id, name) = (id.to_owned(), SharedString::from(name.to_owned()));
    let stage = window.viewport_size();
    let (width, height) = (stage.width * 0.8, stage.height * 0.68);
    window.open_dialog(cx, move |dialog, window, cx| {
        let shown = picture(&transfer::content_of(&id), window, cx);
        let shown = match shown {
            Some(picture) => whole(picture, width, height).into_any_element(),
            None => waiting(cx).into_any_element(),
        };
        dialog.w(width + px(48.)).title(name.clone()).child(
            div()
                .relative()
                .w(width)
                .h(height)
                .child(shown)
                .named("picture-viewer"),
        )
    });
}

fn save_button(files: &Entity<Files>, file: &File, cx: &App) -> AnyElement {
    let (files, id, name) = (files.clone(), file.id.clone(), file.name.clone());
    let button = icon_button(
        SharedString::from(format!("save {id}")),
        "download",
        cx.text("meet.call.saveFile"),
    );
    let button = button
        .small()
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            files.update(cx, |files, cx| files.save(id.clone(), &name, window, cx));
        })
        .named(format!("save {}", file.name));
    div().relative().child(button).into_any_element()
}

/// A file as it stands in a message.
pub fn draw(
    files: &Entity<Files>,
    file: Option<&File>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let paint = cx.paint();
    let frame = || {
        row()
            .relative()
            .w_full()
            .gap(px(10.))
            .p(px(10.))
            .rounded(px(8.))
            .border_1()
            .border_color(paint.outline_variant)
    };
    let Some(file) = file else {
        return frame()
            .child(symbol("lock").size(px(20.)))
            .child(quiet(cx.text("meet.files.restricted"), cx))
            .named("file-shut")
            .into_any_element();
    };
    let (id, name) = (file.id.clone(), SharedString::from(file.name.clone()));
    let saves = is_upload(file).then(|| save_button(files, file, cx));
    if is_picture(file) {
        let shown = picture(&transfer::content_of(&id), window, cx);
        // The same place for a picture of any shape, also before it is there.
        let (width, height) = (px(240.), px(160.));
        let shown = shown.map(|shown| whole(shown, width, height));
        let shown = div()
            .w(width)
            .h(height)
            .overflow_hidden()
            .rounded(px(8.))
            .bg(paint.surface_container)
            .children(shown);
        let grown = name.clone();
        return column()
            .items_start()
            .gap(px(2.))
            .child(
                div()
                    .id(SharedString::from(format!("picture {id}")))
                    .relative()
                    .cursor_pointer()
                    .child(shown)
                    .on_click(move |_, window, cx| grow(&id, &grown, window, cx))
                    .named(format!("picture {name}")),
            )
            .child(
                row()
                    .max_w_full()
                    .gap(px(6.))
                    .child(quiet(name, cx).truncate())
                    .children(saves),
            )
            .into_any_element();
    }
    let route = Route::of(["file", &id]);
    let kind = (!is_upload(file)).then(|| cx.text("meet.call.document"));
    frame()
        .id(SharedString::from(format!("file {id}")))
        .cursor_pointer()
        .hover(|card| card.bg(paint.surface_hover))
        .on_click(move |_, window, cx| open(route.clone(), window, cx))
        .child(symbol(icon_of(&file.name)).size(px(22.)))
        .child(
            column()
                .flex_1()
                .min_w_0()
                .child(div().truncate().child(name.clone()))
                .children(kind.map(|kind| quiet(kind, cx))),
        )
        .children(saves)
        .named(format!("file {name}"))
        .into_any_element()
}
