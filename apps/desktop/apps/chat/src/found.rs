//! Messages from anywhere, each with where it is: mentions, starred ones, threads and what a search finds; and the
//! spaces one can join.

mod lines;
mod narrow;

pub use narrow::sieve_button;

use crate::book::Book;
use crate::feeds;
use crate::place::{Place, Terms};
use crate::wire::{FindPosts, ListMentions, ListThreads, Post};
use gpui::{
    App, AppContext, Context, Entity, IntoElement, ListAlignment, ListState, ParentElement, Render,
    Styled, Subscription, Window, div, list, px,
};
use gpui_component::calendar::Date;
use gpui_component::date_picker::{DatePickerEvent, DatePickerState};
use gpui_component::input::{Input, InputEvent, InputState};
use ows_api::{
    chat,
    notifications::{NotificationList, NotificationListInput, notification_list::Notification},
};
use ows_ui::parts::{column, empty, failed, heading, main_head, symbol, waiting};
use ows_ui::{CallError, Calls, Loaded, Named, When, Words, open};
use std::collections::HashSet;

/// What the list is of.
#[derive(Clone, Debug, PartialEq)]
pub enum Of {
    Mentions,
    Starred,
    Browse,
    /// Threads of a conversation.
    Threads(String),
    Search(Terms),
}
impl Of {
    pub fn place(place: &Place) -> Option<Self> {
        Some(match place {
            Place::Mentions => Self::Mentions,
            Place::Starred => Self::Starred,
            Place::Browse => Self::Browse,
            Place::Search(terms) => Self::Search(terms.clone()),
            _ => return None,
        })
    }
}

