//! Files on their way into a question: chosen, pasted, dropped, or taken from Drive. They are sent to the workspace
//! at once, into the conversation's own folder of the person's Drive, and the question waits for them.

use crate::{composer::Composer, drive};
use gpui::{
    AnyElement, Context, Image, IntoElement, ParentElement, Styled, Window, div, prelude::*, px,
    relative,
};
use ows_api::copilot;
use ows_client::{
    CallError,
    transfer::{self, Destination, media_type},
};
use ows_ui::{
    Answer, Calls, Named, Paints, When, Words, Workspace, files,
    parts::{column, icon_button, quiet, row, symbol, toast_note, toast_problem},
    when, work,
};
use serde_json::Value;
use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering::Relaxed},
    },
    time::Duration,
};

/// As many as one question carries.
pub const MOST: usize = 10;

/// A file of the workspace, by what the person knows it by.
#[derive(Clone, Debug, PartialEq)]
pub struct File {
    pub id: String,
    pub name: String,
    pub kind: String,
}

#[derive(Default)]
struct Progress {
    done: AtomicU64,
    total: AtomicU64,
    stop: AtomicBool,
}
enum Step {
    Going(Arc<Progress>),
    There(String),
    Failed(CallError),
}
pub struct Attached {
    key: u64,
    name: String,
    kind: String,
    /// Where it lies on this computer. One from Drive has none.
    path: Option<PathBuf>,
    size: u64,
    step: Step,
}
impl Attached {
    /// One that is in the workspace already.
    pub fn there(file: File) -> Self {
        Self {
            key: key(),
            name: file.name,
            kind: file.kind,
            path: None,
            size: 0,
            step: Step::There(file.id),
        }
    }
    pub fn ready(&self) -> Option<File> {
        let Step::There(id) = &self.step else {
            return None;
        };
        Some(File {
            id: id.clone(),
            name: self.name.clone(),
            kind: self.kind.clone(),
        })
    }
}
impl Drop for Attached {
    fn drop(&mut self) {
        if let Step::Going(progress) = &self.step {
            progress.stop.store(true, Relaxed);
        }
    }
}
fn key() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Relaxed)
}

/// The icon of a file, by its kind in Drive and the end of its name.
pub fn icon_of(name: &str, kind: &str) -> &'static str {
    let end = name.rsplit('.').next().unwrap_or_default().to_lowercase();
    match (kind, end.as_str()) {
        ("folder", _) => "folder",
        ("sheet", _) | (_, "xlsx" | "xls" | "csv") => "table_chart",
        ("slide", _) | (_, "pptx" | "ppt") => "slideshow",
        ("doc", _) | (_, "docx" | "doc" | "md" | "txt") => "description",
        (_, "png" | "jpg" | "jpeg" | "gif" | "webp" | "svg") => "image",
        (_, "pdf") => "picture_as_pdf",
        _ => "draft",
    }
}

impl Composer {
    pub fn ask_files(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        files::choose(true, window, cx, Self::attach);
    }

    /// Files of Drive, chosen in a dialog.
    pub fn ask_drive(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let view = cx.entity().downgrade();
        let room = MOST.saturating_sub(self.files.len());
        drive::choose(
            room,
            move |files, window, cx| {
                _ = view.update(cx, |this, cx| this.take_files(files, window, cx));
            },
            window,
            cx,
        );
    }

    pub fn take_files(&mut self, files: Vec<File>, window: &mut Window, cx: &mut Context<Self>) {
        for file in files {
            let known = |one: &Attached| one.ready().is_some_and(|one| one.id == file.id);
            if self.files.len() < MOST && !self.files.iter().any(known) {
                self.files.push(Attached::there(file));
            }
        }
        self.focus(window, cx);
        cx.notify();
    }

