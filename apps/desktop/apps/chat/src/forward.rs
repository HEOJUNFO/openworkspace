//! Forwarding a message: to whom, with what words and which copies of its files. The person sees what each one will
//! get before anything is sent.

use crate::{
    new::{Finds, Recipients},
    sending::new_id,
    timeline::Timeline,
    wire::Post,
};
use gpui::{
    AnyElement, Context, Entity, FontWeight, IntoElement, ParentElement, Render, SharedString,
    Styled, Subscription, Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, Sizable, WindowExt,
    button::{Button, ButtonVariants},
    checkbox::Checkbox,
    input::{Textarea, TextareaState},
};
use ows_api::chat;
use ows_ui::{
    Calls, Named, Paints, Words,
    parts::{column, field, icon_button, quiet, row},
};
use std::collections::HashSet;

struct Forward {
    post: Post,
    finds: Entity<Recipients>,
    note: Entity<TextareaState>,
    chosen: Vec<chat::recipient_search::Result>,
    /// The copies to send along, by the recipient's place in the list and the file.
    copies: HashSet<(String, String)>,
    review: Option<Review>,
    sent: Option<Vec<chat::message_forward::Delivery>>,
    problem: Option<SharedString>,
    busy: bool,
    _picked: Subscription,
}
struct Review {
    input: chat::ForwardPreviewInput,
    shown: chat::ForwardPreviewOutput,
    /// The same for every try, so that a second one never sends twice.
    operation: String,
}

/// How a recipient is named to the workspace.
fn reference(found: &chat::recipient_search::Result) -> chat::forward_preview::Recipient2 {
    let target = found.target.as_ref().map(|target| target.id.clone());
    let own = found.kind == "me";
    chat::forward_preview::Recipient2 {
        kind: found.kind.clone(),
        id: if own {
            None
        } else {
            found.id.clone().or_else(|| target.clone())
        },
        target: target.filter(|_| own),
    }
}
fn key(found: &chat::recipient_search::Result) -> String {
    let reference = reference(found);
    let id = reference.id.or(reference.target).unwrap_or_default();
    format!("{} {id}", reference.kind)
}

impl Timeline {
    pub fn forward(&self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(post) = self.post(id).cloned() else {
            return;
        };
        let title = cx.text("chat.forward.action");
        let forward = cx.new(|cx| Forward::new(post, window, cx));
        window.open_dialog(cx, move |dialog, _, _| {
            dialog
                .w(px(540.))
                .title(title.clone())
                .child(forward.clone())
        });
    }
}

