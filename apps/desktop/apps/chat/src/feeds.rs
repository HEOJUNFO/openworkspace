//! What the other apps told the person: each app that does so is a line in the list of conversations, and what it told
//! is a stream of its own. The notices are the workspace's, so what is read here is read behind the bell as well.

use crate::{Chat, found::sieve_button, place::Place, side::Shown};
use gpui::{
    AnyElement, App, Context, FontWeight, IntoElement, ListAlignment, ListState, ParentElement,
    Render, SharedString, Styled, Subscription, Task, Window, div, list, prelude::*, px,
};
use gpui_component::{
    Sizable,
    button::{Button, ButtonVariants},
};
use ows_api::notifications::{
    NotificationCount, NotificationCountInput, NotificationList, NotificationListInput,
    NotificationRead, NotificationReadInput,
    notification_list::{Notification, Source},
};
use ows_ui::{
    Calls, Loaded, Named, Paints, When, Words, Workspace, open_link,
    parts::{
        Parts, column, count, empty, failed, heading, icon_button, main_head, quiet, row, side_row,
        symbol, toast_problem, waiting,
    },
};
use std::{collections::HashSet, rc::Rc, time::Duration};

const PAGE: i64 = 30;
/// How long something is in sight until it counts as read.
const GLANCE: Duration = Duration::from_millis(600);

/// An app that tells people things, and under which names the workspace keeps what it told.
pub struct Teller {
    id: &'static str,
    module: &'static str,
    icon: &'static str,
    name: &'static str,
    sources: &'static [(&'static str, Option<&'static str>)],
}
/// As the page's apps declare it, each in its manifest.
const TELLERS: [Teller; 6] = [
    Teller {
        id: "approvals",
        module: "approvals",
        icon: "approval",
        name: "chat.feed.approvals",
        sources: &[("approvals", None)],
    },
    Teller {
        id: "calendar",
        module: "calendar",
        icon: "calendar_month",
        name: "chat.feed.calendar",
        sources: &[("calendar", None)],
    },
    Teller {
        id: "drive",
        module: "drive",
        icon: "folder",
        name: "chat.feed.drive",
        sources: &[
            ("drive", None),
            ("office", None),
            ("requests", Some("file_access")),
        ],
    },
    Teller {
        id: "flows",
        module: "automation",
        icon: "account_tree",
        name: "chat.feed.flows",
        sources: &[("automation", None)],
    },
    Teller {
        id: "forms",
        module: "forms",
        icon: "list_alt",
        name: "chat.feed.forms",
        sources: &[("forms", None)],
    },
    Teller {
        id: "tasks",
        module: "todos",
        icon: "check_circle",
        name: "chat.feed.tasks",
        sources: &[("todos", None)],
    },
];

impl Teller {
    fn told(&self, app: &str, category: &str) -> bool {
        let of = |source: &&(&str, Option<&str>)| {
            source.0 == app && source.1.is_none_or(|one| one == category)
        };
        self.sources.iter().any(|source| of(&source))
    }
}
/// The apps of this workspace that tell people things.
fn tellers(cx: &App) -> impl Iterator<Item = &'static Teller> + use<> {
    let workspace = Workspace::of(cx);
    let here: Vec<_> = TELLERS
        .iter()
        .filter(|teller| workspace.has(teller.module))
        .collect();
    here.into_iter()
}
/// Where the other apps say that someone was mentioned.
pub fn mention_sources(cx: &App) -> Vec<Source> {
    let named = tellers(cx).flat_map(|teller| teller.sources);
    let named = named.filter(|source| source.1.is_none());
    let source = named.map(|source| Source {
        app: source.0.into(),
        category: Some("mention".into()),
    });
    source.collect()
}

