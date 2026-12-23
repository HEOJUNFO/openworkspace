//! A mail that is being written: whom it goes to, what it says and what goes with it. While it is written it is kept
//! among the mailbox's drafts, and sending it hands it to `outbox`, where it can be taken back for a while.

mod attach;
mod cards;
pub mod draw;
pub mod editor;
mod keeping;
mod merge;
pub mod rich;
mod sending;
mod writing;

use crate::known::{Draft, Identity, Mailbox, Message, NewFile};
use crate::{
    Mail,
    outbox::{Outcome, Receipt},
    side::able,
    told,
};
use editor::{Editor, Happened};
use gpui::{
    AppContext, Context, Entity, Focusable, SharedString, Subscription, Task, WeakEntity, Window,
};
use gpui_component::input::{InputEvent, InputState};
use ows_api::mail::{
    BulkSend, BulkSendInput, DraftDiscard, DraftDiscardInput, DraftGet, DraftGetInput, DraftSave,
    DraftSaveInput, DraftSend, DraftSendInput, GroupIdentities, GroupIdentitiesInput,
    MessageForward, MessageForwardInput, MessageReply, MessageReplyInput, MessageSend,
    MessageSendInput, SignatureGet, SignatureGetInput, StatusGetOutput,
};
use ows_ui::{
    CallError, Calls, Words, Workspace,
    parts::{confirm, toast, toast_problem},
    pick::{Chosen, People, Someone},
};
use rich::Rich;
use std::time::Duration;

/// What all files of a mail may weigh where the server names no limit.
const MOST: i64 = 25 * 1024 * 1024;

/// What is begun: a new mail, one to somebody, a draft that was kept, or an answer.
#[derive(Clone)]
pub enum Start {
    New,
    To(Vec<String>),
    Draft(String),
    Reply {
        message: Box<Message>,
        all: bool,
        /// To the sender or to a group alone, where the message went to a group.
        to: Option<String>,
        /// What it begins with, such as a reply that was suggested.
        text: Option<String>,
    },
    Forward(Box<Message>),
    /// A new mail with a whole message as its file.
    Attached(Box<Message>),
}

/// How it is sent: the server quotes what a reply answers, and adds what is forwarded.
#[derive(Clone, Debug, PartialEq)]
enum Mode {
    New,
    Reply { message: String, all: bool },
    Forward(String),
    Draft { answers: bool },
}

/// How much of the window it takes.
#[derive(Clone, Copy, PartialEq)]
enum Size {
    Docked,
    Small,
    Full,
}

/// How keeping it as a draft went last.
#[derive(Clone, PartialEq)]
enum Kept {
    Not,
    Going,
    Done,
    Failed(CallError),
}

/// What waits until the draft is kept.
#[derive(Clone, Copy, PartialEq)]
enum After {
    Nothing,
    Close,
    Send,
}

pub struct Composer {
    mail: WeakEntity<Mail>,
    mailbox: String,
    status: Option<StatusGetOutput>,
    mode: Mode,
    /// Tells this message from every other: trying again never sends it twice.
    send: String,
    /// Its id among the drafts, once it is kept there.
    draft: Option<String>,
    kept_html: bool,
    to: Entity<People>,
    cc: Entity<People>,
    bcc: Entity<People>,
    shows_cc: bool,
    shows_bcc: bool,
    subject: Entity<InputState>,
    editor: Entity<Editor>,
    /// Set while a draft or a signature is read.
    opening: bool,
    /// Whether the draft held a layout that is lost once it is written on here.
    lost: bool,
    files: Vec<attach::File>,
    /// Messages that go along whole: their ids and subjects.
    messages: Vec<(String, String)>,
    cards: Vec<cards::Card>,
    checking: Option<Task<()>>,
    identities: Vec<Identity>,
    /// The group in whose name it is sent.
    group: Option<String>,
    merge: Option<merge::Merge>,
    writing: writing::Writing,
    size: Size,
    kept: Kept,
    /// Something changed since it was kept last.
    changed: bool,
    after: After,
    timer: Option<Task<()>>,
    sending: bool,
    /// The server did not say in time whether it was sent: trying again asks.
    again: bool,
    problem: Option<SharedString>,
    /// It is sent or thrown away: nothing keeps it any more.
    done: bool,
    _subscriptions: Vec<Subscription>,
}

