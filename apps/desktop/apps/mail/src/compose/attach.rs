//! What goes with a mail: files of this computer, chosen, dropped or pasted, and pictures among the words.

use super::Composer;
use crate::known::{Attachment, NewFile};
use crate::{list, reading::files};
use base64::{Engine, engine::general_purpose::STANDARD};
use gpui::{Context, Div, Image, Window, div, prelude::*, px};
use ows_client::transfer::media_type;
use ows_ui::{
    Calls, Named, Paints, When, Words,
    files::choose,
    parts::{column, icon_button, quiet, row, symbol},
    when::size,
};
use std::{
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering::Relaxed},
};

/// The largest picture that is put among the words. A larger one is a file.
const INLINE: u64 = 1024 * 1024;
const PICTURES: [&str; 5] = [
    "image/png",
    "image/jpeg",
    "image/gif",
    "image/webp",
    "image/bmp",
];

/// A file of the mail.
pub struct File {
    pub key: u64,
    pub name: String,
    pub kind: String,
    pub size: i64,
    /// Its name in the mailbox, once the draft is kept there.
    pub blob: Option<String>,
    /// What is in it, until then. A file that is being read has neither.
    content: Option<String>,
}
impl File {
    fn new(name: String, size: i64) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        Self {
            key: NEXT.fetch_add(1, Relaxed),
            kind: media_type(&name)
                .unwrap_or("application/octet-stream")
                .to_owned(),
            name,
            size,
            blob: None,
            content: None,
        }
    }
    pub fn kept(file: Attachment) -> Self {
        Self {
            kind: file.r#type,
            blob: Some(file.blob_id),
            ..Self::new(file.name, file.size)
        }
    }
    pub fn keep(&mut self, kept: &Attachment) {
        self.blob = Some(kept.blob_id.clone());
        self.content = None;
    }
    pub fn is_read(&self) -> bool {
        self.blob.is_none() && self.content.is_none()
    }
    pub fn to_send(&self) -> Option<NewFile> {
        Some(NewFile {
            content: self.content.clone()?,
            name: self.name.clone(),
            r#type: Some(self.kind.clone()),
        })
    }
}

