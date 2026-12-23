//! Files of the Drive, for whatever attaches or links them: a list to search, out of which a person takes one or
//! several.

use crate::{
    look::Paints,
    parts::{Ask, Named, column, empty, failed, quiet, row, symbol, waiting_rows},
    when::When,
    workspace::{Calls, Loaded, Words},
};
use gpui::{
    App, AppContext, Context, Entity, IntoElement, ParentElement, Render, Role, SharedString,
    Styled, Subscription, Window, div, prelude::*, px,
};
use gpui_component::input::{Input, InputEvent, InputState};
use ows_api::drive::{FileSearch, FileSearchInput, file_search::File};
use std::time::Duration;

/// The symbol of a kind of file.
pub fn kind_symbol(kind: &str) -> &'static str {
    match kind {
        "folder" => "folder",
        "sheet" => "table",
        "doc" => "description",
        "slide" => "slideshow",
        "base" => "database",
        "board" => "draw",
        "form" => "ballot",
        "image" => "image",
        "video" => "movie",
        "audio" => "music_note",
        "pdf" => "picture_as_pdf",
        _ => "draft",
    }
}

struct Shelf {
    input: Entity<InputState>,
    found: Loaded<Vec<File>>,
    chosen: Vec<File>,
    many: bool,
    kinds: &'static [&'static str],
    without: Vec<String>,
    turn: usize,
    _heard: Subscription,
}

/// Asks for files of the Drive, the last ones that were changed first. `kinds` are the kinds it offers, every one but
/// folders where it is empty; `without` are the files that are there already.
pub fn ask_files<V: 'static>(
    title: impl Into<SharedString>,
    many: bool,
    kinds: &'static [&'static str],
    without: Vec<String>,
    window: &mut Window,
    cx: &mut Context<V>,
    then: impl Fn(&mut V, Vec<File>, &mut Window, &mut Context<V>) + 'static,
) {
    let shelf = cx.new(|cx| Shelf::new(many, kinds, without, window, cx));
    let (shown, view) = (shelf.clone(), cx.entity());
    Ask::new(title, cx.text("ui.choose")).width(560.).open(
        move |_, _| shown.clone().into_any_element(),
        move |window, cx| {
            let chosen = shelf.read(cx).chosen.clone();
            if !chosen.is_empty() {
                view.update(cx, |view, cx| then(view, chosen, window, cx));
            }
            true
        },
        window,
        cx,
    );
}

impl Shelf {
    fn new(
        many: bool,
        kinds: &'static [&'static str],
        without: Vec<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let hint = cx.text("ui.searchFiles");
        let input = cx.new(|cx| InputState::new(window, cx).placeholder(hint));
        let heard = cx.subscribe(&input, |this, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                this.look(cx);
            }
        });
        input.update(cx, |input, cx| input.focus(window, cx));
        let mut this = Self {
            input,
            found: Loaded::Waiting,
            chosen: vec![],
            many,
            kinds,
            without,
            turn: 0,
            _heard: heard,
        };
        this.look(cx);
        this
    }
    fn look(&mut self, cx: &mut Context<Self>) {
        self.turn += 1;
        let turn = self.turn;
        cx.spawn(async move |this, cx| {
            let pause = cx.background_executor().timer(Duration::from_millis(150));
            pause.await;
            let _ = this.update(cx, |this, cx| {
                if this.turn == turn {
                    this.read(turn, cx);
                }
            });
        })
        .detach();
    }
    fn read(&mut self, turn: usize, cx: &mut Context<Self>) {
        let words = self.input.read(cx).value().trim().to_owned();
        let input = FileSearchInput {
            q: Some(words).filter(|words| !words.is_empty()),
            r#type: (self.kinds.len() == 1).then(|| self.kinds[0].to_owned()),
            sort: Some("modifiedAt".into()),
            order: Some("desc".into()),
            limit: Some(40),
            ..Default::default()
        };
        cx.call::<FileSearch>(input, move |this, answer, _| {
            if this.turn != turn {
                return;
            }
            let (kinds, without) = (this.kinds, &this.without);
            let fits = |file: &File| {
                let kind = if kinds.is_empty() {
                    file.kind != "folder"
                } else {
                    kinds.contains(&file.kind.as_str())
                };
                kind && !without.contains(&file.id)
            };
            let files = answer.map(|answer| answer.files.into_iter().filter(fits).collect());
            this.found.take(files);
        });
    }
    fn take(&mut self, file: &File, cx: &mut Context<Self>) {
        let there = self.chosen.iter().position(|known| known.id == file.id);
        match there {
            Some(at) => {
                self.chosen.remove(at);
            }
            None => {
                if !self.many {
                    self.chosen.clear();
                }
                self.chosen.push(file.clone());
            }
        }
        cx.notify();
    }
    fn draw_file(&self, file: &File, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let paint = cx.paint();
        let on = self.chosen.iter().any(|known| known.id == file.id);
        let icon = if on { "check" } else { kind_symbol(&file.kind) };
        let taken = file.clone();
        row()
            .id(SharedString::from(format!("file {}", file.id)))
            .role(Role::CheckBox)
            .relative()
            .tab_index(0)
            .gap(px(10.))
            .px(px(10.))
            .h(px(36.))
            .flex_none()
            .rounded(px(6.))
            .cursor_pointer()
            .map(|row| {
                if on {
                    row.bg(paint.primary_container)
                        .text_color(paint.on_primary_container)
                } else {
                    row.hover(|row| row.bg(paint.surface_container))
                }
            })
            .child(symbol(icon).size(px(18.)))
            .child(div().flex_1().min_w_0().truncate().child(file.name.clone()))
            .child(quiet(cx.short(file.modified_at as i64), cx))
            .on_click(cx.listener(move |this, _, _, cx| this.take(&taken, cx)))
            .named(format!("file {}", file.name))
    }
}
impl Render for Shelf {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let list = match &self.found {
            Loaded::Waiting => waiting_rows(6).into_any_element(),
            Loaded::Failed(error) => {
                let again = cx.listener(|this, _, _, cx| this.look(cx));
                failed(error, again, cx).into_any_element()
            }
            Loaded::Ready(files) if files.is_empty() => {
                empty("search", cx.text("ui.noFiles"), None, cx).into_any_element()
            }
            Loaded::Ready(files) => {
                let files: Vec<_> = files.iter().map(|file| self.draw_file(file, cx)).collect();
                column().children(files).into_any_element()
            }
        };
        column()
            .gap(px(10.))
            .child(
                div()
                    .relative()
                    .child(Input::new(&self.input))
                    .named("find-file"),
            )
            .child(
                div()
                    .id("files")
                    .h(px(320.))
                    .overflow_y_scroll()
                    .child(list),
            )
    }
}

/// The name of a file on a line that opens it.
pub fn file_line(
    id: impl Into<gpui::ElementId>,
    icon: &str,
    name: impl Into<SharedString>,
    cx: &App,
) -> gpui::Stateful<gpui::Div> {
    let name = name.into();
    let paint = cx.paint();
    row()
        .id(id)
        .role(Role::Link)
        .relative()
        .tab_index(0)
        .gap(px(6.))
        .min_w_0()
        .max_w_full()
        .h(px(28.))
        .px(px(8.))
        .rounded(px(6.))
        .cursor_pointer()
        .bg(paint.surface_container)
        .hover(|line| line.bg(paint.surface_container_high))
        .child(symbol(icon).size(px(16.)))
        .child(div().min_w_0().truncate().child(name.clone()))
        .named(format!("open-file {name}"))
}