impl Composer {
    pub(crate) fn new(
        mail: WeakEntity<Mail>,
        mailbox: String,
        start: Start,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut people = |cx: &mut Context<Self>| {
            cx.new(|cx| {
                People::new("", window, cx)
                    .finds(
                        &["person", "group", "label"],
                        &[
                            "directory",
                            "contact",
                            "other",
                            "external",
                            "group",
                            "label",
                        ],
                    )
                    .addresses()
                    .inline()
            })
        };
        let (to, cc, bcc) = (people(cx), people(cx), people(cx));
        let hint = cx.text("mail.compose.subject");
        let subject = cx.new(|cx| InputState::new(window, cx).placeholder(hint));
        let editor = cx.new(|cx| Editor::new(Rich::plain(""), window, cx));
        let mut subscriptions = vec![
            cx.subscribe(&subject, |this, _, event, cx| {
                if let InputEvent::Change = event {
                    this.touch(cx);
                }
            }),
            cx.subscribe_in(&editor, window, |this, _, event, window, cx| match event {
                Happened::Changed => this.touch(cx),
                Happened::Files(paths) => this.attach(paths.clone(), window, cx),
                Happened::Pictures(pictures) => this.paste(pictures, window, cx),
            }),
        ];
        for people in [&to, &cc, &bcc] {
            subscriptions.push(cx.subscribe(people, |this, _, _: &Chosen, cx| {
                this.touch(cx);
                this.check_cards(cx);
            }));
        }
        let status = mail
            .upgrade()
            .and_then(|mail| mail.read(cx).status.ready().cloned());
        let mut this = Self {
            mail,
            mailbox,
            status,
            mode: Mode::New,
            send: fresh(),
            draft: None,
            kept_html: false,
            to,
            cc,
            bcc,
            shows_cc: false,
            shows_bcc: false,
            subject,
            editor,
            opening: false,
            lost: false,
            files: vec![],
            messages: vec![],
            cards: vec![],
            checking: None,
            identities: vec![],
            group: None,
            merge: None,
            writing: writing::Writing::default(),
            size: Size::Docked,
            kept: Kept::Not,
            changed: false,
            after: After::Nothing,
            timer: None,
            sending: false,
            again: false,
            problem: None,
            done: false,
            _subscriptions: subscriptions,
        };
        this.begin(start, window, cx);
        this.read_identities(cx);
        this
    }

    fn of_mailbox<T>(&self, cx: &gpui::App, ask: impl Fn(&Mailbox) -> T) -> Option<T> {
        self.mail
            .upgrade()?
            .read(cx)
            .mailbox_of(&self.mailbox)
            .map(ask)
    }

    fn begin(&mut self, start: Start, window: &mut Window, cx: &mut Context<Self>) {
        let mut text = String::new();
        match start {
            Start::New => self.to.focus_handle(cx).focus(window, cx),
            Start::To(addresses) => {
                self.set_people(&self.to.clone(), &addresses, cx);
                self.subject
                    .update(cx, |subject, cx| subject.focus(window, cx));
            }
            Start::Draft(id) => return self.open_draft(id, window, cx),
            Start::Reply {
                message,
                all,
                to,
                text: given,
            } => {
                let (to, cc) = answered(&message, &self.mailbox, all, to);
                let groups = message.group_addresses.as_deref().unwrap_or_default();
                let to_group = to.first().is_some_and(|first| groups.contains(first));
                self.group = message.reply_from.clone().filter(|_| !to_group);
                self.shows_cc = !cc.is_empty();
                self.set_people(&self.to.clone(), &to, cx);
                self.set_people(&self.cc.clone(), &cc, cx);
                self.set_subject(prefixed("Re: ", &message.subject), window, cx);
                self.mode = Mode::Reply {
                    message: message.id.clone(),
                    all,
                };
                text = given.unwrap_or_default();
                self.editor
                    .update(cx, |editor, cx| editor.focus(window, cx));
            }
            Start::Forward(message) => {
                self.set_subject(prefixed("Fwd: ", &message.subject), window, cx);
                self.mode = Mode::Forward(message.id.clone());
                self.to.focus_handle(cx).focus(window, cx);
            }
            Start::Attached(message) => {
                self.set_subject(prefixed("Fwd: ", &message.subject), window, cx);
                self.messages
                    .push((message.id.clone(), message.subject.clone()));
                self.to.focus_handle(cx).focus(window, cx);
            }
        }
        self.sign(text, window, cx);
    }

