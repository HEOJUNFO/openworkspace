//! A mail on its way out: it waits a little while in which it can be taken back, and how it went is told after that,
//! also when the person has left the mailbox it was sent from or closed the window before.

use crate::known::Answered;
use crate::{Mail, compose::Start};
use gpui::{AnyElement, App, Context, IntoElement, SharedString, Window, div, prelude::*, px};
use gpui_component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
};
use ows_api::mail::{
    BulkSendOutput, OutboxGet, OutboxGetInput, OutboxRetry, OutboxRetryInput, OutboxUndo,
    OutboxUndoInput,
};
use ows_ui::{
    CallError, Calls, Named, Paints, Words, Workspace,
    parts::{icon_button, row},
};
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

/// How often the server is asked how it went.
const EVERY: Duration = Duration::from_millis(1500);
/// Where the mails that are on their way are kept, so that the next start of the client asks after them.
const KEPT: &str = "mail/outbox";
/// As many as are asked after when the client starts again.
const MOST: usize = 20;

/// What the server answered when the mail was sent.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct Receipt {
    pub mailbox: String,
    pub send: String,
    /// The draft it was, which comes back when it is taken back or refused.
    pub draft: Option<String>,
    /// How long it can still be taken back, in milliseconds.
    #[serde(skip)]
    pub remaining: u64,
}

/// To whom it did not go.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Outcome {
    refused: Vec<String>,
    /// What the first of their servers said.
    reason: Option<String>,
    /// Whether it went to nobody.
    all: bool,
}
impl Outcome {
    pub fn of(recipients: &[Answered]) -> Self {
        let refused: Vec<_> = recipients
            .iter()
            .filter(|one| one.state == "refused")
            .collect();
        Self {
            refused: refused.iter().map(|one| one.address.clone()).collect(),
            reason: refused.iter().find_map(|one| one.reply.clone()),
            all: !refused.is_empty() && refused.len() == recipients.len(),
        }
    }
    /// What there is to say about it. A mail that reached everybody says nothing.
    fn words(&self, cx: &App) -> Option<SharedString> {
        if self.refused.is_empty() {
            return None;
        }
        let addresses = self.refused.join(", ");
        let mut given = vec![("addresses", (&addresses).into())];
        Some(match &self.reason {
            _ if !self.all => cx.text_with("mail.web.sentExcept", &given),
            Some(reason) => {
                given.push(("reason", reason.into()));
                cx.text_with("mail.web.sendRefusedReason", &given)
            }
            None => cx.text_with("mail.web.sendRefused", &given),
        })
    }
}

/// The bar that says a mail was sent, and what is known of it since.
pub struct Sending {
    receipt: Receipt,
    until: Instant,
    /// Whether the bar is still there to take it back.
    shown: bool,
    busy: bool,
    /// The provider does not say whether it went.
    uncertain: bool,
}

