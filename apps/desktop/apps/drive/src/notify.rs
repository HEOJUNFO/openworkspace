//! What of a file a person is told about: its comments and its edits. The page's `FileNotificationDialog.tsx`.

use crate::{
    Drive,
    file::File,
    form::{hint, problem},
};
use gpui::{
    AppContext, Context, Div, IntoElement, Render, SharedString, Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, WindowExt, button::Button, button::ButtonVariants, radio::Radio,
};
use ows_api::notifications::{
    SubscriptionGet, SubscriptionGetInput, SubscriptionSet, SubscriptionSetInput,
};
use ows_ui::{
    Calls, Named, Route, Words, open,
    parts::{column, row, toast},
};

const COMMENTS: [&str; 3] = ["all", "yours", "none"];
const EDITS: [&str; 2] = ["all", "none"];

struct Notify {
    file: String,
    comments: String,
    edits: String,
    waiting: bool,
    saving: bool,
    problem: Option<SharedString>,
}

impl Drive {
    pub fn ask_what_to_tell(&self, file: &File, window: &mut Window, cx: &mut Context<Self>) {
        let file = file.id.clone();
        let view = cx.new(|cx| Notify::new(file, cx));
        crate::form::panel(|cx| cx.text("drive.notify.title"), 440., view, window, cx);
    }
}

impl Notify {
    fn new(file: String, cx: &mut Context<Self>) -> Self {
        let input = SubscriptionGetInput {
            resource_type: "drive.file".to_owned(),
            resource_id: file.clone(),
        };
        cx.call::<SubscriptionGet>(input, |this, answer, cx| {
            this.waiting = false;
            match answer {
                Ok(told) => (this.comments, this.edits) = (told.comments, told.edits),
                Err(error) => this.problem = Some(cx.problem(&error)),
            }
        });
        Self {
            file,
            comments: "yours".to_owned(),
            edits: "none".to_owned(),
            waiting: true,
            saving: false,
            problem: None,
        }
    }
    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.saving = true;
        let input = SubscriptionSetInput {
            resource_type: "drive.file".to_owned(),
            resource_id: self.file.clone(),
            comments: Some(self.comments.clone()),
            edits: Some(self.edits.clone()),
        };
        cx.call_in::<SubscriptionSet>(window, input, |this, answer, window, cx| {
            this.saving = false;
            match answer {
                Ok(_) => {
                    window.close_dialog(cx);
                    toast(cx.text("drive.notificationSettingsSaved"), window, cx);
                }
                Err(error) => this.problem = Some(cx.problem(&error)),
            }
        });
        cx.notify();
    }

    fn draw_group(
        &self,
        group: &'static str,
        values: &'static [&'static str],
        chosen: &str,
        cx: &mut Context<Self>,
    ) -> Div {
        column()
            .gap(px(8.))
            .child(
                div()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child(cx.text(&format!("drive.notify.{group}"))),
            )
            .children(values.iter().map(|value| {
                let name = format!("{group} {value}");
                // The words under a choice belong to it: a click on them takes it too.
                let take = cx.listener(move |this, _: &gpui::ClickEvent, _, cx| {
                    if this.waiting || this.saving {
                        return;
                    }
                    let field = if group == "edits" {
                        &mut this.edits
                    } else {
                        &mut this.comments
                    };
                    *field = (*value).to_owned();
                    cx.notify();
                });
                column()
                    .id(SharedString::from(format!("choice {name}")))
                    .relative()
                    .gap(px(2.))
                    .cursor_pointer()
                    .on_click(take)
                    .child(
                        Radio::new(SharedString::from(name.clone()))
                            .label(cx.text(&format!("drive.notify.{group}.{value}")))
                            .checked(chosen == *value)
                            .disabled(self.waiting || self.saving),
                    )
                    .child(
                        hint(cx.text(&format!("drive.notify.{group}.{value}.hint")), cx)
                            .pl(px(24.)),
                    )
                    .named(name)
            }))
    }
}

impl Render for Notify {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        column()
            .gap(px(16.))
            .child(self.draw_group("comments", &COMMENTS, &self.comments, cx))
            .child(self.draw_group("edits", &EDITS, &self.edits, cx))
            .children(self.problem.clone().map(|text| problem(text, cx)))
            .child(
                row()
                    .gap(px(8.))
                    .child(
                        Button::new("all-settings")
                            .link()
                            .label(cx.text("drive.notify.globalSettings"))
                            .on_click(|_, window, cx| {
                                window.close_dialog(cx);
                                open(Route::of(["notifications", "settings"]), window, cx);
                            })
                            .named("all-settings"),
                    )
                    .child(div().flex_1())
                    .child(
                        Button::new("cancel")
                            .outline()
                            .label(cx.text("drive.approvals.cancel"))
                            .on_click(|_, window, cx| window.close_dialog(cx))
                            .named("cancel"),
                    )
                    .child(
                        Button::new("save")
                            .primary()
                            .label(cx.text("drive.notify.ok"))
                            .disabled(self.waiting || self.saving)
                            .on_click(cx.listener(|this, _, window, cx| this.save(window, cx)))
                            .named("save"),
                    ),
            )
    }
}
