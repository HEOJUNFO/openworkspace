//! A file of a message, looked at in the window: a picture, a text, or a message in the message.

use super::{VIEWED, Wanted};
use crate::reading::letter::{Letter, Over, Source, draw_over};
use crate::{body::draw, list, pages::Key};
use base64::{Engine, engine::general_purpose::STANDARD};
use gpui::{
    AnyElement, App, AppContext, Context, Div, Entity, IntoElement, Render, SharedString,
    Subscription, Window, div, prelude::*, px,
};
use gpui_component::{Sizable, button::Button, scroll::ScrollableElement};
use ows_api::mail::{AttachmentPreview, AttachmentPreviewInput, AttachmentPreviewOutput};
use ows_ui::{
    Calls, Loaded, Named, Paints, When, Words, Workspace,
    parts::{column, failed, field, icon_button, quiet, row, symbol, waiting},
    picture::picture,
    prose::Prose,
    when,
};

/// As much of a text is shown as the page shows.
const SHOWN: usize = 2 * 1024 * 1024;

/// What a file holds, as far as it can be shown here.
enum Content {
    Plain(Plain),
    Message(Box<Attached>),
    /// Only the computer's own viewer shows it.
    Outside,
    Nothing,
}

enum Plain {
    Picture(SharedString),
    /// Its beginning, and whether there is more.
    Text(SharedString, bool),
}

struct Attached {
    head: AttachmentPreviewOutput,
    letter: Entity<Letter>,
    _over: Subscription,
}

pub(super) struct Look {
    file: Wanted,
    content: Loaded<Content>,
    over: Option<SharedString>,
}

impl Look {
    pub(super) fn new(file: Wanted, cx: &mut Context<Self>) -> Self {
        let mut this = Self {
            file,
            content: Loaded::Waiting,
            over: None,
        };
        this.read(cx);
        this
    }

    fn read(&mut self, cx: &mut Context<Self>) {
        let file = self.file.clone();
        self.content = Loaded::Waiting;
        if file.is_message() && file.part.is_none() {
            return self.read_message(cx);
        }
        if VIEWED.contains(&file.extension().as_str()) {
            self.content = Loaded::Ready(Content::Outside);
            return;
        }
        let pictured = draw::address(&file.kind, "").is_some();
        if !pictured && !file.is_text() {
            self.content = Loaded::Ready(Content::Nothing);
            return;
        }
        cx.work(
            move |api| {
                let (kind, bytes) = file.get(&api)?;
                if let Some(address) = draw::address(&kind, &STANDARD.encode(&bytes)) {
                    return Ok(Plain::Picture(address));
                }
                let cut = bytes.len() > SHOWN;
                let text = String::from_utf8_lossy(&bytes[..bytes.len().min(SHOWN)]);
                let text = SharedString::from(text.into_owned());
                Ok(Plain::Text(text, cut))
            },
            |this, answer, cx| {
                this.content.take(answer.map(Content::Plain));
                cx.notify();
            },
        );
    }

    fn read_message(&mut self, cx: &mut Context<Self>) {
        let input = AttachmentPreviewInput {
            mailbox: self.file.mailbox.clone(),
            message: self.file.message.clone(),
            attachment: self.file.attachment.clone(),
        };
        cx.call::<AttachmentPreview>(input, |this, answer, cx| {
            this.content.take(answer.map(|mut head| {
                let source = Source {
                    mailbox: this.file.mailbox.clone(),
                    message: this.file.message.clone(),
                    attachment: Some(this.file.attachment.clone()),
                };
                let (html, text) = (head.html.take(), std::mem::take(&mut head.text));
                let letter = cx.new(|_| Letter::new(source, html, text, head.remote));
                let over = cx.subscribe(&letter, |this: &mut Self, _, over: &Over, cx| {
                    this.over = over.0.clone();
                    cx.notify();
                });
                Content::Message(Box::new(Attached {
                    head,
                    letter,
                    _over: over,
                }))
            }));
        });
    }

