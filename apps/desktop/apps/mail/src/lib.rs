//! Mail: the person's mailboxes with their folders and labels, the list, the conversation that is open beside it, and
//! what is being written. The page's app is `modules/mail/client/WebMail.tsx`.

mod act;
mod body;
mod compose;
mod help;
mod known;
mod list;
mod outbox;
mod pages;
mod reading;
mod search;
mod settings;
mod side;
#[cfg(test)]
mod tests;
mod told;

use crate::known::{Folder, Label, Mailbox};
use compose::{Composer, Start};
use gpui::{
    AnyWindowHandle, AppContext, Context, Entity, FocusHandle, IntoElement, Render, Subscription,
    UniformListScrollHandle, Window, div, prelude::*,
};
use gpui_component::input::{InputEvent, InputState};
use help::panel::{Closed, Panel};
use ows_api::mail::{
    FolderList, FolderListInput, MailboxList, MailboxListInput, MailboxWatch, MailboxWatchInput,
    MessageSearch, MessageSearchInput, StatusGet, StatusGetInput, StatusGetOutput,
};
use ows_ui::{
    CallError, Calls, Entry, Loaded, Page, Route, When, Words, Workspace, page,
    parts::{column, row, toast},
};
use pages::{Key, Pages};
use reading::Reading;
use std::{
    collections::{BTreeSet, HashMap, HashSet},
    ops::Range,
    time::Duration,
};

pub fn entry() -> Entry {
    ows_ui::texts::add(
        include_str!("../texts/en.json"),
        include_str!("../texts/zh-CN.json"),
    );
    Entry {
        id: "mail",
        name: "mail.name",
        icon: "mail",
        module: "mail",
        routes: &["mail"],
        pinned: false,
        admins: false,
        page: page!(Mail),
    }
}

/// Stands for the inboxes of all the person's mailboxes together, as in the page's addresses.
const ALL: &str = "__all__";
/// Under which name the client remembers the mailbox that was open last.
const LAST: &str = "mail/mailbox";

/// What the list shows of a mailbox.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum View {
    Inbox,
    Sent,
    Drafts,
    All,
    Spam,
    Trash,
    Search(String),
    Label(String),
}
impl View {
    const FOLDERS: [(Self, &'static str, &'static str); 6] = [
        (Self::Inbox, "inbox", "inbox"),
        (Self::Sent, "sent", "send"),
        (Self::Drafts, "drafts", "draft"),
        (Self::All, "all", "all_inbox"),
        (Self::Spam, "spam", "report"),
        (Self::Trash, "trash", "delete"),
    ];
    /// The folder's name in addresses and calls. A search and a label have none.
    fn folder(&self) -> Option<&'static str> {
        let found = Self::FOLDERS.iter().find(|(view, ..)| view == self)?;
        Some(found.1)
    }
    fn of_folder(name: &str) -> Option<Self> {
        let found = Self::FOLDERS
            .iter()
            .find(|(_, folder, _)| *folder == name)?;
        Some(found.0.clone())
    }
}

pub struct Mail {
    status: Loaded<StatusGetOutput>,
    mailboxes: Loaded<Vec<Mailbox>>,
    /// The address of the mailbox that is open, or `ALL`.
    mailbox: String,
    view: View,
    folders: Vec<Folder>,
    labels: Vec<Label>,
    /// How many unread messages wait in the inbox of each mailbox.
    unread: HashMap<String, i64>,
    pages: Pages,
    /// Why the list could not be read.
    problem: Option<CallError>,
    chosen: BTreeSet<Key>,
    /// The row the keys act on.
    cursor: Option<usize>,
    search: Entity<InputState>,
    options: Option<Entity<search::Options>>,
    reading: Option<Entity<Reading>>,
    composer: Option<Entity<Composer>>,
    /// Where the assistant answers questions.
    panel: Option<(Entity<Panel>, Subscription)>,
    sending: Option<outbox::Sending>,
    /// Drafts that are on their way out: until then they are still among the drafts, and not shown.
    held: HashSet<String>,
    /// Where a link led before the mailboxes were known.
    asked: Option<Route>,
    syncing: bool,
    scroll: UniformListScrollHandle,
    focus: FocusHandle,
    /// The window it is in, for what is said there later.
    window: Option<AnyWindowHandle>,
    /// Raised whenever another list is asked for, so that an answer that comes late is left alone.
    turn: usize,
    _subscriptions: Vec<Subscription>,
}

