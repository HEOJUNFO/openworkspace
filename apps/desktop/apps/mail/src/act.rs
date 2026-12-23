//! What is done with messages: moved, marked, starred and labeled, one or many at once.

use crate::known::Mailbox;
use crate::{Mail, View, pages::Key, side::able};
use gpui::{App, Context, Entity, SharedString, Window};
use gpui_component::menu::PopupMenu;
use ows_api::mail::{
    MessageLabel, MessageLabelInput, MessageMark, MessageMarkInput, MessageMove, MessageMoveInput,
    MessageStar, MessageStarInput,
};
use ows_ui::{
    Calls, Words,
    parts::{menu_item, toast, toast_problem, toast_with},
};
use std::collections::BTreeMap;

/// How many messages one call takes.
const MOST: usize = 500;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Archive,
    Inbox,
    Spam,
    Trash,
    Read,
    Unread,
}
impl Act {
    /// Its name for the tour, its icon and its text.
    pub fn looks(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::Archive => ("archive", "archive", "mail.web.archive"),
            Self::Inbox => ("to-inbox", "move_to_inbox", "mail.web.moveToInbox"),
            Self::Spam => ("spam", "report", "mail.web.reportSpam"),
            Self::Trash => ("trash", "delete", "mail.web.delete"),
            Self::Read => ("read", "mark_email_read", "mail.files.markRead"),
            Self::Unread => ("unread", "mark_email_unread", "mail.web.markUnread"),
        }
    }
    /// The folder it moves to.
    fn to(self) -> Option<&'static str> {
        match self {
            Self::Archive => Some("archive"),
            Self::Inbox => Some("inbox"),
            Self::Spam => Some("spam"),
            Self::Trash => Some("trash"),
            Self::Read | Self::Unread => None,
        }
    }
}

/// What can be done with a message of a mailbox where it is shown.
pub(crate) fn acts(mailbox: Option<&Mailbox>, view: &View, unread: bool) -> Vec<Act> {
    let Some(mailbox) = mailbox else {
        return vec![];
    };
    let foreign = mailbox.provider == "native" && mailbox.kind == "delegated";
    if mailbox.rights.read != Some(true) || mailbox.state.as_deref() == Some("reconnect") || foreign
    {
        return vec![];
    }
    let (archives, trashes) = (
        able(mailbox, "archive").is_ok(),
        able(mailbox, "trash").is_ok(),
    );
    let mut out = vec![];
    if matches!(view, View::Trash | View::Spam) {
        if archives || trashes {
            out.push(Act::Inbox);
        }
    } else if *view != View::Drafts {
        if archives {
            out.push(Act::Archive);
        }
        if trashes && *view != View::Sent {
            out.push(Act::Spam);
        }
    }
    if trashes && *view != View::Trash {
        out.push(Act::Trash);
    }
    out.push(if unread { Act::Read } else { Act::Unread });
    out
}

/// The messages of each mailbox.
fn by_mailbox(keys: &[Key]) -> BTreeMap<String, Vec<String>> {
    let mut out: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (mailbox, id) in keys {
        out.entry(mailbox.clone()).or_default().push(id.clone());
    }
    out
}

impl Mail {
    pub(crate) fn act(
        &mut self,
        keys: Vec<Key>,
        act: Act,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if keys.is_empty() {
            return;
        }
        let Some(to) = act.to() else {
            return self.mark(keys, act == Act::Read, window, cx);
        };
        // Taking back is offered where it is known from which folder they came.
        let from = match self.view {
            View::Inbox => Some(Act::Inbox),
            View::Spam => Some(Act::Spam),
            View::Trash => Some(Act::Trash),
            _ => None,
        };
        self.move_all(keys, act, to, from, window, cx);
    }

    fn move_all(
        &mut self,
        keys: Vec<Key>,
        act: Act,
        to: &'static str,
        from: Option<Act>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let leaves = !matches!(self.view, View::Search(_) | View::Label(_) | View::All)
            || matches!(act, Act::Trash | Act::Spam);
        if leaves {
            self.pages.remove(&keys);
        }
        self.chosen.clear();
        let gone = self.reading.as_ref().is_some_and(|reading| {
            let open = reading.read(cx);
            keys.iter().any(|key| open.holds(key))
        });
        if gone && leaves {
            self.read_next(window, cx);
        }
        let calls: Vec<MessageMoveInput> = by_mailbox(&keys)
            .into_iter()
            .flat_map(|(mailbox, messages)| {
                messages
                    .chunks(MOST)
                    .map(|messages| MessageMoveInput {
                        mailbox: mailbox.clone(),
                        messages: messages.to_vec(),
                        to: to.into(),
                    })
                    .collect::<Vec<_>>()
            })
            .collect();
        let handle = window.window_handle();
        cx.work(
            move |api| {
                calls
                    .iter()
                    .try_for_each(|input| api.call::<MessageMove>(input).map(drop))
            },
            move |this, answer, cx| {
                this.refresh(cx);
                let mail = cx.entity();
                cx.defer(move |cx| {
                    let _ = handle.update(cx, |_, window, cx| match answer {
                        Ok(()) => say_moved(&mail, keys, act, from, window, cx),
                        Err(error) => toast_problem(&error, window, cx),
                    });
                });
            },
        );
        cx.notify();
    }

