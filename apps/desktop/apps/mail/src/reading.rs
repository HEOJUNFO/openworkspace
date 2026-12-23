//! The conversation that is open: its messages one under the other, the read ones folded to a line, and what can be
//! done with all of it.

pub mod delivery;
pub mod files;
mod invite;
pub mod letter;
mod message;

use crate::known::{Mailbox, Message, Thread};
use crate::{
    ALL, Mail, View,
    act::{Act, acts},
    compose::Start,
    help::Help,
    list,
    pages::Key,
    side::able,
};
use gpui::{
    AnyElement, AppContext, Context, Div, Entity, IntoElement, Render, ScrollHandle, SharedString,
    Subscription, WeakEntity, Window, div, prelude::*, px,
};
use gpui_component::{button::Button, menu::DropdownMenu, scroll::ScrollableElement};
use letter::{Letter, Over};
use ows_api::mail::{
    DeliveryGet, DeliveryGetInput, DeliveryGetOutput, MessageMark, MessageMarkInput,
    StatusGetOutput, ThreadGet, ThreadGetInput,
};
use ows_ui::{
    Calls, Loaded, Named, Paints, Words,
    parts::{chip, column, failed, icon_button, quiet, row, symbol, waiting_rows},
};
use std::collections::{HashMap, HashSet};

pub struct Reading {
    mail: WeakEntity<Mail>,
    mailbox: String,
    /// The message that was opened: the conversation is the one it is in.
    message: String,
    thread: Loaded<Thread>,
    letters: HashMap<String, (Entity<Letter>, Subscription)>,
    /// Whether a message is unfolded. Until the reader turns it, the unread ones and the last are.
    unfolded: HashMap<String, bool>,
    /// The messages whose sender, recipients and times are shown in full.
    details: HashSet<String>,
    delivery: HashMap<String, DeliveryGetOutput>,
    invites: HashMap<String, invite::Answered>,
    /// Marked as read already, or left unread by the reader.
    marked: HashSet<String>,
    /// Where the link under the mouse leads.
    over: Option<SharedString>,
    help: Option<Entity<Help>>,
    scroll: ScrollHandle,
    placed: bool,
}

impl Reading {
    pub(crate) fn new(
        mail: WeakEntity<Mail>,
        mailbox: String,
        message: String,
        status: Option<StatusGetOutput>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let helps = status.as_ref().and_then(|status| status.assistant.as_ref());
        let help = helps
            .is_some_and(|assistant| assistant.state == "ready")
            .then(|| {
                let (reading, mailbox) = (cx.entity().downgrade(), mailbox.clone());
                cx.new(|_| Help::new(reading, mailbox))
            });
        let mut this = Self {
            mail,
            mailbox,
            message,
            thread: Loaded::Waiting,
            letters: HashMap::new(),
            unfolded: HashMap::new(),
            details: HashSet::new(),
            delivery: HashMap::new(),
            invites: HashMap::new(),
            marked: HashSet::new(),
            over: None,
            help,
            scroll: ScrollHandle::new(),
            placed: false,
        };
        this.read(cx);
        this
    }

    pub fn mailbox(&self) -> &str {
        &self.mailbox
    }
    pub fn thread(&self) -> Option<&Thread> {
        self.thread.ready()
    }
    /// Whether the conversation holds a message.
    pub fn holds(&self, key: &Key) -> bool {
        key.0 == self.mailbox
            && (key.1 == self.message || self.messages().iter().any(|message| message.id == key.1))
    }
    fn messages(&self) -> &[Message] {
        self.thread.ready().map_or(&[], |thread| &thread.messages)
    }
    fn keys(&self) -> Vec<Key> {
        let ids = self.messages().iter().map(|message| message.id.clone());
        ids.map(|id| (self.mailbox.clone(), id)).collect()
    }

    pub(crate) fn read(&mut self, cx: &mut Context<Self>) {
        let input = ThreadGetInput {
            mailbox: self.mailbox.clone(),
            message: self.message.clone(),
        };
        let name = format!("{} {}", self.mailbox, self.message);
        cx.read::<ThreadGet>(&name, input, |this, answer, cx| {
            this.thread.take(answer);
            this.took(cx);
        });
    }

