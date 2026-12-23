//! Sending: what speaks against it, the mail itself, and the time in which it can be taken back.

use super::*;

/// Whether a text says that a file is with it, in the languages the client speaks. What is quoted does not count.
fn speaks_of_file(text: &str) -> bool {
    const SAID: [&str; 9] = [
        "attached",
        "attachment",
        "i attach",
        "enclosed",
        // In Chinese: attachment, see the attached, enclosed, enclosing.
        "\u{9644}\u{4ef6}",
        "\u{89c1}\u{9644}",
        "\u{968f}\u{4fe1}\u{9644}",
        "\u{9644}\u{4e0a}",
        "\u{9644}\u{4e0b}",
    ];
    let own = text
        .lines()
        .filter(|line| !line.trim_start().starts_with('>'));
    let own = own.collect::<Vec<_>>().join("\n").to_lowercase();
    SAID.iter().any(|said| own.contains(said))
}

impl Composer {
    /// Takes the addresses that are typed and not chosen yet. Answers what is none.
    pub(super) fn take_typed(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<String> {
        let mut wrong = None;
        for field in [self.to.clone(), self.cc.clone(), self.bcc.clone()] {
            let left = field.update(cx, |field, cx| field.take_typed(window, cx));
            wrong = wrong.or(left);
        }
        wrong
    }

    /// Sends it once nothing speaks against that.
    pub(super) fn send(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.sending || self.done || self.opening {
            return;
        }
        self.problem = None;
        let wrong = match &self.merge {
            Some(merge) => merge.wrong(cx),
            None => self.take_typed(window, cx),
        };
        if let Some(address) = wrong {
            let given = [("address", address.into())];
            self.problem = Some(cx.text_with("mail.compose.invalidRecipient", &given));
            return cx.notify();
        }
        if self.everyone(cx).is_empty() {
            let text = if self.merge.is_some() {
                "mail.merge.needRecipient"
            } else {
                "mail.compose.needRecipient"
            };
            self.problem = Some(cx.text(text));
            return cx.notify();
        }
        if self.files.iter().any(attach::File::is_read) {
            self.problem = Some(cx.text("mail.compose.attaching"));
            return cx.notify();
        }
        if self.speaks_against(window, cx) {
            return;
        }
        self.ask_cards(window, cx);
    }

    /// Asks about what is easily forgotten: a subject, and a file the text speaks of.
    fn speaks_against(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let subject = self.subject.read(cx).value().trim().is_empty();
        let text = &self.editor.read(cx).rich().text;
        let nothing = self.files.is_empty() && self.messages.is_empty() && self.cards.is_empty();
        let forwards = matches!(self.mode, Mode::Forward(_));
        let forgotten = nothing && !forwards && speaks_of_file(text);
        let (title, lead) = match (subject, forgotten) {
            (_, true) => (
                "mail.compose.fileForgotten",
                "mail.compose.fileForgottenLead",
            ),
            (true, _) => ("mail.compose.noSubject", "mail.compose.noSubjectLead"),
            _ => return false,
        };
        let this = cx.entity().downgrade();
        confirm(
            cx.text(title),
            cx.text(lead),
            cx.text("mail.compose.sendAnyway"),
            false,
            move |window, cx| {
                let _ = this.update(cx, |this, cx| this.ask_cards(window, cx));
            },
            window,
            cx,
        );
        true
    }

    /// Nothing speaks against it: the draft is kept as it is now, and sent.
    pub(super) fn let_go(&mut self, cx: &mut Context<Self>) {
        self.sending = true;
        self.after = After::Send;
        if self.kept != Kept::Going {
            self.keep(cx);
        }
        cx.notify();
    }

    pub(super) fn send_now(&mut self, cx: &mut Context<Self>) {
        self.done = true;
        if self.merge.is_some() {
            return self.send_each(cx);
        }
        let (text, html) = self.body(cx);
        let of = |field: &Entity<People>| field.read(cx).emails();
        let (to, cc, bcc) = (of(&self.to), of(&self.cc), of(&self.bcc));
        let (attachments, messages) = (Some(self.attachments()), self.message_ids());
        let keep = self.draft.is_some().then(|| self.kept_files());
        let mailbox = self.mailbox.clone();
        let subject = Some(self.subject.read(cx).value().to_string());
        let (group_from, draft) = (self.group.clone(), self.draft.clone());
        let send = Some(self.send.clone());
        let mode = self.mode.clone();
        // A draft goes as it is kept, unless the mailbox kept no layout and there is one.
        let as_kept =
            matches!(mode, Mode::Draft { answers } if html.is_none() || self.kept_html || answers);
        let receipt = move |api: ows_client::Api| match mode {
            Mode::Draft { .. } if as_kept && draft.is_some() => api
                .call::<DraftSend>(&DraftSendInput {
                    mailbox,
                    draft: draft.unwrap_or_default(),
                    group_from,
                    send,
                    undo: Some(true),
                })
                .map(|sent| (sent.send, sent.remaining_ms, sent.recipients)),
            Mode::New | Mode::Draft { .. } => api
                .call::<MessageSend>(&MessageSendInput {
                    mailbox,
                    group_from,
                    draft,
                    keep,
                    send,
                    to,
                    cc: Some(cc),
                    bcc: Some(bcc),
                    subject,
                    text: Some(text),
                    html,
                    attachments,
                    messages,
                    undo: Some(true),
                })
                .map(|sent| (sent.send, sent.remaining_ms, sent.recipients)),
            Mode::Forward(message) => api
                .call::<MessageForward>(&MessageForwardInput {
                    mailbox,
                    message,
                    group_from,
                    draft,
                    keep,
                    send,
                    to,
                    cc: Some(cc),
                    bcc: Some(bcc),
                    subject,
                    text: Some(text),
                    html,
                    attachments,
                    messages,
                    undo: Some(true),
                })
                .map(|sent| (sent.send, sent.remaining_ms, sent.recipients)),
            Mode::Reply { message, all } => api
                .call::<MessageReply>(&MessageReplyInput {
                    mailbox,
                    message,
                    all: Some(all),
                    if_unanswered: None,
                    group_from,
                    draft,
                    keep,
                    send,
                    to: Some(to),
                    cc: Some(cc),
                    bcc: Some(bcc),
                    subject,
                    text: Some(text),
                    html,
                    attachments,
                    messages,
                    undo: Some(true),
                })
                .map(|sent| (sent.send, sent.remaining_ms, sent.recipients)),
        };
        cx.work(receipt, |this, answer, cx| match answer {
            Ok((send, remaining, recipients)) => {
                let receipt = Receipt {
                    mailbox: this.mailbox.clone(),
                    send,
                    draft: this.draft.clone(),
                    remaining: remaining.unwrap_or(0).max(0) as u64,
                };
                let refused = recipients.map(|all| Outcome::of(&all));
                this.sending = false;
                let mail = this.mail.clone();
                this.close(cx);
                let _ = mail.update(cx, |mail, cx| mail.sent(receipt, refused, cx));
            }
            Err(error) => this.not_sent(error, cx),
        });
        cx.notify();
    }

    fn not_sent(&mut self, error: CallError, cx: &mut Context<Self>) {
        self.done = false;
        self.sending = false;
        // Not answered in time: the same id is kept, so that trying again looks for the message before sending it.
        self.again = error.passes();
        self.problem = Some(cx.problem(&error));
        cx.notify();
    }

    /// Sends one mail to each row, with its name and company in place.
    fn send_each(&mut self, cx: &mut Context<Self>) {
        let Some(merge) = &self.merge else { return };
        let origin = Workspace::of(cx).api.address().to_string();
        let suffix = cards::added("", None, &self.cards, &origin).0;
        let input = BulkSendInput {
            mailbox: self.mailbox.clone(),
            send: Some(self.send.clone()),
            subject: self.subject.read(cx).value().to_string(),
            text: self.editor.read(cx).rich().text.clone(),
            text_suffix: (!self.cards.is_empty()).then_some(suffix),
            recipients: merge.recipients(cx),
            attachments: Some(self.attachments()),
            messages: self.message_ids(),
            draft: self.draft.clone(),
            keep: self.draft.is_some().then(|| self.kept_files()),
        };
        let draft = self.draft.clone();
        cx.call::<BulkSend>(input, move |this, answer, cx| match answer {
            Ok(outcome) => {
                this.sending = false;
                let (mail, mailbox) = (this.mail.clone(), this.mailbox.clone());
                this.close(cx);
                let _ = mail.update(cx, |mail, cx| mail.sent_each(&outcome, mailbox, draft, cx));
            }
            Err(error) => this.not_sent(error, cx),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_forgotten_file_is_noticed() {
        assert!(speaks_of_file("Please see the attached plan."));
        assert!(speaks_of_file("\u{8bf7}\u{89c1}\u{9644}\u{4ef6}"));
        assert!(!speaks_of_file("Thank you.\n> See the attachment"));
    }
}