impl Forward {
    fn new(post: Post, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let kinds = ["me", "member", "conversation", "target", "outsidePerson"];
        let from = Finds::Forward {
            from: post.conversation.clone(),
            message: post.id.clone(),
        };
        let finds = cx.new(|cx| Recipients::new(&kinds, from, window, cx));
        let picked = cx.subscribe(
            &finds,
            |this, _, found: &chat::recipient_search::Result, cx| {
                let key_now = key(found);
                if !this.chosen.iter().any(|one| key(one) == key_now) {
                    this.chosen.push(found.clone());
                }
                cx.notify();
            },
        );
        Self {
            post,
            finds,
            note: cx.new(|cx| TextareaState::new(window, cx).auto_grow(1, 4)),
            chosen: vec![],
            copies: HashSet::new(),
            review: None,
            sent: None,
            problem: None,
            busy: false,
            _picked: picked,
        }
    }
    fn preview(&mut self, window: &Window, cx: &mut Context<Self>) {
        let recipients = self.chosen.iter().map(|one| {
            let key = key(one);
            let copies = self.copies.iter().filter(|(to, _)| *to == key);
            chat::forward_preview::Recipient {
                recipient: reference(one),
                copies: Some(copies.map(|(_, file)| file.clone()).collect()),
            }
        });
        let note = self.note.read(cx).value().trim().to_owned();
        let input = chat::ForwardPreviewInput {
            conversation: self.post.conversation.clone(),
            message: self.post.id.clone(),
            note: Some(note).filter(|note| !note.is_empty()),
            recipients: recipients.collect(),
        };
        self.look(input, new_id(), window, cx);
    }
    fn look(
        &mut self,
        input: chat::ForwardPreviewInput,
        operation: String,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        (self.busy, self.problem) = (true, None);
        cx.call_in::<chat::ForwardPreview>(window, input.clone(), move |this, answer, _, cx| {
            this.busy = false;
            match answer {
                Ok(shown) => {
                    this.review = Some(Review {
                        input,
                        shown,
                        operation,
                    })
                }
                Err(error) => this.problem = Some(cx.problem(&error)),
            }
        });
        cx.notify();
    }
    fn send(&mut self, window: &Window, cx: &mut Context<Self>) {
        let Some(review) = &self.review else { return };
        let input = chat::MessageForwardInput {
            conversation: review.input.conversation.clone(),
            message: review.input.message.clone(),
            note: review.input.note.clone(),
            recipients: review.input.recipients.clone(),
            preview: review.shown.preview.clone(),
            operation: review.operation.clone(),
        };
        (self.busy, self.problem) = (true, None);
        cx.call_in::<chat::MessageForward>(window, input, |this, answer, _, cx| {
            this.busy = false;
            match answer {
                Ok(sent) => this.sent = Some(sent.deliveries),
                Err(error) => {
                    // What was looked at has changed since: it has to be looked at again.
                    if error.code() == "conflict" {
                        this.review = None;
                    }
                    this.problem = Some(cx.problem(&error));
                }
            }
        });
        cx.notify();
    }
    /// Lets the people of a destination open a file that is forwarded to them.
    fn grant(&mut self, room: &str, file: &str, window: &Window, cx: &mut Context<Self>) {
        let input = chat::FileGrantInput {
            conversation: room.to_owned(),
            file: Some(file.to_owned()),
            scope: Some("conversation".into()),
            role: Some("viewer".into()),
            ..Default::default()
        };
        self.busy = true;
        cx.call_in::<chat::FileGrant>(window, input, |this, answer, window, cx| {
            this.busy = false;
            match (answer, &this.review) {
                (Ok(_), Some(review)) => {
                    let (input, operation) = (review.input.clone(), review.operation.clone());
                    this.look(input, operation, window, cx);
                }
                (Err(error), _) => this.problem = Some(cx.problem(&error)),
                _ => {}
            }
        });
    }

