//! What a message says: its text as it was laid out, or as far as text can carry it, with the pictures that came with
//! it. Pictures from elsewhere stay there until the reader asks, for asking tells the sender that the mail was read.

use crate::body::{
    self, Body, TooComplex,
    draw::{self, Pictures, Shown},
};
use crate::known::{Attachment, Message};
use gpui::{
    App, Context, Div, EventEmitter, IntoElement, Render, SharedString, Window, div, prelude::*, px,
};
use gpui_component::{Disableable, Sizable, WindowExt, button::Button};
use ows_api::mail::{AttachmentGet, AttachmentGetInput, RemoteGet, RemoteGetInput};
use ows_ui::{
    Calls, Named, Paints, Words,
    parts::{banner, column, quiet, toast_problem},
};
use ows_web::WebText;
use std::rc::Rc;

/// Which message a letter is of, or which one attached to it.
#[derive(Clone, Default, PartialEq)]
pub struct Source {
    pub mailbox: String,
    pub message: String,
    pub attachment: Option<String>,
}

/// The link under the mouse, for whoever shows the letter to say where it leads.
pub struct Over(pub Option<SharedString>);

#[derive(Clone, Copy, PartialEq)]
enum Remote {
    /// So many were left out.
    Held(i64),
    Asked,
    Here {
        missing: usize,
    },
}

pub struct Letter {
    source: Source,
    html: Option<String>,
    text: String,
    /// The body as it was laid out, or why that takes more than text.
    laid: Option<Result<Rc<Body>, TooComplex>>,
    /// What is shown where the layout cannot be, and of a message that is plain text.
    plain: Rc<Body>,
    pictures: Pictures,
    remote: Remote,
    quoted: bool,
    whole: bool,
}
impl EventEmitter<Over> for Letter {}

impl Letter {
    pub fn of(mailbox: &str, message: &Message, cx: &mut Context<Self>) -> Self {
        let source = Source {
            mailbox: mailbox.into(),
            message: message.id.clone(),
            attachment: None,
        };
        let remote = message.remote.unwrap_or(0);
        let mut this = Self::new(source, message.html.clone(), message.text.clone(), remote);
        // The files of the workspace stand under the letter as cards: their links at its end say nothing more.
        let links: Vec<&str> = message
            .cards
            .iter()
            .flatten()
            .map(|card| card.link.as_str())
            .collect();
        if let Some(Ok(body)) = &this.laid
            && !links.is_empty()
        {
            let body = Body::clone(body).without_links(&links);
            this.laid = Some(Ok(Rc::new(body)));
        }
        this.get_pictures(&message.attachments, cx);
        this
    }

    pub fn new(source: Source, html: Option<String>, text: String, remote: i64) -> Self {
        let written = html.as_deref().filter(|html| !html.trim().is_empty());
        let laid = written.map(|html| body::simple(html).map(Rc::new));
        let plain = match (&laid, written) {
            (Some(Err(_)), Some(html)) => body::readable(html),
            _ => body::plain(&text),
        };
        Self {
            source,
            laid,
            plain: Rc::new(plain),
            html,
            text,
            pictures: Pictures::default(),
            remote: if remote > 0 {
                Remote::Held(remote)
            } else {
                Remote::Here { missing: 0 }
            },
            quoted: false,
            whole: false,
        }
    }

    /// Whether it shows what a message says that was read again.
    pub fn is_of(&self, message: &Message) -> bool {
        self.html == message.html && self.text == message.text
    }
    fn body(&self) -> &Rc<Body> {
        match &self.laid {
            Some(Ok(body)) => body,
            _ => &self.plain,
        }
    }
    /// Whether a file of the message is one of the pictures in it.
    pub fn draws(&self, file: &Attachment) -> bool {
        let cid = file.cid.as_deref().filter(|_| file.inline == Some(true));
        cid.is_some_and(|cid| self.body().carried().contains(&cid))
    }

