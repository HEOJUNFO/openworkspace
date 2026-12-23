//! Choosing files of Drive, or putting new ones there, for a mail.

use super::Hit;
use crate::reading::files;
use gpui::{AppContext, Context, Render, SharedString, Window, div, prelude::*, px};
use gpui_component::{
    button::Button,
    checkbox::Checkbox,
    input::{Input, InputEvent, InputState},
    scroll::ScrollableElement,
};
use ows_api::mail::{UploadPrepare, UploadPrepareInput};
use ows_client::transfer::{self, Destination, media_type};
use ows_ui::{
    Answer, Calls, Loaded, Named, Paints, Words, Workspace,
    files::choose,
    parts::{column, empty, failed, quiet, row, symbol, waiting},
};
use serde::Deserialize;
use serde_json::json;
use std::path::PathBuf;

/// Files of Drive by their name, the last changed first, and a way to send one there.
pub(super) struct Picker {
    mailbox: String,
    input: gpui::Entity<InputState>,
    hits: Loaded<Vec<Hit>>,
    pub(super) chosen: Vec<Hit>,
    sending: bool,
    problem: Option<SharedString>,
    turn: usize,
    _typed: gpui::Subscription,
}

impl Picker {
    pub(super) fn new(mailbox: String, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let hint = cx.text("mail.files.search");
        let input = cx.new(|cx| InputState::new(window, cx).placeholder(hint));
        input.update(cx, |input, cx| input.focus(window, cx));
        let typed = cx.subscribe(&input, |this, _, event, cx| {
            if let InputEvent::Change = event {
                this.read(cx);
            }
        });
        let mut this = Self {
            mailbox,
            input,
            hits: Loaded::Waiting,
            chosen: vec![],
            sending: false,
            problem: None,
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
            move |this, answer, cx| {
                if turn == this.turn {
                    let hits = answer.map(|found| {
                        let hits = Vec::<Hit>::deserialize(&found["files"]).unwrap_or_default();
                        hits.into_iter()
                            .filter(|hit| hit.kind != "folder")
                            .collect()
                    });
                    this.hits = match hits {
                        Ok(hits) => Loaded::Ready(hits),
                        Err(error) => Loaded::Failed(error),
                    };
                    cx.notify();
                }
            },
        );
    }
    fn turn(&mut self, hit: &Hit, cx: &mut Context<Self>) {
        match self.chosen.iter().position(|one| one.id == hit.id) {
            Some(at) => drop(self.chosen.remove(at)),
            None => self.chosen.push(hit.clone()),
        }
        cx.notify();
    }
    /// Sends files of this computer to the mailbox's folder in Drive. They are chosen once they are there.
    fn send(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        self.sending = true;
        self.problem = None;
        let input = UploadPrepareInput {
            mailbox: self.mailbox.clone(),
        };
        let send = move |api: ows_client::Api| -> Answer<Vec<Hit>> {
            let folder = api.call::<UploadPrepare>(&input)?.folder;
            let mut sent = vec![];
            for path in paths.iter().filter(|path| path.is_file()) {
                let name = path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned();
                let to = Destination {
                    name: Some(name.clone()),
                    folder: Some(folder.clone()),
                    media_type: media_type(&name).map(str::to_owned),
                    file: None,
                    ..Destination::default()
                };
                if let Some(id) = transfer::upload(&api, path, &to, |_, _| true)? {
                    let kind = "upload".to_owned();
                    sent.push(Hit { id, name, kind });
                }
            }
            Ok(sent)
        };
        // A large file takes long: it has a thread of its own.
        let api = Workspace::of(cx).api.clone();
        let sent = ows_ui::work::apart(move || send(api));
        cx.spawn(async move |this, cx| {
            let Ok(answer) = sent.await else { return };
            let _ = this.update(cx, |this, cx| {
                this.sending = false;
                match answer {
                    Ok(sent) => {
                        this.chosen.extend(sent);
                        this.read(cx);
                    }
                    Err(error) => this.problem = Some(cx.problem(&error)),
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
}

impl Render for Picker {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let hover = cx.paint().surface_hover;
        let body = match &self.hits {
            Loaded::Waiting => waiting(cx).into_any_element(),
            Loaded::Failed(error) => {
                failed(error, cx.listener(|this, _, _, cx| this.read(cx)), cx).into_any_element()
            }
            Loaded::Ready(hits) if hits.is_empty() => {
                empty("search", cx.text("mail.files.noneFound"), None, cx).into_any_element()
            }
            Loaded::Ready(hits) => {
                let rows = hits.iter().map(|hit| {
                    let chosen = self.chosen.iter().any(|one| one.id == hit.id);
                    let icon = match hit.kind.as_str() {
                        "upload" => files::icon("", &hit.name),
                        _ => "description",
                    };
                    let this_one = hit.clone();
                    row()
                        .id(SharedString::from(hit.id.clone()))
                        .relative()
                        .flex_none()
                        .gap(px(10.))
                        .px(px(8.))
                        .h(px(36.))
                        .rounded(px(6.))
                        .cursor_pointer()
                        .hover(|line| line.bg(hover))
                        .child(
                            Checkbox::new(SharedString::from(format!("tick {}", hit.id)))
                                .checked(chosen),
                        )
                        .child(symbol(icon).size(px(20.)))
                        .child(div().min_w_0().truncate().child(hit.name.clone()))
                        .on_click(cx.listener(move |this, _, _, cx| this.turn(&this_one, cx)))
                        .named(format!("drive {}", hit.name))
                });
                let rows: Vec<_> = rows.collect();
                column().children(rows).into_any_element()
            }
        };
        let sending = self.sending;
        let upload = Button::new("upload-to-drive")
            .loading(sending)
            .label(cx.text(if sending {
                "mail.files.sending"
            } else {
                "mail.files.upload"
            }))
            .on_click(cx.listener(|_, _, window, cx| {
                choose(true, window, cx, |this: &mut Self, paths, _, cx| {
                    this.send(paths, cx)
                });
            }))
            .named("upload-to-drive");
        let chosen = (!self.chosen.is_empty()).then(|| {
            let names: Vec<_> = self.chosen.iter().map(|one| one.name.as_str()).collect();
            let count = [("count", (names.len() as i64).into())];
            let words = cx.text_with("mail.files.chosen", &count);
            quiet(format!("{words}: {}", names.join(", ")), cx)
                .truncate()
                .named("drive-chosen")
        });
        let problem = self.problem.clone();
        column()
            .gap(px(8.))
            .child(
                row()
                    .gap(px(8.))
                    .child(
                        div()
                            .relative()
                            .flex_1()
                            .child(Input::new(&self.input))
                            .named("drive-search"),
                    )
                    .child(upload),
            )
            .child(div().h(px(300.)).overflow_y_scrollbar().child(body))
            .children(chosen)
            .children(problem.map(|problem| div().text_color(cx.paint().error).child(problem)))
    }
}
