//! Old mail that is brought in from a file. Bringing it from another server asks for the password there, which the
//! page takes.

use super::wrong;
use crate::known::Job;
use gpui::{
    AppContext, Context, Div, Entity, IntoElement, Render, SharedString, Window, div, prelude::*,
    px,
};
use gpui_component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
    input::{Input, InputState, Textarea, TextareaState},
    scroll::ScrollableElement,
};
use ows_api::mail::{
    ImportPersonalJobCancel, ImportPersonalJobCancelInput, ImportPersonalJobList,
    ImportPersonalJobListInput, ImportPersonalJobListOutput, ImportPersonalJobStart,
    ImportPersonalJobStartInput,
};
use ows_ui::{
    Calls, Loaded, Named, Paints, Route, Words, files,
    parts::{banner, chip, column, failed, field, quiet, row, symbol, waiting},
    pick::choice_button,
    workspace::open_in_browser,
};
use std::path::PathBuf;

/// As much of a file as one request carries.
const MOST: u64 = 20 * 1024 * 1024;

pub struct Imports {
    mailbox: String,
    known: Loaded<ImportPersonalJobListOutput>,
    /// `mbox` or `eml`.
    kind: &'static str,
    folder: Entity<InputState>,
    pasted: Entity<TextareaState>,
    /// The file that is chosen, with what it holds.
    file: Option<(String, String)>,
    busy: bool,
    said: Option<SharedString>,
    problem: Option<SharedString>,
    _follows: gpui::Subscription,
}
impl Imports {
    pub fn new(mailbox: String, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let this = Self {
            mailbox,
            known: Loaded::Waiting,
            kind: "mbox",
            folder: cx.new(|cx| InputState::new(window, cx).default_value("INBOX")),
            pasted: cx.new(|cx| TextareaState::new(window, cx)),
            file: None,
            busy: false,
            said: None,
            problem: None,
            _follows: cx.follow(&["mail.import."], |this, cx| this.read(cx)),
        };
        this.read(cx);
        this
    }
    fn read(&self, cx: &mut Context<Self>) {
        cx.call::<ImportPersonalJobList>(ImportPersonalJobListInput {}, |this, answer, cx| {
            this.known.take(answer);
            cx.notify();
        });
    }
    fn choose(&mut self, paths: Vec<PathBuf>, _: &mut Window, cx: &mut Context<Self>) {
        let Some(path) = paths.into_iter().next() else {
            return;
        };
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        if path.metadata().is_ok_and(|about| about.len() > MOST) {
            let most = [("megabytes", ((MOST / 1024 / 1024) as i64).into())];
            self.problem = Some(cx.text_with("mail.import.tooLarge", &most));
            return cx.notify();
        }
        match std::fs::read(&path) {
            Ok(bytes) => {
                let ends = name.to_lowercase();
                self.kind = if ends.ends_with(".eml") {
                    "eml"
                } else {
                    "mbox"
                };
                self.file = Some((name, String::from_utf8_lossy(&bytes).into_owned()));
                self.problem = None;
            }
            Err(error) => self.problem = Some(error.to_string().into()),
        }
        cx.notify();
    }
    fn start(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let content = match &self.file {
            Some((_, content)) => content.clone(),
            None => self.pasted.read(cx).value().to_string(),
        };
        if content.trim().is_empty() || self.busy {
            self.problem = Some(cx.text("mail.import.nothing"));
            return cx.notify();
        }
        self.busy = true;
        self.said = None;
        self.problem = None;
        let folder = self.folder.read(cx).value().trim().to_owned();
        let input = ImportPersonalJobStartInput {
            content: Some(content),
            source_kind: self.kind.to_owned(),
            target_address: self.mailbox.clone(),
            target_folder: Some(if folder.is_empty() {
                "INBOX".into()
            } else {
                folder
            }),
            ..Default::default()
        };
        cx.call_in::<ImportPersonalJobStart>(window, input, |this, answer, window, cx| {
            this.busy = false;
            match answer {
                Ok(job) => {
                    let done = [
                        ("copied", job.messages_copied.into()),
                        ("skipped", job.messages_skipped.into()),
                    ];
                    this.said = Some(cx.text_with("mail.import.personal.done", &done));
                    this.file = None;
                    this.pasted
                        .update(cx, |pasted, cx| pasted.set_value("", window, cx));
                    this.read(cx);
                }
                Err(error) => this.problem = Some(cx.problem(&error)),
            }
            cx.notify();
        });
        cx.notify();
    }
    fn cancel(&mut self, job: String, cx: &mut Context<Self>) {
        let input = ImportPersonalJobCancelInput { job_id: job };
        cx.call::<ImportPersonalJobCancel>(input, |this, answer, cx| {
            if let Err(error) = answer {
                this.problem = Some(cx.problem(&error));
            }
            this.read(cx);
        });
    }