    fn set_people(&self, field: &Entity<People>, addresses: &[String], cx: &mut Context<Self>) {
        let chosen = addresses.iter().map(|written| {
            let (name, address) = told::who(written);
            Someone {
                kind: "address".into(),
                id: address.clone(),
                name,
                email: Some(address),
                ..Default::default()
            }
        });
        let chosen = chosen.collect();
        field.update(cx, |field, cx| field.set(chosen, cx));
    }
    fn set_subject(&self, subject: String, window: &mut Window, cx: &mut Context<Self>) {
        self.subject
            .update(cx, |field, cx| field.set_value(subject, window, cx));
    }

    /// Puts the person's signature under what the mail begins with.
    fn sign(&mut self, text: String, window: &mut Window, cx: &mut Context<Self>) {
        if !text.is_empty() {
            self.write(Rich::plain(text.clone()), window, cx);
        }
        let own = self.of_mailbox(cx, |mailbox| mailbox.personal_settings == Some(true));
        if own != Some(true) {
            return;
        }
        let input = SignatureGetInput {
            mailbox: self.mailbox.clone(),
        };
        cx.call_in::<SignatureGet>(
            window,
            input,
            move |this, answer, window, cx| match answer {
                Ok(signature) if !signature.text.is_empty() => {
                    // What was typed while it was read stays above it.
                    let chosen = this.editor.read(cx).chosen(cx);
                    let written = this.editor.read(cx).rich().text.clone();
                    let signed = format!("{written}\n\n{}", signature.text);
                    this.editor.update(cx, |editor, cx| {
                        editor.set(Rich::plain(signed), window, cx);
                        editor.choose(chosen, cx);
                    });
                }
                Ok(_) => {}
                Err(error) => {
                    let reason = cx.problem(&error);
                    let given = [("reason", reason.to_string().into())];
                    toast(cx.text_with("mail.signature.missing", &given), window, cx);
                }
            },
        );
    }
    fn write(&mut self, rich: Rich, window: &mut Window, cx: &mut Context<Self>) {
        self.editor
            .update(cx, |editor, cx| editor.set(rich, window, cx));
    }

    fn read_identities(&mut self, cx: &mut Context<Self>) {
        let own = self.of_mailbox(cx, |mailbox| {
            mailbox.provider == "native" && mailbox.kind == "personal"
        });
        if own == Some(true) {
            cx.call::<GroupIdentities>(GroupIdentitiesInput {}, |this, answer, _| {
                this.identities = answer.map(|answer| answer.identities).unwrap_or_default();
            });
        }
    }

    /// Everyone it goes to.
    fn everyone(&self, cx: &gpui::App) -> Vec<String> {
        if let Some(merge) = &self.merge {
            return merge.addresses(cx);
        }
        [&self.to, &self.cc, &self.bcc]
            .into_iter()
            .flat_map(|field| field.read(cx).emails())
            .collect()
    }

    fn body(&self, cx: &gpui::App) -> (String, Option<String>) {
        let origin = Workspace::of(cx).api.address().to_string();
        let rich = self.editor.read(cx).rich();
        cards::added(&rich.text, rich.html(), &self.cards, &origin)
    }
    fn attachments(&self) -> Vec<NewFile> {
        self.files
            .iter()
            .filter_map(attach::File::to_send)
            .collect()
    }
    fn message_ids(&self) -> Option<Vec<String>> {
        let ids: Vec<_> = self
            .messages
            .iter()
            .map(|message| message.0.clone())
            .collect();
        (!ids.is_empty()).then_some(ids)
    }