    fn draw_message(&self, message: &Attached, cx: &App) -> Div {
        let head = &message.head;
        let to: Vec<_> = head.to.iter().chain(&head.cc).cloned().collect();
        let key: Key = (self.file.mailbox.clone(), self.file.message.clone());
        let parts = head.attachments.iter().map(|part| {
            let wanted = Wanted {
                mailbox: key.0.clone(),
                message: key.1.clone(),
                attachment: self.file.attachment.clone(),
                part: Some(part.part.clone()),
                name: part.name.clone(),
                kind: part.r#type.to_lowercase(),
            };
            let given = [("name", (&part.name).into())];
            row()
                .relative()
                .gap(px(8.))
                .child(symbol(wanted.icon()).size(px(20.)))
                .child(div().min_w_0().truncate().child(part.name.clone()))
                .child(quiet(when::size(part.size), cx))
                .child(
                    icon_button(
                        SharedString::from(format!("part {}", part.part)),
                        "download",
                        cx.text_with("mail.web.download", &given),
                    )
                    .on_click(move |_, window, cx| wanted.save(window, cx)),
                )
                .named(format!("part {}", part.name))
        });
        let parts: Vec<_> = parts.collect();
        column()
            .gap(px(12.))
            .child(
                column()
                    .gap(px(4.))
                    .child(
                        div()
                            .text_size(px(18.))
                            .child(list::subject(&head.subject, cx)),
                    )
                    .child(field(cx.text("mail.web.from"), head.from.clone(), cx))
                    .child(field(cx.text("mail.web.to"), to.join(", "), cx))
                    .children(
                        head.date
                            .map(|at| field(cx.text("mail.read.date"), cx.long(at), cx)),
                    ),
            )
            .child(message.letter.clone())
            .children((!parts.is_empty()).then(|| column().gap(px(4.)).children(parts)))
    }
}

impl Render for Look {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let nothing = |icon, text: &str, cx: &App| {
            column()
                .size_full()
                .items_center()
                .justify_center()
                .gap(px(12.))
                .child(
                    symbol(icon)
                        .size(px(56.))
                        .text_color(paint.on_surface_variant),
                )
                .child(cx.text(text))
        };
        let inside: AnyElement = match &self.content {
            Loaded::Waiting => waiting(cx).into_any_element(),
            Loaded::Failed(error) => {
                failed(error, cx.listener(|this, _, _, cx| this.read(cx)), cx).into_any_element()
            }
            Loaded::Ready(Content::Plain(Plain::Picture(address))) => div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .children(
                    picture(address, window, cx).map(|picture| picture.max_w_full().max_h_full()),
                )
                .into_any_element(),
            Loaded::Ready(Content::Plain(Plain::Text(text, cut))) => column()
                .id("text")
                .size_full()
                .overflow_y_scrollbar()
                .child(
                    div()
                        .p(px(12.))
                        .text_size(px(13.))
                        .child(Prose::new("file-text", text.clone())),
                )
                .children(cut.then(|| quiet(cx.text("mail.files.textTruncated"), cx)))
                .into_any_element(),
            Loaded::Ready(Content::Message(message)) => div()
                .id("attached")
                .size_full()
                .overflow_y_scrollbar()
                .child(self.draw_message(message, cx))
                .into_any_element(),
            Loaded::Ready(Content::Outside) => {
                let open = Button::new("file-view")
                    .icon(symbol("open_in_new").size(px(18.)))
                    .label(cx.text("mail.files.view"))
                    .on_click(cx.listener(|this, _, window, cx| this.file.view(window, cx)))
                    .named("file-view");
                nothing(self.file.icon(), "mail.files.outside", cx)
                    .child(open)
                    .into_any_element()
            }
            Loaded::Ready(Content::Nothing) => {
                nothing(self.file.icon(), "mail.files.noPreview", cx).into_any_element()
            }
        };
        let button = |name, icon, text, act: fn(&Wanted, &Window, &App)| {
            Button::new(name)
                .small()
                .outline()
                .icon(symbol(icon).size(px(16.)))
                .label(cx.text(text))
                .on_click(cx.listener(move |this, _, window, cx| act(&this.file, window, cx)))
                .named(name)
        };
        let has_drive = Workspace::of(cx).has("drive");
        column()
            .relative()
            .size_full()
            .gap(px(12.))
            .child(div().flex_1().min_h_0().w_full().child(inside))
            .child(
                row()
                    .gap(px(8.))
                    .child(button(
                        "look-save",
                        "download",
                        "mail.files.save",
                        Wanted::save,
                    ))
                    .children(has_drive.then(|| {
                        button(
                            "look-drive",
                            "drive_file_move",
                            "mail.files.toDrive",
                            Wanted::to_drive,
                        )
                    })),
            )
            .children(self.over.as_ref().map(|link| draw_over(link, cx)))
            .named("look")
    }
}