    fn choosing(&self, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let chosen = self.chosen.iter().enumerate().map(|(at, one)| {
            row()
                .relative()
                .gap(px(4.))
                .pl(px(10.))
                .pr(px(2.))
                .rounded(px(14.))
                .bg(paint.surface_container_high)
                .child(one.name.clone())
                .child(
                    icon_button(
                        SharedString::from(format!("drop {at}")),
                        "close",
                        cx.text("chat.close"),
                    )
                    .xsmall()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let gone = key(&this.chosen.remove(at));
                        this.copies.retain(|(to, _)| *to != gone);
                        cx.notify();
                    })),
                )
                .named(format!("to {}", one.name))
        });
        let chosen: Vec<_> = chosen.collect();
        let takes = |one: &&chat::recipient_search::Result| {
            one.target.as_ref().is_some_and(|target| target.can.files)
        };
        let files = self.post.files.iter().filter(|file| file.state == "ok");
        let files: Vec<_> = files.collect();
        let copies = self
            .chosen
            .iter()
            .filter(takes)
            .flat_map(|one| files.iter().map(move |file| (one, *file)));
        let copies = copies.map(|(one, file)| {
            let name = file.name.clone().unwrap_or_default();
            let words = [("name", (&one.name).into()), ("file", (&name).into())];
            let copy = (key(one), file.id.clone());
            Checkbox::new(SharedString::from(format!("{} {}", copy.0, copy.1)))
                .label(cx.text_with("chat.forward.copy", &words))
                .checked(self.copies.contains(&copy))
                .on_click(cx.listener(move |this, on: &bool, _, cx| {
                    if *on {
                        this.copies.insert(copy.clone());
                    } else {
                        this.copies.remove(&copy);
                    }
                    cx.notify();
                }))
        });
        let copies: Vec<_> = copies.collect();
        let note = div()
            .relative()
            .child(Textarea::new(&self.note))
            .named("forward-note");
        column()
            .gap(px(12.))
            .children((!chosen.is_empty()).then(|| row().flex_wrap().gap(px(6.)).children(chosen)))
            .child(self.finds.clone())
            .child(field(cx.text("chat.forward.note"), note, cx))
            .children(copies)
            .into_any_element()
    }
    fn reviewing(&self, review: &Review, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let places = review
            .shown
            .destinations
            .iter()
            .enumerate()
            .map(|(at, place)| {
                let head = div()
                    .font_weight(FontWeight::MEDIUM)
                    .child(place.name.clone());
                let frame = column()
                    .relative()
                    .gap(px(6.))
                    .p(px(12.))
                    .rounded(px(8.))
                    .border_1()
                    .border_color(paint.outline_variant)
                    .child(head);
                if let Some(sent) = self.sent.as_ref().and_then(|sent| sent.get(at)) {
                    let words = cx.text(&format!("chat.forward.{}", sent.state));
                    return frame.child(words).named(format!("forward {}", sent.state));
                }
                if let Some(refusal) = &place.refusal {
                    let words = cx.text(&format!("chat.forward.refusal.{refusal}"));
                    return frame
                        .child(div().text_color(paint.error).child(words))
                        .named("forward refusal");
                }
                let files = place.files.iter().map(|file| {
                    if file.mode == "copy" {
                        let words =
                            cx.text_with("chat.forward.fileCopy", &[("file", (&file.name).into())]);
                        return row().child(quiet(words, cx));
                    }
                    if file.all_can_open {
                        return row().child(quiet(file.name.clone(), cx));
                    }
                    let words = match file.cannot_open {
                        Some(count) => cx.text_with(
                            "chat.forward.cannotOpen",
                            &[("file", (&file.name).into()), ("count", count.into())],
                        ),
                        None => format!(
                            "{} \u{b7} {}",
                            file.name,
                            cx.text("chat.forward.restricted")
                        )
                        .into(),
                    };
                    let room = place
                        .conversation_id
                        .clone()
                        .filter(|_| file.can_share == Some(true));
                    let grant = room.map(|room| {
                        let file = file.id.clone();
                        Button::new(SharedString::from(format!("grant {at} {file}")))
                            .link()
                            .small()
                            .label(cx.text("chat.forward.grantViewer"))
                            .disabled(self.busy)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.grant(&room, &file, window, cx);
                            }))
                            .named("grant-viewer")
                    });
                    row()
                        .flex_wrap()
                        .gap(px(6.))
                        .child(quiet(words, cx))
                        .children(grant)
                });
                let files: Vec<_> = files.collect();
                frame
                    .children(
                        place
                            .original_author
                            .clone()
                            .map(|author| quiet(author, cx)),
                    )
                    .child(div().child(place.text.clone()))
                    .children(files)
                    .named(format!("destination {}", place.name))
            });
        let places: Vec<_> = places.collect();
        column().gap(px(8.)).children(places).into_any_element()
    }
}

impl Render for Forward {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = match &self.review {
            Some(review) => self.reviewing(review, cx),
            None => self.choosing(cx),
        };
        let refused = self.review.as_ref();
        let refused = refused.is_some_and(|review| {
            review
                .shown
                .destinations
                .iter()
                .any(|place| place.refusal.is_some())
        });
        let problem = self.problem.clone().map(|problem| {
            div()
                .relative()
                .text_color(cx.paint().error)
                .child(problem)
                .named("form-problem")
        });
        let done = self.sent.is_some();
        let edit = (self.review.is_some() && !done).then(|| {
            Button::new("forward-edit")
                .outline()
                .label(cx.text("chat.forward.edit"))
                .on_click(cx.listener(|this, _, _, cx| {
                    (this.review, this.problem) = (None, None);
                    cx.notify();
                }))
                .named("forward-edit")
        });
        let close = Button::new("forward-close")
            .outline()
            .label(cx.text(if done { "chat.done" } else { "chat.cancel" }))
            .on_click(|_, window, cx| window.close_dialog(cx))
            .named("forward-close");
        let next = (!done).then(|| {
            let review = self.review.is_some();
            let label = if review {
                "chat.forward.send"
            } else {
                "chat.forward.preview"
            };
            Button::new("forward-next")
                .primary()
                .label(cx.text(label))
                .loading(self.busy)
                .disabled(self.busy || refused || self.chosen.is_empty())
                .on_click(cx.listener(move |this, _, window, cx| {
                    if review {
                        this.send(window, cx);
                    } else {
                        this.preview(window, cx);
                    }
                }))
                .named("forward-next")
        });
        column().gap(px(14.)).child(body).children(problem).child(
            row()
                .justify_end()
                .gap(px(8.))
                .children(edit)
                .child(close)
                .children(next),
        )
    }
}
