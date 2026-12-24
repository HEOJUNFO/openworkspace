//! Chat: conversations on the left, the one that is open on the right. The page's app is `modules/chat/client`.

mod actions;
mod agent;
mod apps;
mod arrange;
mod ask;
mod attach;
mod banner;
mod book;
mod card;
mod catchup;
mod composer;
mod draft;
mod drive;
mod emoji;
mod faces;
mod feeds;
mod form;
mod format;
mod forward;
mod forwarding;
mod found;
mod head;
mod home;
mod kinds;
mod links;
mod manage;
mod mention;
mod menus;
mod message;
mod new;
mod notice;
mod panel;
mod picker;
mod place;
mod poll;
mod profile;
mod receipts;
mod rich;
mod rows;
mod run;
mod secretary;
mod sending;
mod settings;
mod side;
mod stickers;
mod survey;
mod task_card;
mod tasks;
mod text;
mod thread;
mod timeline;
mod translate;
mod vanish;
mod viewer;
mod wire;

use book::Book;
use feeds::{Counts, Feed};
use forwarding::Rules;
use found::{Found, Of};
use gpui::{
    AnyElement, App, AppContext, Context, Entity, IntoElement, ParentElement, Pixels, Render,
    SharedString, Styled, Subscription, Window, div, px,
};
use home::Home;
use menus::Popped;
use ows_api::chat;
use ows_ui::{
    Calls, Entry, Loaded, Named, Page, Paints, Route, Words, Workspace, open, page,
    parts::{column, empty, failed, heading, icon_button, main_head, quiet, row, waiting},
};
use panel::{Panel, Tool};
use place::{Place, RoomPlace};
use rows::Branches;
use std::collections::HashSet;
use timeline::Timeline;
use wire::{GetRoom, Room};

pub fn entry() -> Entry {
    ows_ui::texts::add(
        include_str!("../texts/en.json"),
        include_str!("../texts/zh-CN.json"),
    );
    Entry {
        id: "chat",
        name: "chat.name",
        icon: "chat",
        module: "chat",
        routes: &["chat"],
        pinned: true,
        admins: false,
        page: page!(Chat),
    }
}

pub struct Chat {
    book: Entity<Book>,
    place: Place,
    home: Entity<Home>,
    /// The last list of what was found. It is kept, so that coming back to it finds it as it was.
    found: Option<Entity<Found>>,
    /// What another app told, where that is open, and how much of it is unread.
    feed: Option<Entity<Feed>>,
    counts: Entity<Counts>,
    room: Loaded<Entity<Timeline>>,
    /// The thread that is open beside the conversation, by the message it began with.
    thread: Option<(String, Entity<Timeline>)>,
    /// What else is open beside the conversation.
    tool: Option<Tool>,
    panel: Option<Entity<Panel>>,
    menu: Option<Popped>,
    /// The sections of the list that show everything for now, and the one whose height is drawn.
    whole: HashSet<String>,
    drawn: Option<side::Drawn>,
    /// The threads that are unfolded below their conversations in the list.
    branches: Entity<Branches>,
    /// Conversations open beside the list of Home.
    split: bool,
    _follows: Vec<Subscription>,
    /// What a link led to that is not there any more, in words.
    gone: Option<SharedString>,
    /// What is forwarded from the open space by itself, and into it.
    rules: Option<Entity<Rules>>,
    /// Hears what becomes of the open conversation.
    _kept_up: Option<Subscription>,
}

