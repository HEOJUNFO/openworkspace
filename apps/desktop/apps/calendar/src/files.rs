//! What is attached to an event: files of the Drive that are there, and notes that are made for it.

use crate::{form::Form, words::offer};
use gpui::{
    AppContext, Context, Div, Entity, Render, SharedString, Subscription, Window, div, prelude::*,
    px,
};
use gpui_component::{
    Disableable, Sizable,
    button::ButtonVariants,
    input::{Input, InputEvent, InputState},
};
use ows_api::{
    drive::{FileSearch, FileSearchInput, file_search::File},
    office::{DocumentCreate, DocumentCreateInput},
};
use ows_ui::{
    Calls, Loaded, Named, Paints, Route, When, Words, open,
    parts::{Ask, column, empty, failed, icon_button, quiet, row, symbol, waiting_rows},
};
use std::time::Duration;

/// Chooses files by their name. The last ones that were changed stand there first.
struct Files {
    input: Entity<InputState>,
    found: Loaded<Vec<File>>,
    chosen: Vec<(String, String)>,
    without: Vec<String>,
    turn: usize,
    _heard: Subscription,
}
impl Files {
    fn new(without: Vec<String>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let hint = cx.text("calendar.files.search");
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
            limit: Some(20),
            ..Default::default()
        };
        cx.call::<FileSearch>(input, move |this, answer, _| {
            if this.turn == turn {
                this.found.take(answer.map(|answer| {
                    let files = answer.files.into_iter();
                    files.filter(|file| file.kind != "folder").collect()
                }));
            }
        });
    }
    fn draw_file(&self, file: &File, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let paint = cx.paint();
        let on = self.chosen.iter().any(|(id, _)| *id == file.id);
        let there = self.without.contains(&file.id);
        let (id, name) = (file.id.clone(), file.name.clone());
        row()
            .id(SharedString::from(format!("file {}", file.id)))
            .role(gpui::Role::CheckBox)
            .relative()
            .tab_index(0)
            .gap(px(10.))
            .px(px(10.))
            .h(px(38.))
            .rounded(px(6.))
            .cursor_pointer()
            .when(on, |row| {
                row.bg(paint.primary_container)
                    .text_color(paint.on_primary_container)
            })
            .when(!on, |row| row.hover(|row| row.bg(paint.surface_container)))
            .when(there, |row| row.opacity(0.5))
            .child(symbol(if on { "check" } else { "description" }).size(px(18.)))
            .child(div().flex_1().truncate().child(file.name.clone()))
            .child(quiet(cx.clock().long(file.modified_at as i64), cx))
            .when(!there, |row| {
                row.on_click(cx.listener(move |this, _, _, cx| {
                    let at = this.chosen.iter().position(|(known, _)| *known == id);
                    match at {
                        Some(at) => {
                            this.chosen.remove(at);
                        }
                        None => this.chosen.push((id.clone(), name.clone())),
                    }
                    cx.notify();
                }))
            })
            .named(format!("file {}", file.name))
    }
}
impl Render for Files {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let list = match &self.found {
            Loaded::Waiting => waiting_rows(5).into_any_element(),
            Loaded::Failed(error) => {
                let again = cx.listener(|this, _, _, cx| this.look(cx));
                failed(error, again, cx).into_any_element()
            }
            Loaded::Ready(files) if files.is_empty() => {
                empty("search", cx.text("calendar.files.none"), None, cx).into_any_element()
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

impl Form {
    fn ask_files(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let without = self.files.iter().map(|(id, _)| id.clone()).collect();
        let files = cx.new(|cx| Files::new(without, window, cx));
        let (shown, this) = (files.clone(), cx.entity());
        Ask::new(
            cx.text("calendar.attachFile"),
            cx.text("calendar.schedule.add"),
        )
        .width(520.)
        .open(
            move |_, _| shown.clone().into_any_element(),
            move |_, cx| {
                let chosen = files.read(cx).chosen.clone();
                this.update(cx, |this, cx| {
                    let chosen = chosen.into_iter();
                    this.files.extend(chosen.map(|(id, name)| (id, Some(name))));
                    cx.notify();
                });
                true
            },
            window,
            cx,
        );
    }
    /// A document for the notes of the meeting, beside the files that are attached.
    fn make_notes(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let title = self.title.read(cx).value().trim().to_owned();
        let title = if title.is_empty() {
            cx.text("calendar.noTitle").to_string()
        } else {
            title
        };
        let name = cx.text_with("calendar.notesTitle", &[("title", title.as_str().into())]);
        let input = DocumentCreateInput {
            kind: "doc".into(),
            name: name.to_string(),
            ..Default::default()
        };
        self.saving = true;
        cx.call_in::<DocumentCreate>(window, input, |this, answer, _, cx| {
            this.saving = false;
            match answer {
                Ok(made) => this.files.push((made.id, Some(made.name))),
                Err(error) => this.problem = Some(cx.problem(&error)),
            }
        });
        cx.notify();
    }

    pub(crate) fn draw_files(&self, cx: &mut Context<Self>) -> Option<Div> {
        let services = &self.services;
        if !services.drive && self.files.is_empty() {
            return None;
        }
        let paint = cx.paint();
        let files: Vec<_> = self
            .files
            .iter()
            .enumerate()
            .map(|(at, (id, name))| {
                let name = name
                    .clone()
                    .map_or_else(|| cx.text("calendar.openAttachment"), Into::into);
                let route = Route::of(["file", id.as_str()]);
                row()
                    .relative()
                    .gap(px(6.))
                    .h(px(30.))
                    .pl(px(8.))
                    .rounded(px(6.))
                    .bg(paint.surface_container)
                    .child(symbol("description").size(px(16.)))
                    .child(
                        div()
                            .id(("attached", at))
                            .max_w(px(260.))
                            .truncate()
                            .cursor_pointer()
                            .child(name.clone())
                            .on_click(move |_, window, cx| open(route.clone(), window, cx)),
                    )
                    .child(
                        icon_button(("detach", at), "close", cx.text("ui.remove"))
                            .xsmall()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.files.remove(at);
                                cx.notify();
                            }))
                            .named(format!("detach {at}")),
                    )
                    .named(format!("attached {name}"))
            })
            .collect();
        Some(
            column()
                .gap(px(6.))
                .child(
                    row()
                        .flex_wrap()
                        .gap(px(8.))
                        .children(services.documents.then(|| {
                            offer(
                                "make-notes",
                                "description",
                                cx.text("calendar.meetingNotes"),
                            )
                            .disabled(self.saving)
                            .on_click(
                                cx.listener(|this, _, window, cx| this.make_notes(window, cx)),
                            )
                            .named("make-notes")
                        }))
                        .children(services.drive.then(|| {
                            offer("attach", "add", cx.text("calendar.attachFile"))
                                .ghost()
                                .on_click(
                                    cx.listener(|this, _, window, cx| this.ask_files(window, cx)),
                                )
                                .named("attach")
                        })),
                )
                .children(files),
        )
    }
}