/// How much each app told that is still unread, for the list.
pub struct Counts {
    unread: Vec<(String, String, i64)>,
    _follows: Subscription,
}
impl Counts {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let follows = cx.follow(&["notifications."], Self::read);
        let mut this = Self {
            unread: vec![],
            _follows: follows,
        };
        this.read(cx);
        this
    }
    fn read(&mut self, cx: &mut Context<Self>) {
        let input = NotificationCountInput {
            by_source: Some(true),
        };
        cx.call::<NotificationCount>(input, |this, answer, _| {
            let sources = answer.ok().and_then(|answer| answer.sources);
            let sources = sources.unwrap_or_default().into_iter();
            let counts = sources.map(|one| (one.app, one.category, one.unread));
            this.unread = counts.collect();
        });
    }
    /// How often the other apps say the person was mentioned.
    pub fn mentions(&self, cx: &App) -> usize {
        let here = |app: &str| tellers(cx).any(|teller| teller.told(app, "mention"));
        let told = self.unread.iter();
        let told = told.filter(|(app, category, _)| category == "mention" && here(app));
        let count: i64 = told.map(|(_, _, count)| count).sum();
        usize::try_from(count).unwrap_or(0)
    }
    fn of(&self, teller: &Teller) -> i64 {
        let told = self.unread.iter();
        let told = told.filter(|(app, category, _)| teller.told(app, category));
        told.map(|(_, _, count)| count).sum()
    }
}

impl Chat {
    /// The apps that tell the person things, below the conversations.
    pub fn apps(&self, cx: &mut Context<Self>) -> Parts {
        let mut out: Parts = vec![];
        if tellers(cx).next().is_some() {
            out.push(self.section_head("apps", cx.text("chat.apps"), cx));
        }
        if Shown::of("apps", cx).closed {
            return out;
        }
        for teller in tellers(cx) {
            let route = Place::App(teller.id.into()).route();
            let here = matches!(&self.place, Place::App(app) if app == teller.id);
            let waiting = usize::try_from(self.counts.read(cx).of(teller)).unwrap_or(0);
            let line = side_row(teller.name, here, cx)
                .child(symbol(teller.icon).size(px(20.)))
                .child(
                    div()
                        .flex_1()
                        .truncate()
                        .when(waiting > 0, |name| name.font_weight(FontWeight::BOLD))
                        .child(cx.text(teller.name)),
                )
                .children(count(waiting, cx))
                .on_click(move |_, window, cx| ows_ui::open(route.clone(), window, cx))
                .named(format!("feed {}", teller.id));
            out.push(line.into_any_element());
        }
        out
    }
}

/// What is done when a notice is marked read or unread.
pub type Marks = Rc<dyn Fn(String, bool, &mut Window, &mut App)>;

/// Marks notices read or unread. The workspace tells everyone who shows them.
pub fn mark<V: 'static>(ids: Vec<String>, read: bool, window: &Window, cx: &mut Context<V>) {
    let input = NotificationReadInput {
        ids: Some(ids),
        read: Some(read),
        ..Default::default()
    };
    cx.call_in::<NotificationRead>(window, input, |_, answer, window, cx| {
        if let Err(error) = answer {
            toast_problem(&error, window, cx);
        }
    });
}

/// Something an app told, which leads to what it is about.
pub fn card(notice: &Notification, marks: Marks, cx: &App) -> AnyElement {
    let paint = cx.paint();
    let new = notice.read_at.is_none();
    let teller = tellers(cx).find(|teller| teller.told(&notice.app, &notice.category));
    let icon = teller.map_or("notifications", |teller| teller.icon);
    let name = teller.map(|teller| cx.text(teller.name));
    let name = name.unwrap_or_else(|| notice.app.clone().into());
    let mark = {
        let (id, marks) = (notice.id.clone(), marks.clone());
        let label = cx.text(if new {
            "chat.markAsRead"
        } else {
            "chat.markAsUnread"
        });
        icon_button(
            SharedString::from(format!("mark {id}")),
            if new { "check" } else { "mark_chat_unread" },
            label,
        )
        .small()
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            marks(id.clone(), new, window, cx);
        })
        .named(format!("mark {}", notice.title))
    };
    let head = row()
        .gap(px(8.))
        .child(symbol(icon).size(px(18.)))
        .child(div().font_weight(FontWeight::MEDIUM).child(name))
        .child(quiet(cx.short(notice.at), cx))
        .child(div().flex_1())
        .child(mark);
    let (id, link) = (notice.id.clone(), notice.link.clone());
    let card = column()
        .id(SharedString::from(format!("notice {id}")))
        .relative()
        .w_full()
        .p(px(12.))
        .gap(px(4.))
        .rounded(px(10.))
        .border_1()
        .border_color(paint.outline_variant)
        .when(new, |card| card.bg(paint.surface_container))
        .cursor_pointer()
        .hover(|card| card.bg(paint.surface_hover))
        .child(head)
        .child(
            div()
                .when(new, |title| title.font_weight(FontWeight::SEMIBOLD))
                .child(notice.title.clone()),
        )
        .children(notice.body.clone().map(|body| quiet(body, cx)))
        .on_click(move |_, window, cx| {
            if new {
                marks(id.clone(), true, window, cx);
            }
            if let Some(link) = &link {
                open_link(link, window, cx);
            }
        })
        .named(format!("notice {}", notice.title));
    div()
        .w_full()
        .px(px(16.))
        .py(px(4.))
        .child(card)
        .into_any_element()
}

