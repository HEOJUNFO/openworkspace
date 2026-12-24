//! Files on their way into a message of the call: chosen, pasted or dropped. They are sent to the call's folder at
//! once, and the message goes when they are there.

use super::chat::Chat;
use gpui::{Context, Div, Image, IntoElement, ParentElement, Styled, Window, div, prelude::*, px};
use ows_api::{
    drive::{FileTrash, FileTrashInput},
    meet::{UploadPrepare, UploadPrepareInput},
};
use ows_client::{
    CallError,
    transfer::{self, Destination, media_type},
};
use ows_ui::{
    Answer, Calls, Named, Paints, Words, Workspace, files,
    parts::{column, icon_button, quiet, row, symbol, toast},
    when, work,
};
use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering::Relaxed},
    },
    time::Duration,
};

/// As many as one message of a call carries.
const MOST: usize = 20;
const PULSE: Duration = Duration::from_millis(200);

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
    path: PathBuf,
    size: u64,
    step: Step,
}
impl Attached {
    /// Its id, once the workspace has it.
    pub fn there(&self) -> Option<&str> {
        match &self.step {
            Step::There(id) => Some(id),
            _ => None,
        }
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

impl Chat {
    pub(super) fn ask_files(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        files::choose(true, window, cx, Self::attach);
    }

    pub(super) fn attach(
        &mut self,
        paths: Vec<PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let paths = paths.into_iter().filter(|path| path.is_file());
        let named = paths.map(|path| {
            let name = path.file_name().unwrap_or_default();
            (name.to_string_lossy().into_owned(), path)
        });
        self.add(named.collect(), window, cx);
    }

    /// Pictures on the clipboard have no file yet. Answers how many there were.
    pub(super) fn attach_pictures(
        &mut self,
        pictures: &[Image],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> usize {
        let folder = std::env::temp_dir().join("open-workspace-pasted");
        let label = cx.text("meet.call.pastedPicture");
        let named = pictures.iter().filter_map(|picture| {
            let key = key();
            let name = format!("{label} {key}.{}", picture.format().extension());
            let path = folder.join(format!("{key}-{name}"));
            std::fs::create_dir_all(&folder).ok()?;
            std::fs::write(&path, picture.bytes()).ok()?;
            Some((name, path))
        });
        let named: Vec<_> = named.collect();
        let count = named.len();
        self.add(named, window, cx);
        count
    }

    fn add(&mut self, files: Vec<(String, PathBuf)>, window: &mut Window, cx: &mut Context<Self>) {
        if self.attached.len() + files.len() > MOST {
            let most = [("max", MOST.into())];
            return toast(cx.text_with("meet.call.tooManyFiles", &most), window, cx);
        }
        for (name, path) in files {
            let size = path.metadata().map_or(0, |about| about.len());
            let mut file = Attached {
                key: key(),
                name,
                path,
                size,
                step: Step::Going(Arc::default()),
            };
            self.start(&mut file, cx);
            self.attached.push(file);
        }
        cx.notify();
    }

    fn start(&self, file: &mut Attached, cx: &mut Context<Self>) {
        let progress: Arc<Progress> = Arc::default();
        file.step = Step::Going(progress.clone());
        let api = Workspace::of(cx).api.clone();
        let call = self.call(cx);
        let (key, name, path) = (file.key, file.name.clone(), file.path.clone());
        let sent = work::apart(move || -> Answer<Option<String>> {
            let folder = api.call::<UploadPrepare>(&UploadPrepareInput { call })?;
            let to = Destination {
                media_type: media_type(&name).map(str::to_owned),
                name: Some(name),
                folder: Some(folder.folder),
                ..Destination::default()
            };
            transfer::upload(&api, &path, &to, |done, total| {
                progress.done.store(done, Relaxed);
                progress.total.store(total, Relaxed);
                !progress.stop.load(Relaxed)
            })
        });
        cx.spawn(async move |chat, cx| {
            let answer = sent.await;
            let _ = chat.update(cx, |chat, cx| {
                let file = chat.attached.iter_mut().find(|file| file.key == key);
                match (file, answer) {
                    (Some(file), Ok(Ok(Some(id)))) => file.step = Step::There(id),
                    (Some(file), Ok(Err(error))) => file.step = Step::Failed(error),
                    (Some(file), _) => {
                        file.step = Step::Failed(CallError::Unreadable(String::new()));
                    }
                    // It was taken out of the message just as it arrived.
                    (None, Ok(Ok(Some(id)))) => discard(id, cx),
                    (None, _) => {}
                }
                cx.notify();
            });
        })
        .detach();
        // How far it is changes on another thread.
        cx.spawn(async move |chat, cx| {
            loop {
                cx.background_executor().timer(PULSE).await;
                let goes = chat.update(cx, |chat, cx| {
                    cx.notify();
                    let mut files = chat.attached.iter();
                    files.any(|file| file.key == key && matches!(file.step, Step::Going(_)))
                });
                if !matches!(goes, Ok(true)) {
                    return;
                }
            }
        })
        .detach();
    }

    fn retry(&mut self, key: u64, cx: &mut Context<Self>) {
        let Some(at) = self.attached.iter().position(|file| file.key == key) else {
            return;
        };
        let mut file = self.attached.remove(at);
        self.start(&mut file, cx);
        self.attached.insert(at, file);
        cx.notify();
    }

    fn take_out(&mut self, key: u64, cx: &mut Context<Self>) {
        let Some(at) = self.attached.iter().position(|file| file.key == key) else {
            return;
        };
        let file = self.attached.remove(at);
        // It was sent for this message alone.
        if let Some(id) = file.there() {
            discard(id.to_owned(), cx);
        }
        cx.notify();
    }

    /// The files of the message that is being written, with how far each one is.
    pub(super) fn draw_attached(&self, cx: &mut Context<Self>) -> Option<Div> {
        let paint = cx.paint();
        let shown = self.attached.iter().map(|file| {
            let (key, name) = (file.key, file.name.clone());
            let named = [("name", (&name).into())];
            let away = cx.text_with("meet.call.removeFile", &named);
            let away = icon_button(("take-out", key), "close", away)
                .on_click(cx.listener(move |chat, _, _, cx| chat.take_out(key, cx)))
                .named(format!("take-out {name}"));
            let (lead, share, again) = match &file.step {
                Step::Going(progress) => {
                    let total = progress.total.load(Relaxed).max(1);
                    let share = progress.done.load(Relaxed) as f32 / total as f32;
                    (cx.text("meet.call.uploading"), Some(share), None)
                }
                Step::There(_) => (when::size(file.size as i64).into(), None, None),
                Step::Failed(error) => {
                    let words = cx.text_with("meet.call.retryFile", &named);
                    let again = icon_button(("again", key), "refresh", words)
                        .on_click(cx.listener(move |chat, _, _, cx| chat.retry(key, cx)))
                        .named(format!("again {name}"));
                    (cx.problem(error), None, Some(div().relative().child(again)))
                }
            };
            let failed = again.is_some();
            let edge = if failed {
                paint.error
            } else {
                paint.outline_variant
            };
            let words = column()
                .flex_1()
                .min_w_0()
                .child(div().truncate().child(name.clone()))
                .child(
                    quiet(lead, cx)
                        .truncate()
                        .text_size(px(12.))
                        .when(failed, |lead| lead.text_color(paint.error)),
                );
            let bar = share.map(|share| {
                let whole = div().absolute().left_0().right_0().bottom_0().h(px(2.));
                whole.child(div().h_full().w(gpui::relative(share)).bg(paint.primary))
            });
            let state = match &file.step {
                Step::There(_) => "attached",
                Step::Going(_) => "sending",
                Step::Failed(_) => "failed",
            };
            row()
                .relative()
                .overflow_hidden()
                .w_full()
                .gap(px(8.))
                .pl(px(8.))
                .py(px(4.))
                .border_1()
                .border_color(edge)
                .rounded(px(8.))
                .child(symbol(super::files::icon_of(&name)).size(px(20.)))
                .child(words)
                .children(again)
                .child(div().relative().child(away))
                .children(bar)
                .named(format!("{state} {name}"))
                .into_any_element()
        });
        let shown: Vec<_> = shown.collect();
        (!shown.is_empty()).then(|| column().gap(px(6.)).children(shown))
    }
}

/// What was sent for a message that does not carry it goes to Trash.
fn discard(id: String, cx: &mut Context<Chat>) {
    cx.call::<FileTrash>(FileTrashInput { id }, |_, _, _| {});
}