    fn draw_job(&self, job: &Job, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let state = cx.text(&format!("mail.import.jobState.{}", job.state));
        let sums = [
            ("completed", job.completed_items.into()),
            ("total", job.total_items.into()),
            ("copied", job.messages_copied.into()),
            ("skipped", job.messages_skipped.into()),
            ("failed", job.messages_failed.into()),
        ];
        let goes = matches!(job.state.as_str(), "queued" | "running");
        let cancel = goes.then(|| {
            let id = job.id.clone();
            Button::new(SharedString::from(format!("cancel {id}")))
                .small()
                .ghost()
                .label(cx.text("mail.import.cancel"))
                .on_click(cx.listener(move |this, _, _, cx| this.cancel(id.clone(), cx)))
        });
        let items = job.items.iter().flatten();
        let folders = items.flat_map(|item| &item.folders).map(|folder| {
            let words = format!(
                "{}: {} / {}",
                folder.target_folder, folder.copied, folder.total
            );
            chip(words, paint.surface_container_high, paint.on_surface)
        });
        let folders: Vec<_> = folders.collect();
        column()
            .relative()
            .gap(px(4.))
            .p(px(10.))
            .rounded(px(8.))
            .bg(paint.surface_container)
            .child(
                row()
                    .gap(px(8.))
                    .child(div().min_w_0().truncate().child(job.name.clone()))
                    .child(chip(state, paint.surface_container_high, paint.on_surface))
                    .child(div().flex_1())
                    .children(cancel),
            )
            .child(quiet(cx.text_with("mail.import.wizard.summary", &sums), cx))
            .child(row().flex_wrap().gap(px(6.)).children(folders))
            .named(format!("import {}", job.state))
    }
}
impl Render for Imports {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let known = match &self.known {
            Loaded::Waiting => return column().child(waiting(cx)),
            Loaded::Failed(error) => {
                let again = cx.listener(|this: &mut Self, _, _, cx| this.read(cx));
                return column().child(failed(error, again, cx));
            }
            Loaded::Ready(known) => known.clone(),
        };
        let shut = (!known.enabled)
            .then(|| banner("info", cx.text("mail.import.personalUnavailable"), cx));
        let off = self.busy;
        let view = cx.entity();
        let kinds = ["mbox", "eml"]
            .map(|kind| (kind, cx.text(&format!("mail.import.personal.kind.{kind}"))));
        let kind = choice_button(
            "import-kind",
            &self.kind,
            kinds.into(),
            move |kind, _, cx| {
                view.update(cx, |this, cx| {
                    this.kind = kind;
                    cx.notify();
                });
            },
        );
        let choose = Button::new("import-file")
            .outline()
            .disabled(off)
            .icon(symbol("upload_file").size(px(18.)))
            .label(cx.text("mail.import.personal.uploadFile"))
            .on_click(
                cx.listener(|_, _, window, cx| files::choose(false, window, cx, Self::choose)),
            )
            .named("import-file");
        let file = self
            .file
            .as_ref()
            .map(|(name, _)| quiet(name.clone(), cx).min_w_0().truncate());
        let start = Button::new("import-start")
            .primary()
            .loading(self.busy)
            .disabled(off)
            .label(cx.text("mail.import.start"))
            .on_click(cx.listener(|this, _, window, cx| this.start(window, cx)))
            .named("import-start");
        let server = Button::new("import-server")
            .ghost()
            .icon(symbol("open_in_new").size(px(18.)))
            .label(cx.text("mail.import.fromServer"))
            .on_click(|_, _, cx| open_in_browser(&Route::of(["mail"]), cx))
            .named("import-server");
        let folder = div()
            .relative()
            .child(Input::new(&self.folder).disabled(off))
            .named("import-folder");
        let pasted = self.file.is_none().then(|| {
            let area = Textarea::new(&self.pasted).h(px(90.)).disabled(off);
            let area = div().relative().child(area).named("import-content");
            field(cx.text("mail.import.personal.archiveContent"), area, cx)
        });
        let address = [("address", (&self.mailbox).into())];
        let jobs: Vec<_> = known
            .jobs
            .iter()
            .map(|job| self.draw_job(job, cx))
            .collect();
        let said = self
            .said
            .clone()
            .map(|said| div().relative().child(said).named("import-said"));
        // Where the administrator allows no import, only the reason and what was imported before are shown.
        let form = known.enabled.then(|| {
            column()
                .gap(px(12.))
                .child(field(
                    cx.text("mail.import.personal.sourceKind"),
                    row().child(kind),
                    cx,
                ))
                .child(field(
                    cx.text("mail.import.personal.targetFolder"),
                    folder,
                    cx,
                ))
                .child(row().gap(px(8.)).child(choose).children(file))
                .children(pasted)
                .child(row().gap(px(8.)).child(start).child(server))
        });
        let inside = column()
            .gap(px(12.))
            .child(quiet(cx.text_with("mail.import.toPersonal", &address), cx))
            .children(shut)
            .children(form)
            .children(said)
            .children(wrong(self.problem.clone(), cx))
            .children(jobs);
        column().child(div().max_h(px(520.)).overflow_y_scrollbar().child(inside))
    }
}