    /// Opens what came, and tells the server what is read now.
    fn took(&mut self, cx: &mut Context<Self>) {
        let messages = self.messages().to_vec();
        for message in &messages {
            let known = self.letters.get(&message.id);
            if !known.is_some_and(|(letter, _)| letter.read(cx).is_of(message)) {
                let letter = cx.new(|cx| Letter::of(&self.mailbox, message, cx));
                let over = cx.subscribe(&letter, |this: &mut Self, _, over: &Over, cx| {
                    this.over = over.0.clone();
                    cx.notify();
                });
                self.letters.insert(message.id.clone(), (letter, over));
            }
            if message.unread && !self.unfolded.contains_key(&message.id) {
                self.unfolded.insert(message.id.clone(), true);
            }
            let sent = message.folders.iter().any(|folder| folder == "sent");
            if sent && message.draft != Some(true) {
                self.read_delivery(message.id.clone(), cx);
            }
        }
        self.mark_read(&messages, cx);
        cx.notify();
    }

    fn mark_read(&mut self, messages: &[Message], cx: &mut Context<Self>) {
        let foreign = self.of_mailbox(cx, |mailbox| {
            mailbox.provider == "native" && mailbox.kind == "delegated"
        });
        let unread = messages
            .iter()
            .filter(|message| message.unread && message.draft != Some(true));
        let unread: Vec<_> = unread
            .map(|message| message.id.clone())
            .filter(|id| !self.marked.contains(id))
            .collect();
        if unread.is_empty() || foreign != Some(false) {
            return;
        }
        self.marked.extend(unread.iter().cloned());
        let input = MessageMarkInput {
            mailbox: self.mailbox.clone(),
            messages: unread,
            seen: true,
        };
        cx.call::<MessageMark>(input, |this, answer, cx| {
            if answer.is_ok() {
                this.refresh_all(cx);
            }
        });
    }
    /// Lets the whole of Mail read again, which reads this conversation too: that waits until it is done here.
    fn refresh_all(&self, cx: &mut Context<Self>) {
        let mail = self.mail.clone();
        cx.defer(move |cx| {
            let _ = mail.update(cx, |mail, cx| mail.refresh(cx));
        });
    }
    fn of_mailbox<T>(&self, cx: &gpui::App, ask: impl Fn(&Mailbox) -> T) -> Option<T> {
        let mail = self.mail.upgrade()?;
        mail.read(cx).mailbox_of(&self.mailbox).map(ask)
    }

    fn read_delivery(&mut self, id: String, cx: &mut Context<Self>) {
        let input = DeliveryGetInput {
            mailbox: self.mailbox.clone(),
            message: id.clone(),
        };
        cx.call::<DeliveryGet>(input, move |this, answer, _| {
            if let Ok(answer) = answer {
                this.delivery.insert(id, answer);
            }
        });
    }

    fn is_unfolded(&self, at: usize, message: &Message) -> bool {
        let last = at + 1 == self.messages().len();
        let given = self.unfolded.get(&message.id).copied();
        given.unwrap_or(last || message.id == self.message)
    }
    /// Writes an answer, or sends the message on.
    pub(crate) fn answer(&self, start: Start, window: &mut Window, cx: &mut Context<Self>) {
        let mailbox = self.mailbox.clone();
        let _ = self.mail.update(cx, |mail, cx| {
            mail.compose(start, Some(mailbox), window, cx);
        });
    }

    fn act(&mut self, act: Act, window: &mut Window, cx: &mut Context<Self>) {
        let mut keys = self.keys();
        if act == Act::Unread {
            // The conversation waits again when its last message does.
            keys = keys.pop().into_iter().collect();
            self.marked.extend(keys.iter().map(|key| key.1.clone()));
        }
        let mail = self.mail.clone();
        // The mail may take this conversation away: that waits until it is done here.
        window.defer(cx, move |window, cx| {
            let _ = mail.update(cx, |mail, cx| {
                mail.act(keys, act, window, cx);
                if act == Act::Unread {
                    mail.close_reading(window, cx);
                }
            });
        });
    }