    /// What all the files may weigh.
    fn limit(&self) -> i64 {
        let limits = self
            .status
            .as_ref()
            .and_then(|status| status.limits.as_ref());
        limits
            .and_then(|limits| limits.outbound_attachment_bytes)
            .filter(|most| *most > 0)
            .unwrap_or(MOST)
    }
}

/// An id no other message has.
fn fresh() -> String {
    ows_client::random::<16>()
}

/// Whom a reply goes to, and who gets a copy.
fn answered(
    message: &Message,
    me: &str,
    all: bool,
    to: Option<String>,
) -> (Vec<String>, Vec<String>) {
    let is_me = |one: &String| told::address(one).eq_ignore_ascii_case(me);
    let mine = is_me(&message.from);
    let reply_to = message.reply_to.clone().unwrap_or_default();
    let to = match to {
        Some(to) => vec![to],
        None if mine => message.to.clone(),
        None if !reply_to.is_empty() => reply_to,
        None => vec![message.from.clone()],
    };
    if !all {
        return (to, vec![]);
    }
    let mut others: Vec<String> = vec![];
    if !mine {
        let to_group = message
            .group_addresses
            .as_ref()
            .is_some_and(|groups| !groups.is_empty());
        others.extend(to_group.then(|| message.from.clone()));
        others.extend(message.to.iter().cloned());
    }
    others.extend(message.cc.iter().cloned());
    let mut cc: Vec<String> = vec![];
    for one in others {
        let known = |all: &[String]| {
            all.iter()
                .any(|had| told::address(had) == told::address(&one))
        };
        if !is_me(&one) && !known(&to) && !known(&cc) {
            cc.push(one);
        }
    }
    (to, cc)
}

/// The subject of an answer: marked as one, and only once.
fn prefixed(mark: &str, subject: &str) -> String {
    let bare = mark.trim_end();
    let marked = subject
        .get(..bare.len())
        .is_some_and(|start| start.eq_ignore_ascii_case(bare));
    if marked {
        subject.to_owned()
    } else {
        format!("{mark}{subject}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message(from: &str, to: &[&str], cc: &[&str]) -> Message {
        let list = |all: &[&str]| all.iter().map(ToString::to_string).collect();
        Message {
            from: from.into(),
            to: list(to),
            cc: list(cc),
            ..Default::default()
        }
    }

    #[test]
    fn a_reply_goes_to_whom_it_should() {
        let me = "ada@example.com";
        let got = message(
            "bob@example.com",
            &[me, "eve@example.com"],
            &["max@example.com"],
        );
        assert_eq!(answered(&got, me, false, None).0, ["bob@example.com"]);
        let (to, cc) = answered(&got, me, true, None);
        assert_eq!(to, ["bob@example.com"]);
        assert_eq!(cc, ["eve@example.com", "max@example.com"]);
        // To one's own message, one writes to the same people again.
        let mine = message(me, &["bob@example.com"], &["max@example.com"]);
        assert_eq!(answered(&mine, me, false, None).0, ["bob@example.com"]);
        assert_eq!(answered(&mine, me, true, None).1, ["max@example.com"]);
        let mut list = message("bob@example.com", &["team@example.com"], &[]);
        list.reply_to = Some(vec!["team@example.com".into()]);
        list.group_addresses = Some(vec!["team@example.com".into()]);
        assert_eq!(answered(&list, me, true, None).1, ["bob@example.com"]);
    }

    #[test]
    fn a_subject_is_marked_once() {
        assert_eq!(prefixed("Re: ", "Plan"), "Re: Plan");
        assert_eq!(prefixed("Re: ", "RE: Plan"), "RE: Plan");
        assert_eq!(prefixed("Fwd: ", "Re: Plan"), "Fwd: Re: Plan");
    }
}
