//! Choosing something of Drive by its name.

use crate::attach::icon_of;
use gpui::{
    App, AppContext, Context, Entity, EventEmitter, IntoElement, ParentElement, Render,
    SharedString, Styled, Subscription, Window, div, prelude::*, px,
};
use gpui_component::{
    WindowExt,
    input::{Input, InputEvent, InputState},
    scroll::ScrollableElement,
};
use ows_ui::{
    Calls, Loaded, Named, Paints, Words,
    parts::{column, empty, failed, row, symbol, waiting},
};
use serde::Deserialize;
use serde_json::json;
use std::rc::Rc;

/// What was chosen.
#[derive(Clone, Debug)]
pub struct File {
    pub id: String,
    pub name: String,
    pub folder: bool,
}

/// Asks for one file, or a folder where `folders` says so.
pub fn ask(
    folders: bool,
    chosen: impl Fn(&File, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) {
    let search = cx.new(|cx| Search::new(folders, window, cx));
    let subscription = window.subscribe(&search, cx, move |_, file: &File, window, cx| {
        window.close_dialog(cx);
        chosen(file, window, cx);
    });
    let kept = Rc::new(subscription);
    window.open_dialog(cx, move |dialog, _, cx| {
        let _ = &kept;
        dialog
            .w(px(520.))
            .title(cx.text("chat.addFromDrive"))
            .child(search.clone())
    });
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
struct Hit {
    id: String,
    name: String,
    kind: String,
}
impl Hit {
    fn file(&self) -> File {
        File {
            id: self.id.clone(),
            name: self.name.clone(),
            folder: self.kind == "folder",
        }
    }
}
/// Files of Drive by their name, the last changed first.
struct Search {
    /// Folders are found too.
    folders: bool,
    input: Entity<InputState>,
    hits: Loaded<Vec<Hit>>,
    turn: usize,
    _typed: Subscription,
}
impl EventEmitter<File> for Search {}
impl Search {
    fn new(folders: bool, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let placeholder = cx.text("chat.searchDrive");
        let input = cx.new(|cx| InputState::new(window, cx).placeholder(placeholder));
        input.update(cx, |input, cx| input.focus(window, cx));
        let typed = cx.subscribe(&input, |this, _, event, cx| match event {
            InputEvent::Change => this.read(cx),
            InputEvent::PressEnter { .. } => {
                if let Loaded::Ready(hits) = &this.hits
                    && let Some(hit) = hits.first()
                {
                    cx.emit(hit.file());
                }
            }
            _ => {}
        });
        let mut this = Self {
            folders,
            input,
            hits: Loaded::Waiting,
            turn: 0,
            _typed: typed,
        };
        this.read(cx);
        this
    }
    fn read(&mut self, cx: &mut Context<Self>) {
        self.turn += 1;
        let (turn, query) = (self.turn, self.input.read(cx).value().trim().to_owned());
        let input = json!({ "query": query, "limit": 40, "sort": "modifiedAt", "order": "desc" });
        cx.work(
            move |api| api.call_value("drive.file.search", &input),
            move |this, answer, _| {
                if turn == this.turn {
                    this.hits = match answer {
                        Ok(found) => {
                            let hits = Vec::<Hit>::deserialize(&found["files"]).unwrap_or_default();
                            Loaded::Ready(
                                hits.into_iter()
                                    .filter(|hit| this.folders || hit.kind != "folder")
                                    .collect(),
                            )
                        }
                        Err(error) => Loaded::Failed(error),
                    };
                }
            },
        );
    }
}
impl Render for Search {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let body = match &self.hits {
            Loaded::Waiting => waiting(cx).into_any_element(),
            Loaded::Failed(error) => {
                failed(error, cx.listener(|this, _, _, cx| this.read(cx)), cx).into_any_element()
            }
            Loaded::Ready(hits) if hits.is_empty() => {
                empty("search", cx.text("chat.noResults"), None, cx).into_any_element()
            }
            Loaded::Ready(hits) => {
                let rows = hits.iter().map(|hit| {
                    let file = hit.file();
                    let icon = match hit.kind.as_str() {
                        "upload" => icon_of(&hit.name),
                        "folder" => "folder",
                        _ => "description",
                    };
                    row()
                        .id(SharedString::from(hit.id.clone()))
                        .relative()
                        .gap(px(10.))
                        .px(px(8.))
                        .h(px(36.))
                        .rounded(px(6.))
                        .cursor_pointer()
                        .hover(|line| line.bg(paint.surface_hover))
                        .child(symbol(icon).size(px(20.)))
                        .child(div().min_w_0().truncate().child(hit.name.clone()))
                        .on_click(cx.listener(move |_, _, _, cx| cx.emit(file.clone())))
                        .named(format!("drive {}", hit.name))
                });
                let rows: Vec<_> = rows.collect();
                column().children(rows).into_any_element()
            }
        };
        column()
            .gap(px(8.))
            .child(
                div()
                    .relative()
                    .child(Input::new(&self.input))
                    .named("drive-search"),
            )
            .child(div().h(px(320.)).overflow_y_scrollbar().child(body))
    }
}