impl Mail {
    /// A mail was handed over. `outcome` says at once whom it did not go to, where nothing waits.
    pub(crate) fn sent(
        &mut self,
        receipt: Receipt,
        outcome: Option<Outcome>,
        cx: &mut Context<Self>,
    ) {
        if let Some(outcome) = outcome {
            let words = outcome
                .words(cx)
                .unwrap_or_else(|| cx.text("mail.web.sent"));
            self.say(words, cx);
            return self.refresh(cx);
        }
        self.held.extend(receipt.draft.clone());
        let mut kept = kept(cx);
        kept.push(receipt.clone());
        keep(kept, cx);
        let wait = Duration::from_millis(receipt.remaining);
        self.ask_after(receipt.clone(), wait, cx);
        // Another one that could still be taken back goes on its way.
        self.sending = Some(Sending {
            until: Instant::now() + wait,
            receipt: receipt.clone(),
            shown: true,
            busy: false,
            uncertain: false,
        });
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(wait.max(Duration::from_secs(4)))
                .await;
            let _ = this.update(cx, |this, cx| {
                let same = this
                    .sending
                    .as_mut()
                    .filter(|one| one.receipt.send == receipt.send);
                if let Some(sending) = same {
                    sending.shown = false;
                    cx.notify();
                }
            });
        })
        .detach();
        self.refresh(cx);
        cx.notify();
    }

    /// One mail for each of many was sent.
    pub(crate) fn sent_each(
        &mut self,
        outcome: &BulkSendOutput,
        mailbox: String,
        draft: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let given = [
            ("sent", outcome.sent.into()),
            ("total", outcome.total.into()),
            ("failed", outcome.failed.into()),
        ];
        self.say(cx.text_with("mail.merge.sentSummary", &given), cx);
        if let Some(draft) = draft {
            let input = ows_api::mail::DraftDiscardInput { mailbox, draft };
            cx.call::<ows_api::mail::DraftDiscard>(input, |this, answer, cx| {
                match answer {
                    Err(error) if error.code() != "not_found" => {
                        let reason = [("reason", cx.problem(&error).to_string().into())];
                        this.say(cx.text_with("mail.merge.draftCleanupFailed", &reason), cx);
                    }
                    _ => {}
                }
                this.refresh(cx);
            });
        }
        self.refresh(cx);
    }

    /// Asks after the mails that were on their way when the client was closed.
    pub(crate) fn ask_after_kept(&mut self, cx: &mut Context<Self>) {
        for receipt in kept(cx).into_iter().take(MOST) {
            self.held.extend(receipt.draft.clone());
            self.ask_after(receipt, Duration::ZERO, cx);
        }
    }
    fn ask_after(&self, receipt: Receipt, wait: Duration, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(wait).await;
            let _ = this.update(cx, |this, cx| this.ask_outcome(receipt, cx));
        })
        .detach();
    }
    fn ask_outcome(&mut self, receipt: Receipt, cx: &mut Context<Self>) {
        if !kept(cx).iter().any(|one| one.send == receipt.send) {
            return;
        }
        let input = OutboxGetInput {
            mailbox: receipt.mailbox.clone(),
            send: receipt.send.clone(),
        };
        cx.call::<OutboxGet>(input, move |this, answer, cx| match answer {
            Ok(state) if state.uncertain == Some(true) => {
                this.sending = Some(Sending {
                    receipt,
                    until: Instant::now(),
                    shown: true,
                    busy: false,
                    uncertain: true,
                });
                cx.notify();
            }
            Ok(state) if state.outcome.is_some() || state.error.is_some() => {
                let outcome = state
                    .outcome
                    .map(|outcome| Outcome::of(&outcome.recipients));
                let words = outcome.and_then(|outcome| outcome.words(cx));
                if let Some(words) = words.or(state.error.map(Into::into)) {
                    this.say(words, cx);
                }
                this.ended(&receipt, cx);
            }
            Ok(state) if state.state == "cancelled" => this.ended(&receipt, cx),
            Ok(_) => this.ask_after(receipt, EVERY, cx),
            Err(CallError::Refused(refused)) if refused.code == "not_found" => {
                this.ended(&receipt, cx);
            }
            Err(CallError::Refused(refused)) if refused.code == "forbidden" => {
                this.say(cx.problem(&CallError::Refused(refused)), cx);
                this.ended(&receipt, cx);
            }
            Err(CallError::SignedOut) => {}
            Err(_) => this.ask_after(receipt, EVERY * 3, cx),
        });
    }
    /// Nothing more is to be learned about it.
    fn ended(&mut self, receipt: &Receipt, cx: &mut Context<Self>) {
        let mut all = kept(cx);
        all.retain(|one| one.send != receipt.send);
        keep(all, cx);
        if let Some(draft) = &receipt.draft {
            self.held.remove(draft);
        }
        self.refresh(cx);
    }

    /// Stops it before it goes, and opens it again.
    fn take_back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(sending) = &mut self.sending else {
            return;
        };
        sending.busy = true;
        let receipt = sending.receipt.clone();
        let input = OutboxUndoInput {
            mailbox: receipt.mailbox.clone(),
            send: receipt.send.clone(),
        };
        cx.call_in::<OutboxUndo>(window, input, move |this, answer, window, cx| {
            this.sending = None;
            match answer {
                Ok(_) => {
                    this.ended(&receipt, cx);
                    if let Some(draft) = receipt.draft {
                        let mailbox = Some(receipt.mailbox);
                        this.compose(Start::Draft(draft), mailbox, window, cx);
                    }
                }
                // It was too late. How it went is asked after as before.
                Err(error) => this.say(cx.problem(&error), cx),
            }
            cx.notify();
        });
        cx.notify();
    }
    fn send_again(&mut self, cx: &mut Context<Self>) {
        let Some(sending) = &mut self.sending else {
            return;
        };
        sending.busy = true;
        let receipt = sending.receipt.clone();
        let input = OutboxRetryInput {
            mailbox: receipt.mailbox.clone(),
            send: receipt.send.clone(),
        };
        cx.call::<OutboxRetry>(input, move |this, answer, cx| {
            this.sending = None;
            match answer {
                Ok(answer) => {
                    let wait = Duration::from_millis(answer.remaining_ms.max(0) as u64);
                    this.ask_after(receipt, wait.max(EVERY), cx);
                }
                Err(error) => this.say(cx.problem(&error), cx),
            }
            cx.notify();
        });
        cx.notify();
    }

    /// Says something about a mail that went, in the window that is open.
    fn say(&self, words: SharedString, cx: &mut Context<Self>) {
        let Some(window) = self.window else { return };
        cx.defer(move |cx| {
            let _ = window.update(cx, |_, window, cx| ows_ui::parts::toast(words, window, cx));
        });
    }

    pub(crate) fn draw_sending(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let sending = self.sending.as_ref().filter(|sending| sending.shown)?;
        let paint = cx.paint();
        let words = if sending.uncertain {
            "mail.web.checkDelivery"
        } else {
            "mail.web.sent"
        };
        let act = if sending.uncertain {
            let again = Button::new("send-again")
                .small()
                .ghost()
                .text_color(paint.on_chrome)
                .disabled(sending.busy)
                .label(cx.text("mail.compose.tryAgain"))
                .on_click(cx.listener(|this, _, _, cx| this.send_again(cx)));
            Some(again.named("send-again"))
        } else {
            (sending.until > Instant::now()).then(|| {
                Button::new("undo-send")
                    .small()
                    .ghost()
                    .text_color(paint.on_chrome)
                    .loading(sending.busy)
                    .label(cx.text("mail.web.undo"))
                    .on_click(cx.listener(|this, _, window, cx| this.take_back(window, cx)))
                    .named("undo-send")
            })
        };
        let away = icon_button("away-sent", "close", cx.text("mail.web.dismiss"))
            .text_color(paint.on_chrome)
            .on_click(cx.listener(|this, _, _, cx| {
                if let Some(sending) = &mut this.sending {
                    sending.shown = false;
                }
                cx.notify();
            }))
            .named("away-sent");
        Some(
            div()
                .absolute()
                .left(px(16.))
                .bottom(px(16.))
                .child(
                    row()
                        .relative()
                        .occlude()
                        .max_w(px(520.))
                        .gap(px(8.))
                        .pl(px(16.))
                        .pr(px(6.))
                        .py(px(8.))
                        .rounded(px(8.))
                        .shadow_lg()
                        .bg(paint.chrome)
                        .text_color(paint.on_chrome)
                        .child(div().flex_1().min_w_0().child(cx.text(words)))
                        .children(act)
                        .child(away)
                        .named("sent"),
                )
                .into_any_element(),
        )
    }
}

fn kept(cx: &gpui::App) -> Vec<Receipt> {
    Workspace::of(cx).store.choice(KEPT).unwrap_or_default()
}
fn keep(all: Vec<Receipt>, cx: &gpui::App) {
    Workspace::of(cx).store.choose(KEPT, &all);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn who_did_not_get_it_is_known() {
        let to = |address: &str, state: &str, reply: Option<&str>| Answered {
            address: address.into(),
            reply: reply.map(Into::into),
            state: state.into(),
        };
        let one = [
            to("a@b.example", "refused", Some("No such person")),
            to("c@b.example", "accepted", None),
        ];
        let outcome = Outcome::of(&one);
        assert_eq!(outcome.refused, ["a@b.example"]);
        assert!(!outcome.all);
        assert!(Outcome::of(&one[..1]).all);
        assert_eq!(Outcome::of(&one[1..]), Outcome::default());
    }
}