impl Chat {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        format::keys(cx);
        let book = cx.new(Book::new);
        let split = Workspace::of(cx).store.choice(settings::SPLIT);
        let split = split.unwrap_or(false);
        let home = cx.new(|cx| Home::new(book.clone(), cx));
        let follows = cx.observe(&book, |_, _, cx| cx.notify());
        let counts = cx.new(Counts::new);
        let branches = cx.new(Branches::new);
        let unfolded = cx.observe(&branches, |_, _, cx| cx.notify());
        let counted = cx.observe(&counts, |_, _, cx| cx.notify());
        let asked = cx.subscribe_in(&home, window, |this, _, asked: &home::Asked, window, cx| {
            this.room_menu(&asked.room, asked.at, window, cx);
        });
        let mut this = Self {
            book,
            place: Place::Home,
            home,
            found: None,
            feed: None,
            counts,
            room: Loaded::Waiting,
            thread: None,
            tool: None,
            panel: None,
            menu: None,
            whole: HashSet::new(),
            drawn: None,
            branches,
            split: false,
            _follows: vec![follows, asked, counted, unfolded],
            gone: None,
            rules: None,
            _kept_up: None,
        };
        this.set_split(split, cx);
        this
    }

    fn set_split(&mut self, split: bool, cx: &mut Context<Self>) {
        self.split = split;
        self.home.update(cx, |home, cx| {
            home.beside = split;
            cx.notify();
        });
        cx.notify();
    }

    /// Whether this is still where the person is: they may have gone on while something was read.
    fn is_at(&self, place: &RoomPlace) -> bool {
        matches!(&self.place, Place::Room(now) if now.room == place.room)
    }

    fn open_room(&mut self, place: RoomPlace, window: &mut Window, cx: &mut Context<Self>) {
        self.room = Loaded::Waiting;
        self.thread = None;
        self.panel = None;
        self.follow_link(place, window, cx, Self::read_room);
    }
    fn read_room(&mut self, place: RoomPlace, window: &mut Window, cx: &mut Context<Self>) {
        let input = chat::ConversationGetInput {
            conversation: place.room.clone(),
            omit_preview: Some(true),
            ..Default::default()
        };
        cx.call_in::<GetRoom>(window, input, move |this, answer, window, cx| {
            if !this.is_at(&place) {
                return;
            }
            match answer {
                Ok(room) => {
                    let message = place.message.clone().filter(|_| place.thread.is_none());
                    let (book, ask) = (this.book.clone(), place.ask.clone());
                    let timeline = |cx: &mut Context<Timeline>| {
                        Timeline::new(book, room, None, message, window, cx)
                    };
                    let timeline = cx.new(timeline);
                    if let Some(agent) = ask {
                        ask::open(&timeline.read(cx).room.clone(), &agent, window, cx);
                    }
                    this._kept_up = Some(cx.observe(&timeline, Self::keep_panel_up));
                    let space = timeline.read(cx).room.is_space();
                    this.rules = space.then(|| {
                        let rules = cx.new(|cx| Rules::new(place.room.clone(), cx));
                        cx.observe(&rules, |_, _, cx| cx.notify()).detach();
                        rules
                    });
                    this.room = Loaded::Ready(timeline);
                    this.open_thread(&place, window, cx);
                    this.use_tool(this.tool, window, cx);
                }
                Err(error) => this.room = Loaded::Failed(error),
            }
            cx.notify();
        });
    }
    /// Goes to another place in the conversation that is open.
    fn go_on(&mut self, place: RoomPlace, window: &mut Window, cx: &mut Context<Self>) {
        if let (Loaded::Ready(timeline), None, Some(message)) =
            (&self.room, &place.thread, &place.message)
        {
            timeline.update(cx, |timeline, cx| timeline.jump(message, window, cx));
        }
        self.open_thread(&place, window, cx);
        cx.notify();
    }

    /// What stands beside a conversation shows it as it is now.
    fn keep_panel_up(&mut self, timeline: Entity<Timeline>, cx: &mut Context<Self>) {
        let Some(panel) = self.panel.clone() else {
            return;
        };
        let room = &timeline.read(cx).room;
        if panel.read(cx).room != *room {
            let room = room.clone();
            panel.update(cx, |panel, cx| {
                panel.room = room;
                cx.notify();
            });
        }
    }

    /// Reads the open conversation from the beginning.
    fn open_again(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Place::Room(place) = self.place.clone() {
            self.open_room(place, window, cx);
        }
    }

    /// Shows the thread a place names, or none.
    fn open_thread(&mut self, place: &RoomPlace, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(thread), Loaded::Ready(room)) = (&place.thread, &self.room) else {
            self.thread = None;
            return;
        };
        if let Some((open, timeline)) = &self.thread
            && open == thread
        {
            if let Some(message) = &place.message {
                timeline.update(cx, |timeline, cx| timeline.jump(message, window, cx));
            }
            return;
        }
        let (book, room) = (self.book.clone(), room.read(cx).room.clone());
        let (root, message) = (Some(thread.clone()), place.message.clone());
        let timeline = cx.new(|cx| Timeline::new(book, room, root, message, window, cx));
        self.thread = Some((thread.clone(), timeline));
    }

    /// Opens something beside the conversation, or closes it.
    fn use_tool(&mut self, tool: Option<Tool>, window: &mut Window, cx: &mut Context<Self>) {
        self.tool = tool;
        self.panel = None;
        if let (Some(tool), Some(room)) = (tool, self.shown_room(cx)) {
            let book = self.book.clone();
            let panel = cx.new(|cx| Panel::new(book, room, tool, window, cx));
            self.panel = Some(panel);
            // Both stand in the same place, and what was asked for last is what is wanted.
            if self.thread.is_some()
                && let Place::Room(place) = &self.place
            {
                open(RoomPlace::of(&place.room).route(), window, cx);
            }
        }
        cx.notify();
    }
    /// Shows the threads of a conversation.
    fn browse_threads(&mut self, room: &str, window: &mut Window, cx: &mut Context<Self>) {
        if matches!(&self.place, Place::Room(place) if place.room == room) {
            self.use_tool(Some(Tool::Threads), window, cx);
        } else {
            self.tool = Some(Tool::Threads);
            open(RoomPlace::of(room).route(), window, cx);
        }
    }

    /// The conversation that is open, with what the list knows of how the person keeps it.
    fn shown_room(&self, cx: &App) -> Option<Room> {
        let mut room = self.room.ready()?.read(cx).room.clone();
        if let Some(kept) = self.book.read(cx).room(&room.id) {
            room.0.starred = kept.starred;
            room.0.pinned_at = kept.pinned_at;
            room.0.muted = kept.0.muted;
            room.0.notify = kept.0.notify.clone();
            room.0.conversation_paused_until = kept.conversation_paused_until;
            room.0.blocked_by_me = kept.blocked_by_me;
        }
        Some(room)
    }

    /// How the width of the window is shared now.
    fn shares(&self, window: &Window, cx: &App) -> Shares {
        let free = window.viewport_size().width - APPS - LISTS;
        let beside =
            matches!(self.place, Place::Room(_)) && (self.thread.is_some() || self.panel.is_some());
        let pane = (free * 0.43).clamp(px(320.), px(400.));
        let left = if beside { free - pane } else { free };
        let home = left >= HOME + LEAST;
        let room = if self.split && home {
            left - HOME
        } else {
            left
        };
        // The name of the space's agent stands beside the buttons, too.
        let open = self.room.ready();
        let agent = open.is_some_and(|open| open.read(cx).room.agent.is_some());
        Shares {
            pane,
            covers: beside && left < LEAST,
            home,
            narrow: room < px(if agent { 620. } else { 480. }),
        }
    }

    /// What stands to the right of the conversation, or in its place: a thread, or one of its tools.
    fn beside(&self, shares: &Shares, cx: &mut Context<Self>) -> Option<AnyElement> {
        let Place::Room(place) = &self.place else {
            return None;
        };
        let pane = column().relative().h_full();
        let pane = if shares.covers {
            pane.flex_1().min_w_0()
        } else {
            let line = cx.paint().outline_variant;
            pane.w(shares.pane)
                .flex_none()
                .border_l_1()
                .border_color(line)
        };
        let body = |view: AnyElement| div().flex_1().min_h_0().child(view);
        if let Some((_, timeline)) = &self.thread {
            let back = RoomPlace {
                beside_home: place.beside_home,
                ..RoomPlace::of(&place.room)
            };
            let close = icon_button("close-thread", "close", cx.text("chat.closeThread"))
                .on_click(move |_, window, cx| open(back.route(), window, cx))
                .named("close-thread");
            let name = timeline.read(cx).room.name(cx);
            let tools = timeline.update(cx, |timeline, cx| timeline.thread_tools(cx));
            let title = column()
                .flex_1()
                .min_w_0()
                .child(heading(cx.text("chat.thread")))
                .child(quiet(name, cx).truncate());
            let head = main_head(cx)
                .h(px(60.))
                .child(title)
                .children(tools)
                .child(close);
            let body = body(timeline.clone().into_any_element());
            return Some(
                pane.child(head)
                    .child(body)
                    .named("thread")
                    .into_any_element(),
            );
        }
        let panel = self.panel.as_ref()?;
        let close = icon_button("close-panel", "close", cx.text("chat.close"))
            .on_click(cx.listener(|this, _, window, cx| this.use_tool(None, window, cx)))
            .named("close-panel");
        let title = heading(cx.text(panel.read(cx).tool.label())).flex_1();
        let head = main_head(cx).h(px(60.)).child(title).child(close);
        let body = body(panel.clone().into_any_element());
        Some(
            pane.child(head)
                .child(body)
                .named("panel")
                .into_any_element(),
        )
    }

    fn nothing_open(cx: &App) -> AnyElement {
        let (title, lead) = ("chat.noConversationOpen", "chat.noConversationHint");
        empty("chat", cx.text(title), Some(cx.text(lead)), cx).into_any_element()
    }

    fn main(&self, shares: &Shares, cx: &mut Context<Self>) -> AnyElement {
        let place = match &self.place {
            Place::App(_) => {
                let feed = self.feed.clone().map(|feed| feed.into_any_element());
                return feed.unwrap_or_else(|| Self::nothing_open(cx));
            }
            _ if self.book.read(cx).absent => {
                let (title, lead) = ("chat.notSetUp", "chat.notSetUpHint");
                let words = empty("chat", cx.text(title), Some(cx.text(lead)), cx);
                return words.named("not-set-up").into_any_element();
            }
            Place::Home | Place::Threads if self.split && shares.home => {
                return self.beside_home(Self::nothing_open(cx), cx);
            }
            Place::Home | Place::Threads => return self.home.clone().into_any_element(),
            Place::Room(place) => place,
            _ => {
                let found = self.found.clone().map(|found| found.into_any_element());
                return found.unwrap_or_else(|| Self::nothing_open(cx));
            }
        };
        let conversation = match &self.room {
            Loaded::Waiting => waiting(cx).into_any_element(),
            Loaded::Failed(error) => {
                let again = cx.listener(|this, _, window, cx| this.open_again(window, cx));
                failed(error, again, cx).into_any_element()
            }
            Loaded::Ready(timeline) => {
                let mut unsent = timeline.read(cx).unsent.len();
                if let Some((_, thread)) = &self.thread {
                    unsent += thread.read(cx).unsent.len();
                }
                let above = self.shown_room(cx).map(|room| {
                    let head = self.head(&room, shares.narrow, cx).into_any_element();
                    let banners = self.banners(&room, unsent, cx);
                    column().flex_none().child(head).children(banners)
                });
                column()
                    .size_full()
                    .min_w_0()
                    .children(above)
                    .child(div().flex_1().min_h_0().child(timeline.clone()))
                    .into_any_element()
            }
        };
        if place.beside_home && self.split && shares.home {
            self.beside_home(conversation, cx)
        } else {
            conversation
        }
    }
    /// The list of Home with something beside it.
    fn beside_home(&self, view: AnyElement, cx: &App) -> AnyElement {
        let list = div()
            .w(HOME)
            .flex_none()
            .h_full()
            .border_r_1()
            .border_color(cx.paint().outline_variant)
            .child(self.home.clone());
        row()
            .items_start()
            .size_full()
            .child(list)
            .child(div().flex_1().min_w_0().h_full().child(view))
            .into_any_element()
    }
}