    /// The pictures that came with the message itself.
    fn get_pictures(&mut self, files: &[Attachment], cx: &mut Context<Self>) {
        let body = self.body().clone();
        let carried = body.carried();
        for file in files {
            let Some(cid) = file
                .cid
                .clone()
                .filter(|cid| carried.contains(&cid.as_str()))
            else {
                continue;
            };
            let input = AttachmentGetInput {
                mailbox: self.source.mailbox.clone(),
                message: self.source.message.clone(),
                attachment: file.blob_id.clone(),
                part: None,
            };
            cx.call::<AttachmentGet>(input, move |this, answer, _| {
                if let Ok(file) = answer
                    && let Some(address) = draw::address(&file.r#type, &file.content)
                {
                    this.pictures.carried.insert(cid, address);
                }
            });
        }
    }

    /// Gets the pictures from elsewhere, through the workspace: the sender sees its address, not the reader's.
    fn get_remote(&mut self, window: &Window, cx: &mut Context<Self>) {
        let held = self.remote;
        self.remote = Remote::Asked;
        let input = RemoteGetInput {
            mailbox: self.source.mailbox.clone(),
            message: self.source.message.clone(),
            attachment: self.source.attachment.clone(),
        };
        cx.call_in::<RemoteGet>(
            window,
            input,
            move |this, answer, window, cx| match answer {
                Ok(answer) => {
                    let mut missing = 0;
                    for image in answer.images {
                        let given = image.r#type.zip(image.content);
                        let address =
                            given.and_then(|(kind, content)| draw::address(&kind, &content));
                        match address {
                            Some(address) => {
                                _ = this.pictures.remote.insert(image.index, address);
                            }
                            None => missing += 1,
                        }
                    }
                    this.remote = Remote::Here { missing };
                }
                Err(error) => {
                    this.remote = held;
                    toast_problem(&error, window, cx);
                }
            },
        );
        cx.notify();
    }

    fn draw_remote(&self, cx: &mut Context<Self>) -> Option<Div> {
        let asked = match self.remote {
            Remote::Here { missing: 0 } => return None,
            Remote::Here { missing } => {
                let given = [("count", missing.into())];
                let text = cx.text_with("mail.read.someImagesFailed", &given);
                return Some(quiet(text, cx).named("images-missing"));
            }
            Remote::Held(_) => false,
            Remote::Asked => true,
        };
        let text = if asked {
            "mail.read.imagesLoading"
        } else {
            "mail.read.showImages"
        };
        let show = Button::new("show-images")
            .small()
            .label(cx.text(text))
            .disabled(asked)
            .on_click(cx.listener(|this, _, window, cx| this.get_remote(window, cx)))
            .named("show-images");
        Some(
            banner("image", cx.text("mail.read.imagesBlocked"), cx)
                .rounded(px(8.))
                .child(show),
        )
    }

    /// A letter whose layout is more than text: its words, links and pictures one under the other, and the way to it as
    /// its sender laid it out.
    fn draw_complex(&self, shown: &Shown, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let open = Button::new("show-layout")
            .small()
            .label(cx.text("mail.body.showLayout"))
            .on_click(cx.listener(|this, _, window, cx| this.show_layout(window, cx)))
            .named("show-layout");
        column()
            .gap(px(12.))
            .child(
                banner("web", cx.text("mail.body.complex"), cx)
                    .rounded(px(8.))
                    .child(open),
            )
            .child(draw::body(&self.plain, shown, window, cx))
    }

    /// Shows the letter as its sender laid it out, over the window: a web view in the midst of the conversation would
    /// keep the wheel to itself. What it shows is what the server made harmless, with the pictures that are here.
    fn show_layout(&self, window: &mut Window, cx: &mut Context<Self>) {
        let html = body::with_pictures(self.html.as_deref().unwrap_or_default(), &self.pictures);
        let text = cx.new(|cx| {
            let held = ows_web::Pictures::Blocked;
            WebText::new(html, held, follow, window, cx)
        });
        window.open_dialog(cx, move |dialog, window, cx| {
            let height = f32::from(window.viewport_size().height) - 160.;
            let text = div().relative().size_full().child(text.clone());
            dialog.w(px(860.)).title(cx.text("mail.body.layout")).child(
                div()
                    .relative()
                    .h(px(height.max(240.)))
                    .rounded(px(8.))
                    .overflow_hidden()
                    .child(text)
                    .named("layout"),
            )
        });
    }
}

/// What a link in a letter's layout does. A place of the client lies under the dialog that shows it, which goes.
fn follow(link: &str, window: &mut Window, cx: &mut App) {
    if draw::leads_here(link, cx) {
        window.close_dialog(cx);
    }
    draw::follow(link, window, cx);
}

impl Render for Letter {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        let turn = |change: fn(&mut Self)| -> draw::Turn {
            let this = this.clone();
            Rc::new(move |_, cx| {
                this.update(cx, |this, cx| {
                    change(this);
                    cx.notify();
                });
            })
        };
        let over = this.downgrade();
        let shown = Shown {
            id: &self.source.message,
            pictures: &self.pictures,
            quoted: self.quoted,
            turn_quoted: turn(|this| this.quoted = !this.quoted),
            whole: self.whole,
            show_whole: turn(|this| this.whole = true),
            over: Rc::new(move |link, _, cx| {
                let link = link.cloned();
                let _ = over.update(cx, |_, cx| cx.emit(Over(link)));
            }),
        };
        let body = match &self.laid {
            Some(Err(_)) => self.draw_complex(&shown, window, cx),
            _ => draw::body(self.body(), &shown, window, cx),
        };
        column()
            .w_full()
            .min_w_0()
            .gap(px(12.))
            .text_color(cx.paint().on_surface)
            .children(self.draw_remote(cx))
            .child(div().w_full().min_w_0().child(body))
    }
}

/// Where a link leads, at the foot of what shows it, as in a browser: it is read before it is clicked.
pub fn draw_over(link: &SharedString, cx: &App) -> Div {
    let paint = cx.paint();
    div()
        .absolute()
        .left_0()
        .bottom_0()
        .max_w_full()
        .px(px(10.))
        .py(px(4.))
        .rounded_tr(px(6.))
        .bg(paint.surface_container_high)
        .text_color(paint.on_surface)
        .text_size(px(12.))
        .truncate()
        .child(link.clone())
        .named("link-over")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_letter_holds_back_what_lies_elsewhere() {
        let source = Source {
            mailbox: "a@example.com".into(),
            message: "1".into(),
            attachment: None,
        };
        let html = "<p>Hello <img data-remote=\"0\"> <img data-cid=\"logo\"></p>";
        let letter = Letter::new(source, Some(html.into()), String::new(), 1);
        assert!(letter.remote == Remote::Held(1));
        assert_eq!(letter.body().carried(), ["logo"]);
        let mut logo = Attachment {
            cid: Some("logo".into()),
            inline: Some(true),
            ..Default::default()
        };
        assert!(letter.draws(&logo));
        logo.cid = Some("other".into());
        assert!(!letter.draws(&logo));
    }
}
