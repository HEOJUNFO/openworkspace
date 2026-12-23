//! Senders whose mail goes to spam or to the trash by itself.

use super::wrong;
use crate::known::Blocked;
use gpui::{
    AppContext, Context, Entity, IntoElement, Render, SharedString, Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
    input::{Input, InputEvent, InputState},
    scroll::ScrollableElement,
};
use ows_api::mail::{
    SenderBlock, SenderBlockInput, SenderList, SenderListInput, SenderUnblock, SenderUnblockInput,
};
use ows_ui::{
    Calls, Loaded, Named, Words,
    parts::{column, failed, field, quiet, row, waiting},
    pick::choice_button,
};

pub struct Blocks {
    mailbox: String,
    senders: Loaded<Vec<Blocked>>,
    entry: Entity<InputState>,
    action: &'static str,
    busy: bool,
    said: Option<SharedString>,
    problem: Option<SharedString>,
    _typed: gpui::Subscription,
}
impl Blocks {
    pub fn new(mailbox: String, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let hint = cx.text("mail.blocked.placeholder");
        let entry = cx.new(|cx| InputState::new(window, cx).placeholder(hint));
        let typed = cx.subscribe_in(&entry, window, |this, _, event, window, cx| match event {
            InputEvent::PressEnter { .. } => this.block(window, cx),
            _ => cx.notify(),
        });
        let this = Self {
            mailbox,
            senders: Loaded::Waiting,
            entry,
            action: "spam",
            busy: false,
            said: None,
            problem: None,
            _typed: typed,
        };
        this.read(cx);
        this
    }
    fn read(&self, cx: &mut Context<Self>) {
        cx.call::<SenderList>(SenderListInput {}, |this, answer, cx| {
            this.senders.take(answer.map(|answer| answer.senders));
            cx.notify();
        });
    }
    fn begin(&mut self, cx: &mut Context<Self>) {
        self.busy = true;
        self.said = None;
        self.problem = None;
        cx.notify();
    }
    fn block(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let sender = self.entry.read(cx).value().trim().to_owned();
        if sender.is_empty() || self.busy {
            return;
        }
        self.begin(cx);
        let input = SenderBlockInput {
            action: Some(self.action.to_owned()),
            mailbox: Some(self.mailbox.clone()),
            sender,
        };
        cx.call_in::<SenderBlock>(window, input, |this, answer, window, cx| {
            this.busy = false;
            match answer {
                Ok(answer) => {
                    this.entry
                        .update(cx, |entry, cx| entry.set_value("", window, cx));
                    let sender = [("sender", answer.blocked.sender.into())];
                    this.said = Some(cx.text_with("mail.blocked.added", &sender));
                    this.read(cx);
                }
                Err(error) => this.problem = Some(cx.problem(&error)),
            }
            cx.notify();
        });
    }
    fn unblock(&mut self, sender: String, cx: &mut Context<Self>) {
        self.begin(cx);
        cx.call::<SenderUnblock>(SenderUnblockInput { sender }, |this, answer, cx| {
            this.busy = false;
            match answer {
                Ok(answer) => {
                    let sender = [("sender", answer.sender.into())];
                    this.said = Some(cx.text_with("mail.blocked.removed", &sender));
                    this.read(cx);
                }
                Err(error) => this.problem = Some(cx.problem(&error)),
            }
            cx.notify();
        });
    }
}
impl Render for Blocks {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let actions =
            ["spam", "trash"].map(|to| (to, cx.text(&format!("mail.blocked.action.{to}"))));
        let action = choice_button(
            "blocked-action",
            &self.action,
            actions.into(),
            move |to, _, cx| {
                view.update(cx, |this, cx| {
                    this.action = to;
                    cx.notify();
                });
            },
        );
        let empty = self.entry.read(cx).value().trim().is_empty();
        let block = Button::new("block-sender")
            .primary()
            .disabled(self.busy || empty)
            .label(cx.text("mail.blocked.blockButton"))
            .on_click(cx.listener(|this, _, window, cx| this.block(window, cx)))
            .named("block-sender");
        let list = match &self.senders {
            Loaded::Waiting => waiting(cx).into_any_element(),
            Loaded::Failed(error) => {
                failed(error, cx.listener(|this, _, _, cx| this.read(cx)), cx).into_any_element()
            }
            Loaded::Ready(all) if all.is_empty() => {
                quiet(cx.text("mail.blocked.empty"), cx).into_any_element()
            }
            Loaded::Ready(all) => {
                let rows = all.iter().map(|one| {
                    let sender = one.sender.clone();
                    let how = cx.text(match one.action.as_str() {
                        "trash" => "mail.blocked.action.trash",
                        _ => "mail.blocked.action.spam",
                    });
                    let away = Button::new(SharedString::from(format!("unblock {sender}")))
                        .small()
                        .ghost()
                        .disabled(self.busy)
                        .label(cx.text("mail.blocked.unblock"))
                        .on_click(cx.listener({
                            let sender = sender.clone();
                            move |this, _, _, cx| this.unblock(sender.clone(), cx)
                        }));
                    row()
                        .gap(px(8.))
                        .h(px(36.))
                        .child(div().min_w_0().truncate().child(sender.clone()))
                        .child(quiet(how, cx))
                        .child(div().flex_1())
                        .child(away.named(format!("unblock {sender}")))
                });
                let rows: Vec<_> = rows.collect();
                column()
                    .max_h(px(240.))
                    .overflow_y_scrollbar()
                    .children(rows)
                    .into_any_element()
            }
        };
        let entry = div()
            .relative()
            .child(Input::new(&self.entry))
            .named("blocked-entry");
        column()
            .gap(px(12.))
            .child(quiet(cx.text("mail.blocked.help"), cx))
            .child(field(cx.text("mail.blocked.senderLabel"), entry, cx))
            .child(
                row()
                    .gap(px(8.))
                    .child(cx.text("mail.blocked.actionLabel"))
                    .child(action)
                    .child(div().flex_1())
                    .child(block),
            )
            .children(
                self.said
                    .clone()
                    .map(|said| div().relative().child(said).named("blocked-said")),
            )
            .children(wrong(self.problem.clone(), cx))
            .child(list)
    }
}
