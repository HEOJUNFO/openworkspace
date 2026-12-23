//! An uploaded file is edited in a copy of its own, which the workspace makes from it: the upload stays as it is. The
//! page's `OpenAsCopyDialog`.

use crate::{
    Drive,
    file::{File, editors},
};
use gpui::{
    App, AppContext, Context, Entity, IntoElement, Render, SharedString, Window, div, prelude::*,
    px,
};
use gpui_component::{
    Disableable, Sizable, WindowExt,
    button::{Button, ButtonVariants},
    input::{Input, InputEvent, InputState},
    notification::Notification,
    radio::Radio,
};
use ows_ui::{
    Answer, Calls, Named, Route, Words,
    fields::{panel, problem},
    open,
    parts::{column, field, row},
};
use serde_json::{Value, json};

/// "Edit in Docs (create copy)".
pub fn edit_in(kind: &str, cx: &App) -> SharedString {
    let app = cx.text(&format!("drive.app.{kind}"));
    cx.text_with("drive.preview.editAsCopy", &[("app", app.as_ref().into())])
}

/// Asks for the name of the copy an uploaded file is edited in, makes it and opens it. The upload stays as it is.
pub fn ask_for_copy(file: &File, kind: &'static str, window: &mut Window, cx: &mut App) {
    let file = file.clone();
    let view = cx.new(|cx| Copying::new(file, kind, window, cx));
    panel(
        |cx| cx.text("drive.copyDialog.title"),
        460.,
        view,
        window,
        cx,
    );
}

impl Drive {
    /// Says of a file that was just sent that it stays as it is, and offers a copy to edit where an editor can make one.
    pub fn offer_a_copy(&self, file: &File, window: &mut Window, cx: &mut Context<Self>) {
        let Some(kind) = editors(file).first().copied() else {
            return;
        };
        let name = [("name", file.name.as_str().into())];
        let text = cx.text_with("drive.uploadToast.originalKept", &name);
        let (view, file) = (cx.entity().downgrade(), file.clone());
        let note = Notification::success(text).content(move |_, _, cx| {
            let (view, seen, copied) = (view.clone(), file.clone(), file.clone());
            row()
                .pt(px(8.))
                .gap(px(8.))
                .child(
                    Button::new("sent-preview")
                        .small()
                        .outline()
                        .label(cx.text("drive.uploadToast.preview"))
                        .on_click(cx.listener(move |note, _, window, cx| {
                            note.dismiss(window, cx);
                            let _ = view.update(cx, |this, cx| this.open_file(&seen, window, cx));
                        }))
                        .named("sent-preview"),
                )
                .children(file.capabilities.can_duplicate.then(|| {
                    Button::new("sent-copy")
                        .small()
                        .primary()
                        .label(cx.text("drive.uploadToast.editCopy"))
                        .on_click(cx.listener(move |note, _, window, cx| {
                            note.dismiss(window, cx);
                            ask_for_copy(&copied, kind, window, cx);
                        }))
                        .named("sent-copy")
                }))
                .into_any_element()
        });
        // It says what the line of the transfer says, and would stand over it.
        if self.transfers.read(cx).were_all_sent() {
            self.transfers
                .update(cx, |transfers, cx| transfers.close(cx));
        }
        window.push_notification(note, cx);
    }
}

struct Copying {
    file: File,
    kind: &'static str,
    name: Entity<InputState>,
    busy: bool,
    problem: Option<SharedString>,
}
impl Copying {
    fn new(file: File, kind: &'static str, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let stem = file
            .name
            .rsplit_once('.')
            .map_or(file.name.as_str(), |(stem, _)| stem)
            .to_owned();
        let name = cx.new(|cx| InputState::new(window, cx).default_value(stem));
        cx.subscribe_in(&name, window, |this: &mut Self, _, event, window, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                this.make(window, cx);
            }
            cx.notify();
        })
        .detach();
        Self {
            file,
            kind,
            name,
            busy: false,
            problem: None,
        }
    }
    fn make(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.name.read(cx).value().trim().to_owned();
        if name.is_empty() || self.busy {
            return;
        }
        let (id, kind) = (ows_ui::route::encode(&self.file.id), self.kind);
        (self.busy, self.problem) = (true, None);
        cx.work_in(
            window,
            move |api| {
                let path = format!("/workspace-api/files/{id}/conversion");
                let made: File = api.post(&path, &json!({ "kind": kind }))?;
                if made.name != name {
                    let path = format!("/workspace-api/files/{}", ows_ui::route::encode(&made.id));
                    api.patch::<Value>(&path, &json!({ "name": name }))?;
                }
                Ok(made.id)
            },
            |this, answer: Answer<String>, window, cx| {
                this.busy = false;
                match answer {
                    Ok(id) => {
                        window.close_dialog(cx);
                        open(Route::of(["file", &id]), window, cx);
                    }
                    Err(error) => this.problem = Some(cx.problem(&error)),
                }
                cx.notify();
            },
        );
        cx.notify();
    }
}
impl Render for Copying {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let app = cx.text(&format!("drive.app.{}", self.kind));
        let name = self.file.name.as_str();
        let body = cx.text_with(
            "drive.copyDialog.body",
            &[("name", name.into()), ("app", app.as_ref().into())],
        );
        let kinds = editors(&self.file);
        let empty = self.name.read(cx).value().trim().is_empty();
        let choices: Vec<_> = kinds
            .iter()
            .map(|kind| {
                Radio::new(*kind)
                    .label(cx.text(&format!("drive.app.{kind}")))
                    .checked(*kind == self.kind)
                    .disabled(self.busy)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.kind = kind;
                        cx.notify();
                    }))
                    .into_any_element()
            })
            .zip(kinds)
            .map(|(radio, kind)| {
                div()
                    .relative()
                    .child(radio)
                    .named(format!("copy-to {kind}"))
            })
            .collect();
        column()
            .gap(px(14.))
            .child(div().child(body))
            .child(field(
                cx.text("drive.copyDialog.nameLabel"),
                div()
                    .relative()
                    .child(Input::new(&self.name))
                    .named("copy-name"),
                cx,
            ))
            .when(kinds.len() > 1, |form| {
                form.child(field(
                    cx.text("drive.copyDialog.appLabel"),
                    row().gap(px(16.)).children(choices),
                    cx,
                ))
            })
            .children(self.problem.clone().map(|text| problem(text, cx)))
            .child(
                row()
                    .justify_end()
                    .gap(px(8.))
                    .child(
                        Button::new("cancel")
                            .outline()
                            .label(cx.text("drive.approvals.cancel"))
                            .on_click(|_, window, cx| window.close_dialog(cx))
                            .named("cancel"),
                    )
                    .child(
                        Button::new("make-copy")
                            .primary()
                            .label(cx.text(if self.busy {
                                "drive.copyDialog.creating"
                            } else {
                                "drive.copyDialog.confirm"
                            }))
                            .disabled(self.busy || empty)
                            .on_click(cx.listener(|this, _, window, cx| this.make(window, cx)))
                            .named("make-copy"),
                    ),
            )
    }
}