/// What the bar of apps, the list of conversations and the list of Home take of the window's width, and the least a
/// conversation can be read in.
const APPS: Pixels = px(72.);
const LISTS: Pixels = px(272.);
const HOME: Pixels = px(360.);
const LEAST: Pixels = px(360.);

/// How the width of the window is shared.
struct Shares {
    /// What stands on the right takes this much,
    pane: Pixels,
    /// or the conversation's place, where there is no room for both.
    covers: bool,
    /// The list of Home has room beside a conversation.
    home: bool,
    /// The conversation has too little room for all of its buttons.
    narrow: bool,
}

impl Page for Chat {
    fn go(&mut self, route: &Route, window: &mut Window, cx: &mut Context<Self>) {
        match route.get("create") {
            Some("conversation") => self.new_conversation(window, cx),
            Some("space") => self.new_space(window, cx),
            _ => {}
        }
        let place = Place::read(route);
        let members = route.get("manage") == Some("members");
        if members {
            self.tool = Some(Tool::Members);
        }
        if place == self.place {
            return;
        }
        let before = std::mem::replace(&mut self.place, place.clone());
        let open_now = match &place {
            Place::Room(place) => Some((place.room.clone(), place.thread.clone())),
            _ => None,
        };
        self.home.update(cx, |home, cx| {
            home.open = open_now;
            if matches!(place, Place::Home | Place::Threads) {
                home.show_threads(place == Place::Threads, cx);
            }
            cx.notify();
        });
        if let Some(of) = Of::place(&place) {
            let kept = self
                .found
                .as_ref()
                .is_some_and(|found| found.read(cx).of == of);
            if !kept {
                let book = self.book.clone();
                self.found = Some(cx.new(|cx| Found::new(book, of, window, cx)));
            }
        }
        if let Place::App(app) = &place {
            let app = app.clone();
            self.feed = Some(cx.new(|cx| Feed::new(app, cx)));
        }
        if let Place::Room(place) = place {
            // Another place in the conversation that is open leaves the conversation as it is.
            let here = matches!(&before, Place::Room(before) if before.room == place.room);
            if !here && !members && self.tool != Some(Tool::Threads) {
                self.tool = None;
            }
            match &self.room {
                Loaded::Ready(timeline) if here => {
                    if let Some(agent) = &place.ask {
                        ask::open(&timeline.read(cx).room.clone(), agent, window, cx);
                    }
                    self.follow_link(place, window, cx, Self::go_on);
                }
                _ => self.open_room(place, window, cx),
            }
        }
        cx.notify();
    }
    fn waiting(&self, cx: &App) -> usize {
        self.book.read(cx).waiting()
    }
}

