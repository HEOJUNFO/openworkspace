//! The draft: kept a moment after each change and before the composer closes, and thrown away when it is not wanted.

use super::*;

/// How long after the last change the draft is kept.
const PAUSE: Duration = Duration::from_millis(1500);

impl Composer {
    /// Whether the mailbox keeps drafts.
    pub(super) fn keeps(&self, cx: &gpui::App) -> bool {
        self.of_mailbox(cx, |mailbox| able(mailbox, "drafts").is_ok())
            .unwrap_or(false)
    }

    pub(super) fn open_draft(&mut self, id: String, window: &mut Window, cx: &mut Context<Self>) {
        self.opening = true;
        self.mode = Mode::Draft { answers: false };
        self.draft = Some(id.clone());
        let input = DraftGetInput {
            mailbox: self.mailbox.clone(),
            draft: id,
        };
        cx.call_in::<DraftGet>(window, input, |this, answer, window, cx| {
            this.opening = false;
            match answer {
                Ok(answer) => this.take_draft(answer.draft, window, cx),
                Err(error) => {
                    this.done = true;
                    this.close(cx);
                    toast_problem(&error, window, cx);
                }
            }
        });
    }

    fn take_draft(&mut self, draft: Draft, window: &mut Window, cx: &mut Context<Self>) {
        self.mode = Mode::Draft {
            answers: draft.in_reply_to.is_some(),
        };
        self.kept_html = draft.html.is_some();
        self.group = draft.group_from;
        for (field, addresses) in [
            (&self.to, &draft.to),
            (&self.cc, &draft.cc),
            (&self.bcc, &draft.bcc),
        ] {
            self.set_people(&field.clone(), addresses, cx);
        }
        self.shows_cc = !draft.cc.is_empty();
        self.shows_bcc = !draft.bcc.is_empty();
        self.set_subject(draft.subject, window, cx);
        let origin = Workspace::of(cx).api.address().to_string();
        let (mut rich, lost) = Rich::of_draft(&draft.text, draft.html.as_deref());
        self.cards = cards::taken_off(&mut rich, &origin);
        self.lost = lost;
        self.files = draft
            .attachments
            .into_iter()
            .map(attach::File::kept)
            .collect();
        self.write(rich, window, cx);
        self.kept = Kept::Done;
        self.changed = false;
        self.timer = None;
        self.editor
            .update(cx, |editor, cx| editor.focus(window, cx));
        self.check_cards(cx);
        cx.notify();
    }

    /// Whether there is anything to keep.
    fn is_written(&self, cx: &gpui::App) -> bool {
        self.draft.is_some()
            || !self.everyone(cx).is_empty()
            || !self.subject.read(cx).value().trim().is_empty()
            || !self.editor.read(cx).rich().text.trim().is_empty()
            || !self.files.is_empty()
            || !self.cards.is_empty()
            || !self.messages.is_empty()
    }

    /// Something was written: it is kept after a pause.
    pub(super) fn touch(&mut self, cx: &mut Context<Self>) {
        if self.done || self.opening {
            return;
        }
        self.changed = true;
        // What was asked for is there now.
        let needed = Some(cx.text("mail.compose.needRecipient"));
        if self.problem == needed && !self.everyone(cx).is_empty() {
            self.problem = None;
        }
        if self.keeps(cx) {
            self.timer = Some(cx.spawn(async move |this, cx| {
                cx.background_executor().timer(PAUSE).await;
                let _ = this.update(cx, |this, cx| this.keep(cx));
            }));
        }
        cx.notify();
    }

    pub(super) fn kept_files(&self) -> Vec<String> {
        self.files
            .iter()
            .filter_map(|file| file.blob.clone())
            .collect()
    }

    /// Writes it to the mailbox's drafts, and then does what waits for that.
    pub(super) fn keep(&mut self, cx: &mut Context<Self>) {
        self.timer = None;
        if self.done || self.kept == Kept::Going {
            return;
        }
        // Files that are still read come with the next time.
        if !self.keeps(cx) || !self.is_written(cx) || !self.changed && self.draft.is_some() {
            return self.go_on(cx);
        }
        let (text, html) = self.body(cx);
        let of = |field: &Entity<People>| Some(field.read(cx).emails());
        let new: Vec<_> = self
            .files
            .iter()
            .filter(|file| file.to_send().is_some())
            .map(|file| file.key)
            .collect();
        let had: Vec<_> = self
            .files
            .iter()
            .filter(|file| file.blob.is_some())
            .map(|file| file.key)
            .collect();
        let order: Vec<_> = had.into_iter().chain(new).collect();
        let input = DraftSaveInput {
            mailbox: self.mailbox.clone(),
            group_from: self.group.clone(),
            draft: self.draft.clone(),
            to: of(&self.to),
            cc: of(&self.cc),
            bcc: of(&self.bcc),
            subject: Some(self.subject.read(cx).value().to_string()),
            text: Some(text),
            html,
            attachments: Some(self.attachments()),
            keep: Some(self.kept_files()),
            messages: self.message_ids(),
            reply: match &self.mode {
                Mode::Reply { message, .. } if self.draft.is_none() => Some(message.clone()),
                _ => None,
            },
        };
        let messages = self.messages.len();
        self.kept = Kept::Going;
        self.changed = false;
        // Whoever leaves while it is kept leaves it to be kept to the end.
        let whole = cx.entity();
        cx.call::<DraftSave>(input, move |this, answer, cx| {
            let _ = &whole;
            match answer {
                Ok(answer) => {
                    this.draft = Some(answer.draft.id);
                    this.kept_html = answer.draft.html.is_some();
                    this.kept = Kept::Done;
                    this.take_blobs(answer.draft.attachments, &order, messages);
                }
                Err(error) => {
                    this.changed = true;
                    this.after = After::Nothing;
                    this.sending = false;
                    this.problem = Some(cx.problem(&error));
                    this.kept = Kept::Failed(error);
                    return cx.notify();
                }
            }
            if this.changed && this.after != After::Nothing {
                return this.keep(cx);
            }
            if this.changed {
                this.touch(cx);
            }
            this.go_on(cx);
        });
        cx.notify();
    }

