//! Flights, stays and invitations that are taken out of the person's mail into their calendar.

use crate::dialogs::{CalendarsChanged, problem_text, show};
use gpui::{
    AppContext, Context, Entity, EventEmitter, Render, SharedString, Window, div, prelude::*, px,
};
use gpui_component::{Disableable, button::Button, checkbox::Checkbox, scroll::ScrollableElement};
use jiff::Timestamp;
use ows_api::calendar::{
    MailPreferenceGet, MailPreferenceGetInput, MailPreferenceGetOutput, MailPreferenceSet,
    MailPreferenceSetInput, MailSync, MailSyncInput, MailSyncOutput,
};
use ows_ui::{
    Calls, Loaded, Named, When, Words,
    parts::{column, failed, quiet, row, toast, waiting_rows},
};

pub struct FromMail {
    chosen: Loaded<MailPreferenceGetOutput>,
    result: Option<MailSyncOutput>,
    problem: Option<SharedString>,
    saving: bool,
    looking: bool,
}
impl EventEmitter<CalendarsChanged> for FromMail {}
impl FromMail {
    pub fn show(window: &mut Window, cx: &mut gpui::App) -> Entity<Self> {
        let view = cx.new(|cx| {
            let mut this = Self {
                chosen: Loaded::Waiting,
                result: None,
                problem: None,
                saving: false,
                looking: false,
            };
            this.read(cx);
            this
        });
        show(
            cx.text("calendar.mail.title"),
            520.,
            view.clone(),
            window,
            cx,
        );
        view
    }
    fn read(&mut self, cx: &mut Context<Self>) {
        cx.call::<MailPreferenceGet>(MailPreferenceGetInput {}, |this, answer, _| {
            this.saving = false;
            this.chosen.take(answer);
        });
    }
    fn turn(&mut self, enabled: bool, cx: &mut Context<Self>) {
        self.saving = true;
        self.problem = None;
        cx.call::<MailPreferenceSet>(MailPreferenceSetInput { enabled }, |this, answer, cx| {
            this.problem = answer.err().map(|error| cx.problem(&error));
            this.read(cx);
        });
        cx.notify();
    }
    fn look(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.looking = true;
        self.problem = None;
        let input = MailSyncInput {
            time_zone: Some(crate::Calendar::zone_name(cx)),
            ..Default::default()
        };
        cx.call_in::<MailSync>(window, input, |this, answer, window, cx| {
            this.looking = false;
            match answer {
                Ok(answer) => {
                    if !answer.created.is_empty() {
                        let count = [("count", answer.created.len().into())];
                        toast(
                            cx.text_with("calendar.mail.syncedToast", &count),
                            window,
                            cx,
                        );
                        cx.emit(CalendarsChanged);
                    }
                    this.result = Some(answer);
                    this.read(cx);
                }
                Err(error) => this.problem = Some(cx.problem(&error)),
            }
        });
        cx.notify();
    }
}
impl Render for FromMail {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = match &self.chosen {
            Loaded::Waiting => waiting_rows(2).into_any_element(),
            Loaded::Failed(error) => {
                failed(error, cx.listener(|this, _, _, cx| this.read(cx)), cx).into_any_element()
            }
            Loaded::Ready(chosen) => {
                let why = if !chosen.organization_enabled {
                    Some("calendar.mail.orgDisabled")
                } else {
                    chosen.locked.then_some("calendar.mail.locked")
                };
                let count = [("count", chosen.imported_count.into())];
                let label = cx.text(if self.looking {
                    "calendar.mail.scanning"
                } else {
                    "calendar.mail.scanNow"
                });
                column()
                    .gap(px(12.))
                    .child(
                        div()
                            .relative()
                            .child(
                                Checkbox::new("from-mail")
                                    .checked(chosen.enabled)
                                    .disabled(self.saving || why.is_some())
                                    .label(cx.text("calendar.mail.enableToggle"))
                                    .on_change(
                                        cx.listener(|this, on: &bool, _, cx| this.turn(*on, cx)),
                                    ),
                            )
                            .named("from-mail"),
                    )
                    .children(why.map(|id| quiet(cx.text(id), cx)))
                    .child(quiet(
                        cx.text_with("calendar.mail.importedTotal", &count),
                        cx,
                    ))
                    .child(
                        row().child(
                            Button::new("look-mail")
                                .outline()
                                .loading(self.looking)
                                .disabled(!chosen.enabled)
                                .label(label)
                                .on_click(cx.listener(|this, _, window, cx| this.look(window, cx)))
                                .named("look-mail"),
                        ),
                    )
                    .into_any_element()
            }
        };
        let result = self.result.as_ref().map(|result| {
            let given = [
                ("scanned", result.scanned_messages.into()),
                ("created", result.created.len().into()),
                ("skipped", result.skipped_existing.into()),
            ];
            let made: Vec<_> = result
                .created
                .iter()
                .map(|one| {
                    let kind = cx.text(&format!("calendar.mail.category.{}", one.category));
                    let start = one.start.parse::<Timestamp>().ok();
                    let start = start.map_or_else(
                        || one.start.clone(),
                        |start| cx.clock().long(start.as_millisecond()),
                    );
                    column()
                        .py(px(4.))
                        .child(one.title.clone())
                        .child(quiet(format!("{kind} · {start}"), cx))
                })
                .collect();
            column()
                .relative()
                .child(cx.text_with("calendar.mail.scanSummary", &given))
                .child(
                    column()
                        .max_h(px(220.))
                        .children(made)
                        .overflow_y_scrollbar(),
                )
                .named("mail-result")
        });
        column()
            .gap(px(14.))
            .child(quiet(cx.text("calendar.mail.description"), cx))
            .child(body)
            .children(result)
            .children(problem_text(self.problem.as_ref(), cx))
    }
}