fn name_of(path: &Path) -> String {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

impl Composer {
    pub(super) fn ask_files(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        choose(true, window, cx, Self::attach);
    }
    pub(super) fn attach(&mut self, paths: Vec<PathBuf>, _: &mut Window, cx: &mut Context<Self>) {
        self.problem = None;
        for path in paths.into_iter().filter(|path| path.is_file()) {
            let size = path.metadata().map_or(0, |about| about.len()) as i64;
            if !self.has_room(size, cx) {
                break;
            }
            let read = move || std::fs::read(&path).map(|bytes| (name_of(&path), bytes));
            self.add(size, read, cx);
        }
        cx.notify();
    }
    /// Whether that much more still goes with it. Says so when it does not.
    pub(super) fn has_room(&mut self, more: i64, cx: &mut Context<Self>) -> bool {
        let limit = self.limit();
        let had: i64 = self.files.iter().map(|file| file.size).sum();
        if had + more <= limit {
            return true;
        }
        let given = [("megabytes", (limit / 1024 / 1024).into())];
        self.problem = Some(cx.text_with("mail.compose.tooLarge", &given));
        cx.notify();
        false
    }
    /// Reads a file aside. The draft is kept once it is there.
    fn add(
        &mut self,
        size: i64,
        read: impl FnOnce() -> std::io::Result<(String, Vec<u8>)> + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        let file = File::new(String::new(), size);
        let key = file.key;
        self.files.push(file);
        cx.work(
            move |_| read().map(|(name, bytes)| (name, bytes.len() as i64, STANDARD.encode(bytes))),
            move |this, answer, cx| {
                let Some(at) = this.files.iter().position(|file| file.key == key) else {
                    return;
                };
                match answer {
                    Ok((name, size, content)) => {
                        let mut file = File::new(name, size);
                        file.key = key;
                        file.content = Some(content);
                        this.files[at] = file;
                        this.touch(cx);
                    }
                    Err(error) => {
                        this.files.remove(at);
                        this.problem = Some(error.to_string().into());
                    }
                }
                cx.notify();
            },
        );
    }

    /// Pictures from the clipboard: small ones among the words, others as files.
    pub(super) fn paste(
        &mut self,
        pictures: &[Image],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let stamp = cx.clock().now().strftime("%Y-%m-%d %H.%M.%S").to_string();
        for (at, picture) in pictures.iter().enumerate() {
            let end = picture.format().extension();
            let name = match at {
                0 => format!("{stamp}.{end}"),
                _ => format!("{stamp} ({at}).{end}"),
            };
            let bytes = picture.bytes().to_vec();
            self.put_picture(name, bytes, window, cx);
        }
    }
    pub(super) fn ask_pictures(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        choose(true, window, cx, |this: &mut Self, paths, window, cx| {
            this.problem = None;
            for path in paths {
                let name = name_of(&path);
                if !media_type(&name).is_some_and(|kind| PICTURES.contains(&kind)) {
                    this.problem = Some(cx.text("mail.compose.photoInvalid"));
                    continue;
                }
                match std::fs::read(&path) {
                    Ok(bytes) => this.put_picture(name, bytes, window, cx),
                    Err(error) => this.problem = Some(error.to_string().into()),
                }
            }
            cx.notify();
        });
    }
    fn put_picture(
        &mut self,
        name: String,
        bytes: Vec<u8>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let kind = media_type(&name).filter(|kind| PICTURES.contains(kind));
        let size = bytes.len() as i64;
        match kind.filter(|_| bytes.len() as u64 <= INLINE && self.merge.is_none()) {
            Some(kind) => {
                let data = format!("{kind};base64,{}", STANDARD.encode(bytes));
                self.editor.update(cx, |editor, cx| {
                    editor.insert_picture(&name, &data, window, cx);
                });
            }
            None if self.has_room(size, cx) => self.add(size, move || Ok((name, bytes)), cx),
            None => {}
        }
    }

    /// A file that was read elsewhere, such as the copy of one in Drive.
    pub(super) fn add_read(
        &mut self,
        name: String,
        kind: Option<String>,
        bytes: &[u8],
        cx: &mut Context<Self>,
    ) {
        let mut file = File::new(name, bytes.len() as i64);
        file.kind = kind.unwrap_or(file.kind);
        file.content = Some(STANDARD.encode(bytes));
        self.files.push(file);
        self.touch(cx);
    }
    fn take_out(&mut self, key: u64, cx: &mut Context<Self>) {
        self.files.retain(|file| file.key != key);
        self.touch(cx);
    }

    /// The files and the whole messages that go with it.
    pub(super) fn draw_files(&self, cx: &mut Context<Self>) -> Option<Div> {
        if self.files.is_empty() && self.messages.is_empty() {
            return None;
        }
        let files = self.files.iter().map(|file| {
            let key = file.key;
            let name = if file.name.is_empty() {
                cx.text("mail.compose.attaching").to_string()
            } else {
                file.name.clone()
            };
            let away = icon_button(
                ("take-out", key),
                "close",
                cx.text_with("mail.compose.removeFile", &[("name", (&name).into())]),
            )
            .on_click(cx.listener(move |this, _, _, cx| this.take_out(key, cx)))
            .named(format!("take-out {name}"));
            let icon = files::icon(&file.kind, &file.name);
            chip(icon, &name, size(file.size), cx)
                .child(away)
                .named(format!("attached {name}"))
        });
        let files: Vec<_> = files.collect();
        let messages = self.messages.iter().enumerate().map(|(at, (_, subject))| {
            let subject = list::subject(subject, cx).to_string();
            let named = [("subject", (&subject).into())];
            let name = cx
                .text_with("mail.compose.attachedMessage", &named)
                .to_string();
            let away = icon_button(
                ("take-message", at),
                "close",
                cx.text_with("mail.compose.removeFile", &[("name", (&name).into())]),
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.messages.remove(at);
                this.touch(cx);
            }))
            .named(format!("take-out {name}"));
            let kind = cx.text("mail.compose.attachment").to_string();
            chip("mail", &name, kind, cx)
                .child(away)
                .named(format!("attached {name}"))
        });
        let messages: Vec<_> = messages.collect();
        Some(
            row()
                .flex_wrap()
                .gap(px(8.))
                .children(files)
                .children(messages),
        )
    }
}

pub(super) fn chip(icon: &str, name: &str, about: String, cx: &gpui::App) -> Div {
    let words = column()
        .flex_1()
        .min_w_0()
        .child(div().truncate().child(name.to_owned()))
        .child(quiet(about, cx).truncate().text_size(px(12.)));
    row()
        .relative()
        .w(px(240.))
        .gap(px(8.))
        .pl(px(10.))
        .pr(px(4.))
        .py(px(4.))
        .rounded(px(8.))
        .bg(cx.paint().surface_container)
        .child(symbol(icon).size(px(20.)))
        .child(words)
}