/// What one app told, the latest first.
pub struct Feed {
    pub app: String,
    only_unread: bool,
    notices: Loaded<Vec<Notification>>,
    next: Option<String>,
    list: ListState,
    /// What was marked here already, by a glance or by hand, and stays as it is.
    marked: HashSet<String>,
    glance: Option<Task<()>>,
    turn: usize,
    _follows: Subscription,
}
impl Feed {
    pub fn new(app: String, cx: &mut Context<Self>) -> Self {
        let follows = cx.follow(&["notifications."], |this, cx| this.read(None, cx));
        let mut this = Self {
            app,
            only_unread: false,
            notices: Loaded::Waiting,
            next: None,
            list: ListState::new(0, ListAlignment::Top, px(400.)),
            marked: HashSet::new(),
            glance: None,
            turn: 0,
            _follows: follows,
        };
        this.read(None, cx);
        this
    }
    fn teller(&self, cx: &App) -> Option<&'static Teller> {
        tellers(cx).find(|teller| teller.id == self.app)
    }
    fn read(&mut self, before: Option<String>, cx: &mut Context<Self>) {
        let Some(teller) = self.teller(cx) else {
            self.notices = Loaded::Ready(vec![]);
            return cx.notify();
        };
        self.turn += 1;
        let (turn, later) = (self.turn, before.is_some());
        // Reading again keeps as many as are shown.
        let shown = self.notices.ready().map_or(0, Vec::len);
        let limit = if later { PAGE } else { PAGE.max(shown as i64) };
        let sources = teller.sources.iter().map(|source| Source {
            app: source.0.into(),
            category: source.1.map(str::to_owned),
        });
        let input = NotificationListInput {
            sources: Some(sources.collect()),
            limit: Some(limit.min(100)),
            unread: self.only_unread.then_some(true),
            before,
            ..Default::default()
        };
        cx.call::<NotificationList>(input, move |this, answer, cx| {
            if this.turn != turn {
                return;
            }
            match answer {
                Ok(page) => {
                    this.next = page.next;
                    let mut all = match std::mem::take(&mut this.notices) {
                        Loaded::Ready(all) if later => all,
                        _ => vec![],
                    };
                    all.extend(page.notifications);
                    let (was, now) = (this.list.item_count(), all.len() + 1);
                    this.list.splice(0..was, now);
                    this.notices = Loaded::Ready(all);
                }
                Err(_) if this.notices.ready().is_some() => {}
                Err(error) => this.notices = Loaded::Failed(error),
            }
            cx.notify();
        });
    }
    fn mark(&mut self, ids: Vec<String>, read: bool, window: &Window, cx: &mut Context<Self>) {
        self.marked.extend(ids.iter().cloned());
        let now = read.then(|| cx.clock().now().timestamp().as_millisecond());
        for notice in self.notices.ready_mut().into_iter().flatten() {
            if ids.contains(&notice.id) {
                notice.read_at = now;
            }
        }
        mark(ids, read, window, cx);
        cx.notify();
    }

    /// What stays in sight for a moment is read.
    fn glance(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.only_unread || !window.is_window_active() || self.glance.is_some() {
            return;
        }
        self.glance = Some(cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(GLANCE).await;
            let _ = this.update_in(cx, |this, window, cx| {
                this.glance = None;
                let seen = this.list.viewport_bounds();
                let notices = this.notices.ready().into_iter().flatten().enumerate();
                let new = notices.filter(|(at, notice)| {
                    let place = this.list.bounds_for_item(*at);
                    let in_sight = place.is_some_and(|place| seen.contains(&place.center()));
                    notice.read_at.is_none() && !this.marked.contains(&notice.id) && in_sight
                });
                let ids: Vec<_> = new.map(|(_, notice)| notice.id.clone()).collect();
                if !ids.is_empty() {
                    this.mark(ids, true, window, cx);
                }
            });
        }));
    }

    fn line(&mut self, at: usize, cx: &mut Context<Self>) -> AnyElement {
        let notices = self.notices.ready().map(Vec::as_slice).unwrap_or_default();
        let Some(notice) = notices.get(at) else {
            let more = self.next.clone().map(|next| {
                Button::new("feed-more")
                    .ghost()
                    .label(cx.text("chat.showMore"))
                    .on_click(cx.listener(move |this, _, _, cx| this.read(Some(next.clone()), cx)))
                    .named("feed-more")
            });
            return row()
                .justify_center()
                .py(px(8.))
                .children(more)
                .into_any_element();
        };
        let day = |notice: &Notification| {
            let today = cx.clock().now().date();
            match (today - cx.clock().at(notice.at).date()).get_days() {
                ..=0 => "chat.feed.today",
                1 => "chat.feed.yesterday",
                _ => "chat.feed.earlier",
            }
        };
        let this_day = day(notice);
        let begins = at == 0 || day(&notices[at - 1]) != this_day;
        let begins = begins.then(|| {
            let words = quiet(cx.text(this_day), cx);
            words.px(px(20.)).pt(px(12.)).pb(px(4.))
        });
        let view = cx.entity().downgrade();
        let marks: Marks = Rc::new(move |id, read, window, cx| {
            let _ = view.update(cx, |this, cx| this.mark(vec![id], read, window, cx));
        });
        column()
            .w_full()
            .children(begins)
            .child(card(notice, marks, cx))
            .into_any_element()
    }
}

