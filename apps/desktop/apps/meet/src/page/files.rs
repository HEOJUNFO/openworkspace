//! The files of a meeting or a call. Being in a meeting gives no access to them: what the person may not open says so.

use super::parts::section;
use gpui::{
    Context, IntoElement, ParentElement, Render, Role, SharedString, Styled, Window, div,
    prelude::*, px,
};
use ows_api::drive::{FileList, FileListInput, file_list::File};
use ows_ui::{
    Calls, Loaded, Named, Paints, Route, Words, open,
    parts::{column, quiet, row, symbol},
};

pub struct FileCards {
    ids: Vec<String>,
    title: &'static str,
    files: Loaded<Vec<File>>,
}

impl FileCards {
    pub fn new(title: &'static str) -> Self {
        Self {
            ids: vec![],
            title,
            files: Loaded::Waiting,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.ids.is_empty()
    }

    pub fn show(&mut self, ids: Vec<String>, cx: &mut Context<Self>) {
        if ids == self.ids {
            return;
        }
        self.ids = ids;
        let input = FileListInput::default();
        cx.read::<FileList>("", input, |this, answer, _| {
            this.files.take(answer.map(|files| {
                let named = files.into_iter();
                named.filter(|file| this.ids.contains(&file.id)).collect()
            }));
        });
    }
}

fn icon_of(kind: &str) -> &'static str {
    match kind {
        "doc" => "description",
        "sheet" => "table_chart",
        "slide" | "slides" => "slideshow",
        "image" => "image",
        "video" => "movie",
        "audio" => "graphic_eq",
        "folder" => "folder",
        _ => "draft",
    }
}

impl Render for FileCards {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let known = self.files.ready().filter(|_| !self.ids.is_empty());
        let cards = known.into_iter().flat_map(|files| {
            self.ids.iter().map(|id| {
                let card = row()
                    .id(SharedString::from(id.clone()))
                    .relative()
                    .gap(px(10.))
                    .p(px(10.))
                    .rounded(px(8.))
                    .border_1()
                    .border_color(paint.outline_variant);
                let Some(file) = files.iter().find(|file| file.id == *id) else {
                    return card
                        .child(symbol("lock").size(px(18.)))
                        .child(quiet(cx.text("meet.files.restricted"), cx));
                };
                let route = Route::of(["file", id]);
                card.role(Role::Link)
                    .cursor_pointer()
                    .hover(|card| card.bg(paint.surface_container))
                    .child(symbol(icon_of(&file.kind)).size(px(18.)))
                    .child(div().min_w_0().truncate().child(file.name.clone()))
                    .on_click(move |_, window, cx| open(route.clone(), window, cx))
                    .named(format!("file {}", file.name))
            })
        });
        let cards: Vec<_> = cards.collect();
        let title = (!cards.is_empty()).then(|| section(cx.text(self.title)));
        let hint = (!cards.is_empty()).then(|| quiet(cx.text("meet.info.files"), cx));
        column()
            .gap(px(6.))
            .children(title)
            .children(cards)
            .children(hint)
    }
}