    fn draw_tools(&self, cx: &mut Context<Self>) -> Div {
        let mail = self.mail.upgrade();
        let shown = mail.as_ref().map(|mail| {
            let mail = mail.read(cx);
            let mailbox = mail.mailbox_of(&self.mailbox);
            let labels = mailbox.is_some_and(|mailbox| able(mailbox, "labels").is_ok())
                && mail.mailbox != ALL;
            (acts(mailbox, &self.place(), false), labels)
        });
        let (acts, labels) = shown.unwrap_or_default();
        let buttons = acts.into_iter().map(|act| {
            let (name, icon, text) = act.looks();
            icon_button(name, icon, cx.text(text))
                .on_click(cx.listener(move |this, _, window, cx| this.act(act, window, cx)))
                .named(format!("open {name}"))
        });
        let buttons: Vec<_> = buttons.collect();
        let messages: Vec<_> = self.messages().iter().map(|one| one.id.clone()).collect();
        let carried: Vec<_> = self
            .messages()
            .iter()
            .map(|one| one.labels.clone().unwrap_or_default())
            .collect();
        let label = mail.filter(|_| labels).map(|mail| {
            div().relative().named("open label").child(
                icon_button("label", "label", cx.text("mail.label.labels")).dropdown_menu(
                    move |menu, _, cx| {
                        Mail::label_menu(&mail, messages.clone(), carried.clone(), menu, cx)
                    },
                ),
            )
        });
        let folded = self.messages().len() > 1
            && !self
                .messages()
                .iter()
                .enumerate()
                .all(|(at, one)| self.is_unfolded(at, one));
        let fold = (self.messages().len() > 1).then(|| {
            let (icon, text) = if folded {
                ("unfold_more", "mail.read.unfoldAll")
            } else {
                ("unfold_less", "mail.read.foldAll")
            };
            icon_button("fold", icon, cx.text(text))
                .on_click(cx.listener(move |this, _, _, cx| {
                    let ids: Vec<_> = this.messages().iter().map(|one| one.id.clone()).collect();
                    this.unfolded = ids.into_iter().map(|id| (id, folded)).collect();
                    cx.notify();
                }))
                .named("fold")
        });
        row()
            .flex_none()
            .h(px(40.))
            .px(px(8.))
            .gap(px(2.))
            .border_b_1()
            .border_color(cx.paint().outline_variant)
            .child(
                icon_button("back", "arrow_back", cx.text("mail.web.back"))
                    .on_click(cx.listener(|this, _, window, cx| {
                        let mail = this.mail.clone();
                        window.defer(cx, move |window, cx| {
                            let _ = mail.update(cx, |mail, cx| mail.close_reading(window, cx));
                        });
                    }))
                    .named("back"),
            )
            .children(buttons)
            .children(label)
            .child(div().flex_1())
            .children(fold)
    }

    /// Where the conversation is, for what can be done with it: a search and a label hold messages of all folders.
    fn place(&self) -> View {
        let messages = self.messages();
        let within = |folder: &str| {
            messages
                .iter()
                .all(|one| one.folders.contains(&folder.into()))
        };
        if messages.is_empty() {
            View::Inbox
        } else if within("trash") {
            View::Trash
        } else if within("spam") {
            View::Spam
        } else if messages
            .iter()
            .any(|one| one.folders.contains(&"inbox".into()))
        {
            View::Inbox
        } else {
            View::All
        }
    }

    fn draw_subject(&self, thread: &Thread, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let mail = self.mail.upgrade();
        let labels = mail.map_or(vec![], |mail| mail.read(cx).labels.clone());
        let carried = labels.into_iter().filter(|label| {
            let mut all = thread.messages.iter();
            all.any(|one| one.labels.iter().flatten().any(|id| *id == label.id))
        });
        let chips = carried.map(|label| {
            chip(
                label.name,
                paint.secondary_container,
                paint.on_secondary_container,
            )
        });
        row()
            .flex_wrap()
            .gap(px(8.))
            .pt(px(16.))
            .pb(px(8.))
            .px(px(20.))
            .child(
                div()
                    .min_w_0()
                    .text_size(px(20.))
                    .line_height(px(28.))
                    .child(list::subject(&thread.subject, cx)),
            )
            .children(chips.collect::<Vec<_>>())
            .named("subject")
    }
}