impl Mail {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let hint = cx.text("mail.web.searchMail");
        let search = cx.new(|cx| InputState::new(window, cx).placeholder(hint));
        let subscriptions = vec![
            cx.subscribe_in(&search, window, |this, search, event, window, cx| {
                let text = search.read(cx).value().trim().to_owned();
                match event {
                    InputEvent::PressEnter { .. } => this.search_for(&text, window, cx),
                    // Emptied, the field gives the folder back.
                    InputEvent::Change if text.is_empty() => {
                        if matches!(this.view, View::Search(_)) {
                            this.show(this.mailbox.clone(), View::Inbox, window, cx);
                        }
                    }
                    _ => {}
                }
            }),
            cx.follow(&["mail."], |this, cx| this.refresh(cx)),
        ];
        let mut this = Self {
            status: Loaded::Waiting,
            mailboxes: Loaded::Waiting,
            mailbox: String::new(),
            view: View::Inbox,
            folders: vec![],
            labels: vec![],
            unread: HashMap::new(),
            pages: Pages::default(),
            problem: None,
            chosen: BTreeSet::new(),
            cursor: None,
            search,
            options: None,
            reading: None,
            composer: None,
            panel: None,
            sending: None,
            held: HashSet::new(),
            asked: None,
            syncing: false,
            scroll: UniformListScrollHandle::new(),
            focus: cx.focus_handle(),
            window: Some(window.window_handle()),
            turn: 0,
            _subscriptions: subscriptions,
        };
        this.read(window, cx);
        compose::draw::keys(cx);
        this.keep_watched(cx);
        this.ask_after_kept(cx);
        this
    }

    fn read(&mut self, window: &Window, cx: &mut Context<Self>) {
        cx.read::<StatusGet>("", StatusGetInput {}, |this, answer, _| {
            this.status.take(answer);
        });
        let window = window.window_handle();
        cx.read::<MailboxList>("", MailboxListInput {}, move |this, answer, cx| {
            this.mailboxes.take(answer.map(|answer| answer.mailboxes));
            // The mailbox to open is chosen with the window, for what the link that waits may open in it.
            let this = cx.entity();
            cx.defer(move |cx| {
                let _ = window.update(cx, |_, window, cx| {
                    this.update(cx, |this, cx| this.begin(window, cx));
                });
            });
        });
    }

    /// Opens the mailbox that was open last, once the mailboxes are known, or where the link leads that waited.
    fn begin(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let known: Vec<String> = self
            .readable()
            .map(|mailbox| mailbox.address.clone())
            .collect();
        let Some(first) = known.first().cloned() else {
            return;
        };
        let there = |address: &String| known.contains(address) || address == ALL && known.len() > 1;
        if !there(&self.mailbox) {
            let last = Workspace::of(cx).store.choice::<String>(LAST);
            self.mailbox = last.filter(there).unwrap_or(first);
            self.show(self.mailbox.clone(), self.view.clone(), window, cx);
        }
        if let Some(route) = self.asked.take() {
            self.go(&route, window, cx);
        }
    }

    fn readable(&self) -> impl Iterator<Item = &Mailbox> {
        let all = self.mailboxes.ready().map_or(&[][..], Vec::as_slice);
        all.iter()
            .filter(|mailbox| mailbox.rights.read == Some(true))
    }
    fn mailbox_of(&self, address: &str) -> Option<&Mailbox> {
        self.mailboxes
            .ready()?
            .iter()
            .find(|mailbox| mailbox.address == address)
    }
    /// The mailbox that is open, or none where all inboxes are.
    fn current(&self) -> Option<&Mailbox> {
        self.mailbox_of(&self.mailbox)
    }
    /// The mailbox a new message is written from.
    fn sender(&self) -> Option<&Mailbox> {
        let sends = |mailbox: &&Mailbox| mailbox.rights.send_as == Some(true);
        self.current().filter(sends).or_else(|| {
            let own = |mailbox: &&Mailbox| sends(mailbox) && mailbox.kind == "personal";
            let mut all = self.mailboxes.ready()?.iter();
            all.clone()
                .find(own)
                .or_else(|| all.find(sends))
                .filter(|_| self.current().is_none())
        })
    }

    pub(crate) fn show(
        &mut self,
        mailbox: String,
        view: View,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.uncover(window);
        if self.mailbox != mailbox {
            self.folders.clear();
            self.labels.clear();
        }
        Workspace::of(cx).store.choose(LAST, &mailbox);
        self.pages = if mailbox == ALL {
            Pages::of(self.readable().map(|mailbox| mailbox.address.clone()))
        } else {
            Pages::of([mailbox.clone()])
        };
        self.mailbox = mailbox;
        let typed = match &view {
            View::Search(query) => query.clone(),
            _ => String::new(),
        };
        if self.search.read(cx).value() != typed.as_str() {
            self.search
                .update(cx, |search, cx| search.set_value(typed, window, cx));
        }
        self.view = view;
        self.problem = None;
        self.chosen.clear();
        self.cursor = None;
        self.options = None;
        self.reading = None;
        self.scroll.scroll_to_item(0, gpui::ScrollStrategy::Top);
        self.turn += 1;
        self.refresh(cx);
        cx.notify();
    }
    pub(crate) fn search_for(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        let mailbox = match self.current() {
            Some(mailbox) => mailbox.address.clone(),
            // A search is one mailbox's: the first stands for all of them.
            None => match self.readable().next() {
                Some(mailbox) => mailbox.address.clone(),
                None => return,
            },
        };
        let view = if text.is_empty() {
            View::Inbox
        } else {
            View::Search(text.to_owned())
        };
        self.show(mailbox, view, window, cx);
        self.focus.focus(window, cx);
    }

    /// Reads again what is counted on the left and shown in the list. What is there stays until the answer.
    pub(crate) fn refresh(&mut self, cx: &mut Context<Self>) {
        if self.mailbox.is_empty() {
            return;
        }
        self.read_folders(cx);
        self.pages.age();
        self.read_rows(0..0, cx);
        if let Some(reading) = &self.reading {
            reading.clone().update(cx, |reading, cx| reading.read(cx));
        }
        cx.notify();
    }

    fn read_folders(&mut self, cx: &mut Context<Self>) {
        let mailboxes: Vec<_> = self
            .readable()
            .filter(|mailbox| mailbox.state.as_deref() != Some("reconnect"))
            .map(|mailbox| mailbox.address.clone())
            .collect();
        for mailbox in mailboxes {
            let input = FolderListInput {
                mailbox: mailbox.clone(),
            };
            cx.read::<FolderList>(&mailbox.clone(), input, move |this, answer, _| {
                let Ok(answer) = answer else { return };
                let inbox = answer
                    .folders
                    .iter()
                    .find(|folder| folder.folder == "inbox");
                this.unread
                    .insert(mailbox.clone(), inbox.map_or(0, |inbox| inbox.unread));
                if this.mailbox == mailbox {
                    this.folders = answer.folders;
                    this.labels = answer.labels;
                }
            });
        }
    }

    fn query(&self, mailbox: &str, cx: &Context<Self>) -> MessageSearchInput {
        let mut query = match &self.view {
            View::Search(text) => search::parse(text, &cx.clock().zone),
            View::Label(label) => MessageSearchInput {
                label: Some(label.clone()),
                ..Default::default()
            },
            view => MessageSearchInput {
                folder: view.folder().map(str::to_owned),
                ..Default::default()
            },
        };
        query.mailbox = mailbox.to_owned();
        query
    }

    /// Asks for the pages of the list that are in view and not here.
    fn read_rows(&mut self, seen: Range<usize>, cx: &mut Context<Self>) {
        for (part, page) in self.pages.wanted(seen) {
            let mailbox = self.pages.parts[part].mailbox.clone();
            let mut input = self.query(&mailbox, cx);
            input.limit = Some(pages::PAGE as i64);
            input.position = Some((page * pages::PAGE) as i64);
            let turn = self.turn;
            let name = format!("{mailbox} {:?} {page}", self.view);
            cx.read::<MessageSearch>(&name, input, move |this, answer, cx| {
                if this.turn != turn {
                    return;
                }
                match answer {
                    Ok(answer) => {
                        this.problem = None;
                        this.tell_new(part, page, &answer, cx);
                        this.pages.take(part, page, answer);
                    }
                    Err(error) => {
                        this.pages.missed(part, page);
                        this.problem = Some(error);
                    }
                }
            });
        }
    }

    /// Says that mail arrived while the inbox was looked at. Whoever writes is not interrupted: the words would stand over
    /// the composer's buttons, and the list has the mail already.
    fn tell_new(
        &self,
        part: usize,
        page: usize,
        answer: &ows_api::mail::MessageSearchOutput,
        cx: &mut Context<Self>,
    ) {
        let known = &self.pages.parts[part];
        let first = known.known.then(|| self.pages.get(0)).flatten();
        let newest = answer.messages.first().filter(|newest| newest.unread);
        let (Some((_, first)), Some(newest)) = (first, newest) else {
            return;
        };
        let looks = self.view == View::Inbox && page == 0 && self.composer.is_none();
        if looks && newest.received_at > first.received_at {
            let text = cx.text("mail.web.newMail");
            cx.defer(move |cx| {
                if let Some(window) = cx.active_window() {
                    let _ = window.update(cx, |_, window, cx| toast(text, window, cx));
                }
            });
        }
    }

    /// The mail server tells of new mail as long as somebody watches the mailbox, and a watch ends by itself.
    fn keep_watched(&self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                let watched = this.update(cx, |this, cx| {
                    let mailboxes: Vec<_> = this
                        .pages
                        .parts
                        .iter()
                        .map(|part| part.mailbox.clone())
                        .collect();
                    for mailbox in &mailboxes {
                        let input = MailboxWatchInput {
                            mailbox: mailbox.clone(),
                        };
                        cx.call::<MailboxWatch>(input, |_, _, _| {});
                    }
                    !mailboxes.is_empty()
                });
                let Ok(watched) = watched else { return };
                let wait = if watched { 240 } else { 2 };
                cx.background_executor()
                    .timer(Duration::from_secs(wait))
                    .await;
            }
        })
        .detach();
    }

    /// Opens a conversation beside the list, or a draft to write on.
    /// What a person goes to is seen, also where the assistant's panel stood in its place.
    fn uncover(&mut self, window: &Window) {
        if list::panel_alone(window) {
            self.panel = None;
        }
    }
    pub(crate) fn open_message(&mut self, key: Key, window: &mut Window, cx: &mut Context<Self>) {
        self.uncover(window);
        self.cursor = self.pages.place(&key).or(self.cursor);
        if self.view == View::Drafts {
            return self.compose(Start::Draft(key.1), Some(key.0), window, cx);
        }
        let (this, status) = (cx.entity().downgrade(), self.status.ready().cloned());
        self.reading = Some(cx.new(|cx| Reading::new(this, key.0, key.1, status, window, cx)));
        cx.notify();
    }
    pub(crate) fn close_reading(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.reading = None;
        self.focus.focus(window, cx);
        cx.notify();
    }

    pub(crate) fn compose(
        &mut self,
        start: Start,
        mailbox: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mailbox = mailbox.or_else(|| Some(self.sender()?.address.clone()));
        let Some(mailbox) = mailbox else { return };
        let (this, before) = (cx.entity(), self.composer.take());
        // A composer asks the mail about its mailbox: that waits until it is done here.
        window.defer(cx, move |window, cx| {
            // What was being written is among the drafts, and the new message takes its place.
            if let Some(before) = before {
                before.update(cx, |before, cx| before.leave(cx));
            }
            let mail = this.downgrade();
            let composer = cx.new(|cx| Composer::new(mail, mailbox, start, window, cx));
            this.update(cx, |this, cx| {
                this.composer = Some(composer);
                cx.notify();
            });
        });
    }
}