impl Render for Chat {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let shares = self.shares(window, cx);
        let main = (!shares.covers).then(|| {
            let main = self.main(&shares, cx);
            div().flex_1().min_w_0().h_full().child(main)
        });
        row()
            .items_start()
            .size_full()
            .child(self.side(cx))
            .children(main)
            .children(self.beside(&shares, cx))
            .children(self.menu.as_ref().map(Popped::draw))
    }
}

#[cfg(test)]
mod tests {
    /// What begins like the id of a text and is none, apart from the capabilities the client calls: names the server
    /// gives, and names under which something is kept.
    const NO_TEXTS: [&str; 10] = [
        "chat.agent.decision",
        "chat.agent.welcome",
        "chat.externalMessaging",
        "chat.externalSpaces",
        "chat.groups",
        "chat.join.admit",
        "chat.message",
        "chat.secretary.prepare",
        "chat.section.places",
        "chat.split",
    ];

    /// The code of a folder and of those in it.
    fn read(folder: &std::path::Path, code: &mut Vec<String>) {
        for file in std::fs::read_dir(folder).unwrap() {
            let path = file.unwrap().path();
            if path.is_dir() {
                read(&path, code);
            } else {
                code.push(std::fs::read_to_string(path).unwrap());
            }
        }
    }

    #[test]
    fn every_text_is_there_in_both_languages() {
        let mut code = vec![];
        read(
            std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/src")),
            &mut code,
        );
        let called = include_str!("../../../api/used/chat.txt").lines();
        for word in called.chain(NO_TEXTS) {
            for code in &mut code {
                *code = code.replace(&format!("\"{word}\""), "\"\"");
            }
        }
        let code: Vec<&str> = code.iter().map(String::as_str).collect();
        ows_ui::texts::check(
            include_str!("../texts/en.json"),
            include_str!("../texts/zh-CN.json"),
            &code,
            &["chat."],
        );
    }
}