    fn mark(&mut self, keys: Vec<Key>, seen: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.pages.change(&keys, |message| message.unread = !seen);
        self.chosen.clear();
        for (mailbox, messages) in by_mailbox(&keys) {
            for messages in messages.chunks(MOST) {
                let input = MessageMarkInput {
                    mailbox: mailbox.clone(),
                    messages: messages.to_vec(),
                    seen,
                };
                cx.call_in::<MessageMark>(window, input, |this, answer, window, cx| {
                    this.refresh(cx);
                    if let Err(error) = answer {
                        toast_problem(&error, window, cx);
                    }
                });
            }
        }
        cx.notify();
    }

    pub(crate) fn star(
        &mut self,
        key: Key,
        starred: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.pages.change(std::slice::from_ref(&key), |message| {
            message.starred = Some(starred)
        });
        let input = MessageStarInput {
            mailbox: key.0,
            message: key.1,
            starred,
        };
        cx.call_in::<MessageStar>(window, input, |this, answer, window, cx| {
            this.refresh(cx);
            if let Err(error) = answer {
                toast_problem(&error, window, cx);
            }
        });
        cx.notify();
    }

    /// Puts a label on messages of the mailbox that is open, or takes it off.
    pub(crate) fn label(
        &mut self,
        messages: Vec<String>,
        label: String,
        on: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let (add, remove) = if on {
            (vec![label], vec![])
        } else {
            (vec![], vec![label])
        };
        let mailbox = match &self.reading {
            Some(reading) if self.current().is_none() => reading.read(cx).mailbox().to_owned(),
            _ => self.mailbox.clone(),
        };
        let input = MessageLabelInput {
            mailbox,
            messages,
            add: Some(add),
            remove: Some(remove),
        };
        cx.call_in::<MessageLabel>(window, input, |this, answer, window, cx| {
            this.refresh(cx);
            if let Err(error) = answer {
                toast_problem(&error, window, cx);
            }
        });
    }

    /// The labels, with a tick at those that all of the messages carry, and an entry for a new one.
    pub(crate) fn label_menu(
        mail: &Entity<Self>,
        messages: Vec<String>,
        carried: Vec<Vec<String>>,
        menu: PopupMenu,
        cx: &App,
    ) -> PopupMenu {
        let labels = mail.read(cx).labels.clone();
        let menu = menu.scrollable(true).label(cx.text("mail.label.labelAs"));
        let menu = labels.into_iter().fold(menu, |menu, label| {
            let on = !carried.is_empty() && carried.iter().all(|all| all.contains(&label.id));
            let (mail, messages) = (mail.clone(), messages.clone());
            let icon = if on { "check" } else { "label" };
            let item = menu_item(
                format!("put-label {}", label.name),
                icon,
                SharedString::from(label.name.clone()),
            );
            menu.item(item.on_click(move |_, window, cx| {
                mail.update(cx, |this, cx| {
                    this.label(messages.clone(), label.id.clone(), !on, window, cx);
                });
            }))
        });
        let mail = mail.clone();
        let create = menu_item("put-new-label", "add", cx.text("mail.label.createNew"));
        menu.separator().item(create.on_click(move |_, window, cx| {
            mail.update(cx, |this, cx| {
                this.ask_label(None, messages.clone(), window, cx)
            });
        }))
    }
}

/// Says where messages went, and takes them back when the person changes their mind.
fn say_moved(
    mail: &Entity<Mail>,
    keys: Vec<Key>,
    act: Act,
    from: Option<Act>,
    window: &mut Window,
    cx: &mut App,
) {
    let place = act.to().unwrap_or_default();
    let text = if keys.len() == 1 {
        cx.text(&format!("mail.web.moved.{place}"))
    } else {
        let given = [("count", keys.len().into())];
        cx.text_with(&format!("mail.web.movedMany.{place}"), &given)
    };
    let Some(from) = from.filter(|from| *from != act) else {
        return toast(text, window, cx);
    };
    let mail = mail.downgrade();
    toast_with(
        text,
        cx.text("mail.web.undo"),
        move |window, cx| {
            let keys = keys.clone();
            let _ = mail.update(cx, |this, cx| {
                this.move_all(keys, from, from.to().unwrap_or("inbox"), None, window, cx);
            });
        },
        window,
        cx,
    );
}