impl Mail {
    /// Opens the panel where the assistant answers questions, or closes it.
    pub(crate) fn turn_panel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.panel.take().is_none() {
            let mailbox = self.current().or_else(|| self.sender());
            let Some(mailbox) = mailbox.map(|mailbox| mailbox.address.clone()) else {
                return;
            };
            let panel = cx.new(|cx| Panel::new(mailbox, window, cx));
            let closed = cx.subscribe(&panel, |this, _, _: &Closed, cx| {
                this.panel = None;
                cx.notify();
            });
            self.panel = Some((panel, closed));
            self.tell_panel(cx);
        }
        cx.notify();
    }
    /// Tells the panel which conversation is open.
    fn tell_panel(&self, cx: &mut Context<Self>) {
        let Some((panel, _)) = &self.panel else {
            return;
        };
        let (mailbox, message) = match &self.reading {
            Some(reading) => {
                let reading = reading.read(cx);
                let message = reading.thread().and_then(|thread| {
                    Some((thread.messages.last()?.id.clone(), thread.subject.clone()))
                });
                (reading.mailbox().to_owned(), message)
            }
            None => match self.current() {
                Some(mailbox) => (mailbox.address.clone(), None),
                None => return,
            },
        };
        panel.update(cx, |panel, cx| panel.look_at(mailbox, message, cx));
    }
}