enum Line {
    Heading(&'static str),
    Nothing(&'static str),
    /// A message, and the name of its conversation where the list says it.
    Post(Box<Post>, Option<String>),
    /// What another app told, where it names the person.
    Notice(Box<Notification>),
    Room(String),
    Space(Box<chat::conversation_browse::Conversation>),
}
/// Where the next page begins: after a place in the conversation, or at a mark the search gave.
enum Next {
    Before(i64),
    Cursor(String),
}
const PAGE: i64 = 30;

/// Which threads are shown.
#[derive(Clone, Copy, Default, PartialEq)]
struct Sieve {
    resolution: Option<&'static str>,
    followed: bool,
    unread: bool,
}

pub struct Found {
    book: Entity<Book>,
    pub of: Of,
    lines: Loaded<Vec<Line>>,
    next: Option<Next>,
    more: bool,
    list: ListState,
    words: Entity<InputState>,
    days: Entity<DatePickerState>,
    sieve: Sieve,
    /// Mentions in other apps that are older than the messages that are read so far.
    told: Vec<Notification>,
    /// The spaces that were asked for and wait for a manager.
    requested: HashSet<String>,
    turn: usize,
    _follows: Vec<Subscription>,
}

impl Found {
    pub fn new(book: Entity<Book>, of: Of, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let (hint, typed) = match &of {
            Of::Search(terms) => ("chat.searchWords", terms.words.clone()),
            Of::Threads(_) => ("chat.thread.search", String::new()),
            _ => ("chat.search", String::new()),
        };
        let hint = cx.text(hint);
        let words = cx.new(|cx| {
            let words = InputState::new(window, cx);
            words.placeholder(hint).default_value(typed)
        });
        let days = cx.new(|cx| DatePickerState::range(window, cx));
        if let Of::Search(terms) = &of {
            let day = |day: &Option<String>| day.as_ref()?.parse().ok();
            let range = Date::Range(day(&terms.after), day(&terms.before));
            days.update(cx, |days, cx| days.set_date(range, window, cx));
            words.update(cx, |words, cx| words.focus(window, cx));
        }
        let typed = cx.subscribe_in(&words, window, |this, _, event, window, cx| match event {
            InputEvent::PressEnter { .. } => this.submit(window, cx),
            InputEvent::Change if !matches!(this.of, Of::Search(_)) => this.soon(cx),
            _ => {}
        });
        let picked = cx.subscribe_in(&days, window, |this, _, _: &DatePickerEvent, window, cx| {
            this.submit(window, cx);
        });
        let mut this = Self {
            book,
            of,
            lines: Loaded::Waiting,
            next: None,
            more: false,
            list: ListState::new(0, ListAlignment::Top, px(400.)),
            words,
            days,
            sieve: Sieve::default(),
            told: vec![],
            requested: HashSet::new(),
            turn: 0,
            _follows: vec![typed, picked],
        };
        this.read(cx);
        let kinds: &[&'static str] = match &this.of {
            Of::Search(_) => &[],
            Of::Browse => &["chat.conversation.", "chat.membership."],
            Of::Starred => &["chat.message.", "chat.conversation.", "chat.preference."],
            // A mention counts a while after it was written, when the workspace tells of it.
            Of::Mentions => &["chat.message.", "chat.notification.", "notifications."],
            Of::Threads(_) => &["chat.message.", "chat.thread.", "chat.read."],
        };
        if !kinds.is_empty() {
            let follows = cx.follow(kinds, Self::refresh);
            this._follows.push(follows);
        }
        this
    }

    fn terms(&self, cx: &App) -> Terms {
        let Of::Search(terms) = &self.of else {
            return Terms::default();
        };
        let (after, before) = match self.days.read(cx).date() {
            Date::Range(after, before) => (after, before),
            Date::Single(day) => (day, day),
        };
        let day = |day: Option<jiff::civil::Date>| day.map(|day| day.to_string());
        Terms {
            words: self.words.read(cx).value().trim().to_owned(),
            after: day(after),
            before: day(before),
            ..terms.clone()
        }
    }
    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if matches!(self.of, Of::Search(_)) {
            self.look(self.terms(cx), window, cx);
        } else {
            self.read(cx);
        }
    }
    /// Searches for something else. The address follows, so that one can come back to it.
    fn look(&mut self, terms: Terms, window: &mut Window, cx: &mut Context<Self>) {
        self.of = Of::Search(terms.clone());
        self.read(cx);
        open(Place::Search(terms).route(), window, cx);
    }
    /// Looks once the person stopped writing.
    fn soon(&mut self, cx: &mut Context<Self>) {
        self.turn += 1;
        let turn = self.turn;
        cx.spawn(async move |this, cx| {
            let pause = std::time::Duration::from_millis(200);
            cx.background_executor().timer(pause).await;
            let _ = this.update(cx, |this, cx| {
                if this.turn == turn {
                    this.read(cx);
                }
            });
        })
        .detach();
    }

    pub fn read(&mut self, cx: &mut Context<Self>) {
        self.lines = Loaded::Waiting;
        self.list.reset(0);
        self.refresh(cx);
    }
    /// Reads the first page again; what is shown stays until it is there.
    fn refresh(&mut self, cx: &mut Context<Self>) {
        self.next = None;
        self.more = false;
        self.turn += 1;
        self.page(None, cx);
        cx.notify();
    }
    fn further(&mut self, cx: &mut Context<Self>) {
        if !self.more
            && let Some(next) = self.next.take()
        {
            self.more = true;
            self.page(Some(next), cx);
        }
    }

    fn page(&mut self, from: Option<Next>, cx: &mut Context<Self>) {
        let turn = self.turn;
        let later = from.is_some();
        let (before, cursor) = match from {
            Some(Next::Before(at)) => (Some(at), None),
            Some(Next::Cursor(mark)) => (None, Some(mark)),
            None => (None, None),
        };
        let words = self.words.read(cx).value().trim().to_owned();
        match self.of.clone() {
            Of::Mentions => {
                let unread = self.sieve.unread;
                let sources =
                    Some(feeds::mention_sources(cx)).filter(|all| !later && !all.is_empty());
                cx.work(
                    move |api| mentions(&api, before, unread, sources),
                    move |this, found, cx| {
                        let found = found.map(|(posts, next, told)| {
                            if !later {
                                this.told = told;
                            }
                            (next.map(Next::Before), this.mixed(posts, next.is_some()))
                        });
                        this.took(turn, later, found, cx);
                    },
                );
            }
            Of::Starred => {
                let limit = Some(PAGE);
                let input = chat::StarredListInput { limit, cursor };
                cx.call::<chat::StarredList>(input, move |this, found, cx| {
                    let found = found.map(|found| this.starred(found, later, cx));
                    this.took(turn, later, found, cx);
                });
            }
            Of::Browse => {
                let input = chat::ConversationBrowseInput {};
                cx.call::<chat::ConversationBrowse>(input, move |this, found, cx| {
                    let words = words.to_lowercase();
                    let fits = |space: &chat::conversation_browse::Conversation| {
                        let about = space.description.as_deref().unwrap_or_default();
                        space.name.to_lowercase().contains(&words)
                            || about.to_lowercase().contains(&words)
                    };
                    let line = |space| Line::Space(Box::new(space));
                    let found = found.map(|spaces| {
                        (
                            None,
                            spaces
                                .into_iter()
                                .filter(|space| fits(space))
                                .map(line)
                                .collect(),
                        )
                    });
                    this.took(turn, later, found, cx);
                });
            }
            Of::Threads(room) if words.is_empty() => {
                let input = chat::ThreadListInput {
                    conversation: Some(room),
                    resolution: self.sieve.resolution.map(str::to_owned),
                    followed_only: Some(self.sieve.followed),
                    unread_only: Some(self.sieve.unread),
                    before,
                    limit: Some(PAGE),
                    ..Default::default()
                };
                cx.call::<ListThreads>(input, move |this, found, cx| {
                    let next = |posts: &Vec<Post>| {
                        let last = posts.last().filter(|_| posts.len() >= PAGE as usize)?;
                        let replies = last.message.replies.as_ref()?;
                        replies.last_position.map(Next::Before)
                    };
                    let found = found.map(|posts| (next(&posts), posts_of(posts)));
                    this.took(turn, later, found, cx);
                });
            }
            Of::Threads(conversation) => {
                let input = chat::MessageSearchInput {
                    conversation: Some(conversation),
                    query: Some(words),
                    group_by: Some("thread".into()),
                    resolution: self.sieve.resolution.map(str::to_owned),
                    followed_only: Some(self.sieve.followed),
                    unread_only: Some(self.sieve.unread),
                    cursor,
                    limit: Some(PAGE),
                    ..Default::default()
                };
                self.search(input, turn, later, cx);
            }
            Of::Search(terms) if terms.words.is_empty() && terms.kind.is_none() => {
                self.took(turn, later, Ok((None, vec![])), cx);
            }
            Of::Search(terms) => {
                let day = |day: &Option<String>| -> Option<jiff::civil::Date> {
                    day.as_ref()?.parse().ok()
                };
                let zone = cx.clock().now().time_zone().clone();
                let begin = |day: jiff::civil::Date| {
                    let begin = day.to_zoned_datetime(zone.clone()).ok()?;
                    Some(begin.timestamp().as_millisecond())
                };
                let end = day(&terms.before).and_then(|day| day.tomorrow().ok());
                let input = chat::MessageSearchInput {
                    query: Some(terms.words).filter(|words| !words.is_empty()),
                    r#type: terms.kind,
                    conversation: terms.room,
                    sender: terms.sender,
                    after: day(&terms.after).and_then(&begin),
                    before: end.and_then(&begin),
                    cursor,
                    ..Default::default()
                };
                self.search(input, turn, later, cx);
            }
        }
    }
    fn search(
        &mut self,
        input: chat::MessageSearchInput,
        turn: usize,
        later: bool,
        cx: &mut Context<Self>,
    ) {
        cx.call::<FindPosts>(input, move |this, found, cx| {
            let found =
                found.map(|found| (found.cursor.map(Next::Cursor), posts_of(found.results)));
            this.took(turn, later, found, cx);
        });
    }

    /// Starred messages first, then the starred conversations.
    fn starred(
        &self,
        found: chat::StarredListOutput,
        later: bool,
        cx: &App,
    ) -> (Option<Next>, Vec<Line>) {
        let next = found.cursor.map(Next::Cursor);
        let line = |one: chat::starred_list::Message| {
            let post = Post {
                message: one.message,
                ..Default::default()
            };
            Line::Post(Box::new(post), Some(one.conversation_name))
        };
        let mut lines: Vec<Line> = found.messages.into_iter().map(line).collect();
        if later {
            return (next, lines);
        }
        if lines.is_empty() {
            lines.push(Line::Nothing("chat.noStarredMessages"));
        }
        let rooms = self.book.read(cx).all().iter();
        let rooms = rooms.filter(|room| room.starred == Some(true));
        let mut rooms: Vec<Line> = rooms.map(|room| Line::Room(room.id.clone())).collect();
        if rooms.is_empty() {
            rooms.push(Line::Nothing("chat.noStarred"));
        }
        let mut out = vec![Line::Heading("chat.starredConversations")];
        out.extend(rooms);
        out.push(Line::Heading("chat.starredMessages"));
        out.extend(lines);
        (next, out)
    }

    fn took(
        &mut self,
        turn: usize,
        later: bool,
        found: Result<(Option<Next>, Vec<Line>), CallError>,
        cx: &mut Context<Self>,
    ) {
        if turn != self.turn {
            return;
        }
        self.more = false;
        cx.notify();
        let (next, mut fresh) = match found {
            Ok(found) => found,
            // What is shown stays where only the next page did not come.
            Err(_) if later => return,
            Err(error) => {
                self.lines = Loaded::Failed(error);
                return;
            }
        };
        self.next = next;
        let Some(lines) = self.lines.ready_mut().filter(|_| later) else {
            let kept = self.list.logical_scroll_top();
            self.list.reset(fresh.len());
            self.list.scroll_to(kept);
            self.lines = Loaded::Ready(fresh);
            return;
        };
        // An answer on another page can belong to a thread that is already shown.
        let known = |line: &Line| match line {
            Line::Post(post, _) => lines
                .iter()
                .any(|line| matches!(line, Line::Post(one, _) if one.id == post.id)),
            _ => false,
        };
        fresh.retain(|line| !known(line));
        let count = lines.len();
        self.list.splice(count..count, fresh.len());
        lines.extend(fresh);
    }

    /// Puts the mentions of other apps between the messages, each at its time.
    fn mixed(&mut self, posts: Vec<Post>, more: bool) -> Vec<Line> {
        let mut told = std::mem::take(&mut self.told).into_iter().peekable();
        let mut lines = vec![];
        for post in posts {
            while let Some(notice) = told.next_if(|notice| notice.at > post.sent_at) {
                lines.push(Line::Notice(Box::new(notice)));
            }
            lines.push(Line::Post(Box::new(post), None));
        }
        if more {
            self.told = told.collect();
        } else {
            lines.extend(told.map(|notice| Line::Notice(Box::new(notice))));
        }
        lines
    }

    fn nothing(&self) -> (&'static str, &'static str, Option<&'static str>) {
        match &self.of {
            Of::Mentions => (
                "alternate_email",
                "chat.noMentions",
                Some("chat.noMentionsHint"),
            ),
            Of::Starred => ("star", "chat.noStarredMessages", None),
            Of::Browse => ("travel_explore", "chat.noSpacesToBrowse", None),
            Of::Threads(_) if self.sieve == Sieve::default() => ("forum", "chat.noThreads", None),
            Of::Threads(_) => ("forum", "chat.thread.noMatches", None),
            Of::Search(terms) if terms.words.is_empty() && terms.kind.is_none() => {
                ("search", "chat.searchHint", None)
            }
            Of::Search(_) => ("search", "chat.noResults", None),
        }
    }
}

/// Messages that name the person, where older ones begin, and what other apps told of it.
type Mentions = (Vec<Post>, Option<i64>, Vec<Notification>);
fn mentions(
    api: &ows_client::Api,
    mut before: Option<i64>,
    unread: bool,
    sources: Option<Vec<ows_api::notifications::notification_list::Source>>,
) -> ows_ui::Answer<Mentions> {
    let mut posts: Vec<Post> = vec![];
    loop {
        let limit = Some(PAGE);
        let page = api.call::<ListMentions>(&chat::MentionListInput { before, limit })?;
        before = page.last().map(|post| post.position);
        before = before.filter(|_| page.len() >= PAGE as usize);
        let fits = |post: &Post| !unread || post.unread_mention == Some(true);
        posts.extend(page.into_iter().filter(fits));
        if before.is_none() || posts.len() >= PAGE as usize {
            break;
        }
    }
    let told = sources.map(|sources| {
        let input = NotificationListInput {
            sources: Some(sources),
            limit: Some(PAGE),
            unread: unread.then_some(true),
            ..Default::default()
        };
        api.call::<NotificationList>(&input)
    });
    let told = told.transpose()?.map(|told| told.notifications);
    Ok((posts, before, told.unwrap_or_default()))
}

fn posts_of(posts: Vec<Post>) -> Vec<Line> {
    posts
        .into_iter()
        .map(|post| Line::Post(Box::new(post), None))
        .collect()
}

impl Render for Found {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let title = match &self.of {
            Of::Mentions => "chat.mentions",
            Of::Starred => "chat.starred",
            Of::Browse => "chat.browseSpaces",
            Of::Threads(_) => "chat.threads",
            Of::Search(_) => "chat.search",
        };
        // The threads of one conversation stand in a pane that has its own head.
        let in_pane = matches!(self.of, Of::Threads(_));
        let head = (!in_pane).then(|| main_head(cx).child(heading(cx.text(title))));
        let writes = matches!(self.of, Of::Search(_) | Of::Threads(_) | Of::Browse);
        let field = writes.then(|| {
            let input = Input::new(&self.words)
                .prefix(symbol("search").size(px(18.)))
                .cleanable(true);
            div()
                .relative()
                .px(px(16.))
                .pt(px(12.))
                .child(input)
                .named("find-words")
        });
        let narrows = match self.of.clone() {
            Of::Search(terms) => Some(self.narrows(&terms, cx)),
            Of::Threads(_) => Some(self.sieves(cx)),
            Of::Mentions => Some(self.unread_sieve(cx)),
            _ => None,
        };
        let body = match &self.lines {
            Loaded::Waiting => waiting(cx).into_any_element(),
            Loaded::Failed(error) => {
                failed(error, cx.listener(|this, _, _, cx| this.read(cx)), cx).into_any_element()
            }
            Loaded::Ready(lines) if lines.is_empty() => {
                let (icon, title, lead) = self.nothing();
                empty(icon, cx.text(title), lead.map(|lead| cx.text(lead)), cx).into_any_element()
            }
            Loaded::Ready(_) => {
                let view = cx.entity();
                let line = move |at, _: &mut Window, cx: &mut App| {
                    view.update(cx, |this, cx| this.line(at, cx))
                };
                list(self.list.clone(), line).size_full().into_any_element()
            }
        };
        column()
            .relative()
            .size_full()
            .children(head)
            .children(field)
            .children(narrows)
            .child(div().flex_1().min_h_0().child(body))
            .named("found-list")
    }
}