    /// A file of Drive by its id, where another app's page leads here to ask about it.
    pub fn take_file(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let path = format!("/workspace-api/files/{id}");
        cx.work_in(
            window,
            move |api| api.get::<Value>(&path),
            |this, answer: Answer<Value>, window, cx| match answer {
                Ok(file) => {
                    let text = |name: &str| file[name].as_str().unwrap_or_default().to_owned();
                    let file = File {
                        id: text("id"),
                        name: text("name"),
                        kind: text("kind"),
                    };
                    this.take_files(vec![file], window, cx);
                }
                Err(error) => toast_problem(&error, window, cx),
            },
        );
    }

    pub fn attach(&mut self, paths: Vec<PathBuf>, window: &mut Window, cx: &mut Context<Self>) {
        let named = paths.into_iter().filter(|path| path.is_file()).map(|path| {
            let name = path.file_name().unwrap_or_default();
            (name.to_string_lossy().into_owned(), path)
        });
        let named = named.collect();
        self.add_files(named, window, cx);
    }

    /// Pictures from the clipboard have no file yet. Answers how many there were.
    pub fn attach_pictures(
        &mut self,
        pictures: &[Image],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> usize {
        let folder = std::env::temp_dir().join("open-workspace-pasted");
        let label = cx.text("copilot.attachments.pastedImage");
        let stamp = cx.clock().now().strftime("%Y-%m-%d %H.%M.%S").to_string();
        let named = pictures.iter().enumerate().filter_map(|(at, picture)| {
            let end = picture.format().extension();
            let more = if at > 0 {
                format!(" ({})", at + 1)
            } else {
                String::new()
            };
            let name = format!("{label} {stamp}{more}.{end}");
            let path = folder.join(format!("{}-{name}", key()));
            std::fs::create_dir_all(&folder).ok()?;
            std::fs::write(&path, picture.bytes()).ok()?;
            Some((name, path))
        });
        let named: Vec<_> = named.collect();
        let count = named.len();
        self.add_files(named, window, cx);
        count
    }

    fn add_files(
        &mut self,
        files: Vec<(String, PathBuf)>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if files.is_empty() {
            return;
        }
        if let Some(why) = self.closed_to_files(cx) {
            return toast_note(why, window, cx);
        }
        let room = MOST - self.files.len().min(MOST);
        if files.len() > room {
            let most = [("max", MOST.into())];
            toast_note(
                cx.text_with("copilot.attachments.maxTrimmed", &most),
                window,
                cx,
            );
        }
        for (name, path) in files.into_iter().take(room) {
            let size = path.metadata().map_or(0, |about| about.len());
            let mut file = Attached {
                key: key(),
                name,
                kind: "upload".into(),
                path: Some(path),
                size,
                step: Step::Going(Arc::default()),
            };
            self.start_file(&mut file, cx);
            self.files.push(file);
        }
        self.focus(window, cx);
        cx.notify();
    }

    fn start_file(&self, file: &mut Attached, cx: &mut Context<Self>) {
        let Some(path) = file.path.clone() else {
            return;
        };
        let progress: Arc<Progress> = Arc::default();
        file.step = Step::Going(progress.clone());
        let api = Workspace::of(cx).api.clone();
        let (name, place) = (file.name.clone(), self.place.clone());
        let input = copilot::UploadPrepareInput {
            conversation: self.session.clone(),
        };
        let job = work::apart(move || -> Answer<Option<String>> {
            // The first file of a new conversation gives it its id, and the others wait for that.
            let folder = {
                let mut place = place.lock().unwrap();
                if place.is_none() {
                    *place = Some(api.call::<copilot::UploadPrepare>(&input)?);
                }
                place.as_ref().map(|place| place.folder.clone())
            };
            let to = Destination {
                media_type: media_type(&name).map(str::to_owned),
                name: Some(name),
                folder,
                ..Destination::default()
            };
            transfer::upload(&api, &path, &to, |done, total| {
                progress.done.store(done, Relaxed);
                progress.total.store(total, Relaxed);
                !progress.stop.load(Relaxed)
            })
        });
        let key = file.key;
        cx.spawn(async move |this, cx| {
            let answer = job.await;
            this.update(cx, |this, cx| {
                if let Some(file) = this.files.iter_mut().find(|file| file.key == key) {
                    file.step = match answer {
                        Ok(Ok(Some(id))) => Step::There(id),
                        Ok(Err(error)) => Step::Failed(error),
                        _ => Step::Failed(CallError::Unreadable(String::new())),
                    };
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        // How far it is changes on another thread.
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(200))
                    .await;
                let goes = this.update(cx, |this, cx| {
                    cx.notify();
                    let mut files = this.files.iter();
                    files.any(|file| file.key == key && matches!(file.step, Step::Going(_)))
                });
                if !matches!(goes, Ok(true)) {
                    return;
                }
            }
        })
        .detach();
    }

    fn retry_file(&mut self, key: u64, cx: &mut Context<Self>) {
        let Some(at) = self.files.iter().position(|file| file.key == key) else {
            return;
        };
        let mut file = self.files.remove(at);
        self.start_file(&mut file, cx);
        self.files.insert(at, file);
        cx.notify();
    }

    /// The files of the question, with how far each one is.
    pub fn attached(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.files.is_empty() {
            return None;
        }
        let paint = cx.paint();
        let shown = self.files.iter().map(|file| {
            let (key, name) = (file.key, file.name.clone());
            let named = [("name", (&name).into())];
            let away = icon_button(
                ("take-out", key),
                "close",
                cx.text_with("copilot.attachments.remove", &named),
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.files.retain(|file| file.key != key);
                cx.notify();
            }))
            .named(format!("take-out {name}"));
            let (lead, share, again) = match &file.step {
                Step::Going(progress) => {
                    let total = progress.total.load(Relaxed).max(1);
                    let share = progress.done.load(Relaxed) as f32 / total as f32;
                    (cx.text("copilot.attachments.uploading"), Some(share), None)
                }
                Step::There(_) if file.size > 0 => {
                    (when::size(file.size as i64).into(), None, None)
                }
                Step::There(_) => (cx.text("copilot.attachments.file"), None, None),
                Step::Failed(error) => {
                    let words = cx.text("copilot.attachments.retry");
                    let again = icon_button(("again", key), "refresh", words)
                        .on_click(cx.listener(move |this, _, _, cx| this.retry_file(key, cx)));
                    let again = again.named(format!("again {name}"));
                    (cx.problem(error), None, Some(again))
                }
            };
            let failed = again.is_some();
            let words = column()
                .flex_1()
                .min_w_0()
                .child(div().truncate().child(name.clone()))
                .child(
                    quiet(lead, cx)
                        .truncate()
                        .when(failed, |lead| lead.text_color(paint.error)),
                );
            let bar = share.map(|share| {
                let whole = div().absolute().left_0().right_0().bottom_0().h(px(2.));
                whole.child(div().h_full().w(relative(share)).bg(paint.primary))
            });
            let edge = if failed {
                paint.error
            } else {
                paint.outline_variant
            };
            row()
                .relative()
                .overflow_hidden()
                .w(px(220.))
                .gap(px(8.))
                .pl(px(10.))
                .py(px(4.))
                .border_1()
                .border_color(edge)
                .rounded(px(8.))
                .child(symbol(icon_of(&name, &file.kind)).size(px(20.)))
                .child(words)
                .children(again)
                .child(away)
                .children(bar)
                .named(match &file.step {
                    Step::There(_) => format!("attached {name}"),
                    Step::Going(_) => format!("sending {name}"),
                    Step::Failed(_) => format!("failed {name}"),
                })
        });
        let shown: Vec<_> = shown.collect();
        let strip = row().flex_wrap().gap(px(6.)).p(px(4.)).children(shown);
        Some(strip.into_any_element())
    }
}