impl Page for Mail {
    fn go(&mut self, route: &Route, window: &mut Window, cx: &mut Context<Self>) {
        if self.mailbox.is_empty() {
            self.asked = Some(route.clone());
            return;
        }
        if let Some(address) = route.get("composeTo") {
            return self.compose(Start::To(told::split(address)), None, window, cx);
        }
        if route.get("compose").is_some() {
            return self.compose(Start::New, None, window, cx);
        }
        if let Some(said) = route.get("connect").or(route.get("import")) {
            let known = ["denied", "unknown", "expired", "failed"];
            if let Some(reason) = known.iter().find(|reason| **reason == said) {
                toast(cx.text(&format!("mail.web.connect.{reason}")), window, cx);
            }
            return self.read(window, cx);
        }
        let Some(first) = route.part(1) else {
            return;
        };
        // From a notification, a search or an assistant: a message, and perhaps in which mailbox it is.
        if first == "message" || first == "m" {
            let Some(id) = route.part(2) else { return };
            let named = route
                .get("mailbox")
                .filter(|mailbox| self.mailbox_of(mailbox).is_some());
            let mailbox = named.map(str::to_owned).or_else(|| {
                let first = self
                    .readable()
                    .next()
                    .map(|mailbox| mailbox.address.clone());
                Some(self.mailbox.clone())
                    .filter(|open| open != ALL)
                    .or(first)
            });
            if let Some(mailbox) = mailbox {
                self.show(mailbox.clone(), View::Inbox, window, cx);
                self.open_message((mailbox, id.to_owned()), window, cx);
            }
            return;
        }
        let mailbox = first.to_owned();
        if mailbox != ALL && self.mailbox_of(&mailbox).is_none() {
            return;
        }
        let value = || route.part(3).unwrap_or_default().to_owned();
        let (view, message) = match route.part(2) {
            Some("search") => (View::Search(value()), route.part(4)),
            Some("label") => (View::Label(value()), route.part(4)),
            folder => {
                let view = folder.and_then(View::of_folder).unwrap_or(View::Inbox);
                (view, route.part(3))
            }
        };
        self.show(mailbox.clone(), view, window, cx);
        if let Some(message) = message.filter(|_| mailbox != ALL) {
            self.open_message((mailbox, message.to_owned()), window, cx);
        }
    }

    fn waiting(&self, _: &gpui::App) -> usize {
        self.unread.values().map(|unread| *unread as usize).sum()
    }
}

impl Render for Mail {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.tell_panel(cx);
        let panel = self.panel.as_ref().map(|panel| panel.0.clone());
        // In a small window the panel stands in the mail's place until it is closed.
        let covered = panel.is_some() && list::panel_alone(window);
        let main = (!covered).then(|| self.draw_main(window, cx));
        let composer = self.composer.clone();
        row()
            .relative()
            .size_full()
            .items_start()
            .child(self.draw_side(cx))
            .child(
                column()
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .child(
                        row()
                            .size_full()
                            .items_start()
                            .children(
                                main.map(|main| div().flex_1().min_w_0().h_full().child(main)),
                            )
                            .children(panel),
                    )
                    .children(self.draw_sending(cx))
                    .children(composer.map(|composer| {
                        div()
                            .absolute()
                            .size_full()
                            .top_0()
                            .left_0()
                            .child(composer)
                    })),
            )
    }
}