impl Render for Feed {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let new =
            |notice: &Notification| notice.read_at.is_none() && !self.marked.contains(&notice.id);
        if self.notices.ready().is_some_and(|all| all.iter().any(new)) {
            self.glance(window, cx);
        }
        let name = self
            .teller(cx)
            .map_or("chat.feedUnavailable", |teller| teller.name);
        let filter = |name: &'static str, label: &str, unread: bool, cx: &mut Context<Self>| {
            let on = self.only_unread == unread;
            sieve_button(name, cx.text(label), on)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.only_unread = unread;
                    this.notices = Loaded::Waiting;
                    this.marked.clear();
                    this.read(None, cx);
                    cx.notify();
                }))
                .named(name)
        };
        let filters = self.teller(cx).is_some().then(|| {
            row()
                .gap(px(4.))
                .child(filter("feed-all", "chat.feed.all", false, cx))
                .child(filter("feed-unread", "chat.unreadOnly", true, cx))
        });
        let body = match &self.notices {
            Loaded::Waiting => waiting(cx).into_any_element(),
            Loaded::Failed(error) => {
                let again = cx.listener(|this, _, _, cx| this.read(None, cx));
                failed(error, again, cx).into_any_element()
            }
            Loaded::Ready(all) if all.is_empty() => {
                let words = cx.text(if self.only_unread {
                    "chat.feed.caughtUp"
                } else {
                    "chat.feed.nothing"
                });
                empty("notifications", words, None, cx).into_any_element()
            }
            Loaded::Ready(_) => {
                let line =
                    cx.processor(|this: &mut Self, at, _: &mut Window, cx| this.line(at, cx));
                list(self.list.clone(), line).size_full().into_any_element()
            }
        };
        let title = heading(cx.text(name)).flex_1();
        column()
            .relative()
            .size_full()
            .child(main_head(cx).child(title).children(filters))
            .child(div().flex_1().min_h_0().child(body))
            .named("feed")
    }
}