    /// The files are the mailbox's now, each under a new name, in the order they were given; whole messages that went
    /// along come after them and are files from now on.
    fn take_blobs(&mut self, kept: Vec<crate::known::Attachment>, order: &[u64], messages: usize) {
        for (at, key) in order.iter().enumerate() {
            let file = self.files.iter_mut().find(|file| file.key == *key);
            if let Some((file, kept)) = file.zip(kept.get(at)) {
                file.keep(kept);
            }
        }
        if messages > 0 && kept.len() >= order.len() + messages {
            self.messages.drain(..messages.min(self.messages.len()));
            let along = kept.into_iter().skip(order.len()).take(messages);
            self.files.extend(along.map(attach::File::kept));
        }
    }

    pub(super) fn go_on(&mut self, cx: &mut Context<Self>) {
        match std::mem::replace(&mut self.after, After::Nothing) {
            After::Nothing => {}
            After::Close => self.close(cx),
            After::Send => self.send_now(cx),
        }
        cx.notify();
    }

    /// Takes it off the screen. What was written is among the drafts.
    pub(super) fn close(&mut self, cx: &mut Context<Self>) {
        self.done = true;
        self.timer = None;
        let me = cx.entity_id();
        let _ = self.mail.update(cx, |mail, cx| {
            if mail
                .composer
                .as_ref()
                .is_some_and(|composer| composer.entity_id() == me)
            {
                mail.composer = None;
            }
            mail.refresh(cx);
        });
    }

    /// Another message is written, or this one put away: what is there is kept.
    pub fn leave(&mut self, cx: &mut Context<Self>) {
        if self.done || self.sending {
            return;
        }
        self.after = After::Close;
        self.keep(cx);
    }

    /// Whether leaving loses what is written, for a mailbox that keeps no drafts.
    pub fn would_lose(&self, cx: &gpui::App) -> bool {
        !self.done && !self.keeps(cx) && self.is_written(cx)
    }

    pub(super) fn ask_close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.take_typed(window, cx);
        if !self.would_lose(cx) {
            return self.leave(cx);
        }
        let this = cx.entity().downgrade();
        confirm(
            cx.text("mail.compose.noDrafts"),
            cx.text("mail.compose.noDraftsLead"),
            cx.text("mail.compose.discard"),
            true,
            move |_, cx| {
                let _ = this.update(cx, |this, cx| this.close(cx));
            },
            window,
            cx,
        );
    }

    /// Throws it away, also from among the drafts.
    pub(super) fn ask_discard(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.is_written(cx) {
            return self.close(cx);
        }
        let this = cx.entity().downgrade();
        confirm(
            cx.text("mail.compose.discardTitle"),
            cx.text("mail.compose.discardLead"),
            cx.text("mail.compose.discard"),
            true,
            move |window, cx| {
                let _ = this.update(cx, |this, cx| this.discard(window, cx));
            },
            window,
            cx,
        );
    }

    fn discard(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.timer = None;
        let Some(draft) = self.draft.clone().filter(|_| self.kept != Kept::Going) else {
            if self.kept == Kept::Going {
                // The first time it is kept gives it its id: what is thrown away needs it.
                self.after = After::Nothing;
                let window = window.window_handle();
                cx.spawn(async move |this, cx| {
                    cx.background_executor()
                        .timer(Duration::from_millis(200))
                        .await;
                    let _ = window.update(cx, |_, window, cx| {
                        this.update(cx, |this, cx| this.discard(window, cx))
                    });
                })
                .detach();
                return;
            }
            return self.close(cx);
        };
        self.done = true;
        let input = DraftDiscardInput {
            mailbox: self.mailbox.clone(),
            draft,
        };
        cx.call_in::<DraftDiscard>(window, input, |this, answer, window, cx| match answer {
            Ok(_) => this.close(cx),
            Err(error) => {
                this.done = false;
                toast_problem(&error, window, cx);
            }
        });
        cx.notify();
    }
}