impl Render for Reading {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let inside: AnyElement = match &self.thread {
            Loaded::Waiting => waiting_rows(6).into_any_element(),
            Loaded::Failed(error) => {
                failed(error, cx.listener(|this, _, _, cx| this.read(cx)), cx).into_any_element()
            }
            Loaded::Ready(thread) => {
                let thread = thread.clone();
                let first = self.first_to_read();
                let messages: Vec<_> = thread
                    .messages
                    .iter()
                    .enumerate()
                    .map(|(at, message)| self.draw_message(at, message, cx))
                    .collect();
                if !self.placed && first > 0 {
                    // Under the subject, the first message that is new comes into view.
                    self.scroll.scroll_to_top_of_item(first + 1);
                }
                self.placed = true;
                column()
                    .id("conversation")
                    .size_full()
                    .track_scroll(&self.scroll)
                    .overflow_y_scroll()
                    .child(self.draw_subject(&thread, cx))
                    .children(messages)
                    .children(self.help.clone().map(|help| help.into_any_element()))
                    .children(self.draw_answers(&thread, cx))
                    // Room for what is said at the bottom of the window.
                    .child(div().flex_none().h(px(88.)))
                    .into_any_element()
            }
        };
        column()
            .relative()
            .size_full()
            .bg(paint.surface)
            .child(self.draw_tools(cx))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(inside)
                    .vertical_scrollbar(&self.scroll),
            )
            .children(self.over.as_ref().map(|link| letter::draw_over(link, cx)))
    }
}

impl Reading {
    fn first_to_read(&self) -> usize {
        let messages = self.messages();
        let shown = messages
            .iter()
            .position(|one| self.unfolded.get(&one.id) == Some(&true));
        shown.unwrap_or(messages.len().saturating_sub(1))
    }

    /// The buttons under the last message. A message to a group can be answered to the group or to who wrote it.
    fn draw_answers(&self, thread: &Thread, cx: &mut Context<Self>) -> Option<Div> {
        let last = thread
            .messages
            .iter()
            .rev()
            .find(|one| one.draft != Some(true))?;
        let sends = self.of_mailbox(cx, |mailbox| mailbox.rights.send_as == Some(true));
        if sends != Some(true) {
            let note = quiet(cx.text("mail.web.readOnly"), cx);
            return Some(div().px(px(20.)).py(px(16.)).child(note).named("read-only"));
        }
        let groups = last.group_addresses.as_deref().unwrap_or_default();
        let mut answers: Vec<(String, &str, SharedString, Start)> = vec![];
        let reply = |to: Option<&String>| Start::Reply {
            message: Box::new(last.clone()),
            all: false,
            to: to.cloned(),
            text: None,
        };
        if !groups.is_empty() && last.from != self.mailbox && !groups.contains(&last.from) {
            let text = cx.text("mail.routing.replySender");
            answers.push((
                "reply-sender".into(),
                "reply",
                text,
                reply(Some(&last.from)),
            ));
        }
        for group in groups {
            let text = cx.text("mail.routing.replyGroup");
            let text = if groups.len() > 1 {
                format!("{text} \u{b7} {group}").into()
            } else {
                text
            };
            answers.push((
                format!("reply-group {group}"),
                "reply",
                text,
                reply(Some(group)),
            ));
        }
        let mut others = last.reply_to.iter().flatten();
        if groups.is_empty() || others.any(|to| !groups.contains(to) && *to != last.from) {
            answers.push((
                "reply".into(),
                "reply",
                cx.text("mail.web.reply"),
                reply(None),
            ));
        }
        let all = Start::Reply {
            message: Box::new(last.clone()),
            all: true,
            to: None,
            text: None,
        };
        answers.push((
            "reply-all".into(),
            "reply_all",
            cx.text("mail.web.replyAll"),
            all,
        ));
        let forward = Start::Forward(Box::new(last.clone()));
        answers.push((
            "forward".into(),
            "forward",
            cx.text("mail.web.forward"),
            forward,
        ));
        let buttons = answers.into_iter().map(|(name, icon, text, start)| {
            Button::new(SharedString::from(name.clone()))
                .outline()
                .icon(symbol(icon).size(px(18.)))
                .label(text)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.answer(start.clone(), window, cx);
                }))
                .named(name)
        });
        let buttons: Vec<_> = buttons.collect();
        Some(
            row()
                .flex_wrap()
                .gap(px(8.))
                .px(px(20.))
                .py(px(16.))
                .children(buttons),
        )
    }
}
