//! Connections: what the parts of the project have to do with each other and with another project, on a map or as a
//! list, each with the record it stands in.

mod side;
mod tools;

use crate::{
    bits::{plain_chip, small},
    goal::{Goal, requests, zone},
    map::{self, Drawn, Line, Map},
    relations::{Found, Group, Tie, found, groups},
    sources::{self, Kind},
};
use gpui::{
    AnyElement, App, Context, Entity, IntoElement, Render, SharedString, Subscription, Window, div,
    prelude::*, px,
};
use gpui_component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
    input::{InputEvent, InputState},
};
use ows_api::projects::{self as api, project_get::Project, project_list::Suggestion};
use ows_ui::{
    Calls, Loaded, Named, Paints, When, Words,
    parts::{Pressed, column, empty, icon_button, quiet, row, waiting_rows},
};
use side::draw_face;
use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

const PAGE: usize = 40;
/// How many connections of one thing are listed before more are asked for.
const SOME: usize = 30;
const DAY: i64 = 86_400_000;
/// From this many lines on, the map says how many there are of each sort before it draws them all.
const DENSE: usize = 48;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Mode {
    Overview,
    Focus,
    Every,
}

/// The project that is compared, with what was read of it.
struct Other {
    id: String,
    project: Loaded<(Arc<Project>, Arc<Found>)>,
}

pub struct Graph {
    goal: Entity<Goal>,
    map: Entity<Map>,
    list: bool,
    mode: Mode,
    find: Entity<InputState>,
    category: &'static str,
    kind: &'static str,
    days: i64,
    common: bool,
    page: usize,
    chosen: Option<String>,
    limit: usize,
    /// By how many minutes the first project's bookings are moved to see whether they would overlap.
    minutes: i64,
    offers: Option<Loaded<Vec<Suggestion>>>,
    other: Option<Other>,
    own: Arc<Found>,
    _heard: [Subscription; 3],
}
/// What the filters leave over.
struct Shown {
    all: Vec<Group>,
    groups: Vec<Group>,
    ties: Vec<Tie>,
    kinds: Vec<&'static str>,
}

impl Graph {
    pub fn new(goal: Entity<Goal>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let hint = cx.text("projects.graph.search");
        let find = cx.new(|cx| InputState::new(window, cx).placeholder(hint));
        let map = cx.new(Map::new);
        let heard = [
            cx.observe(&goal, |this, _, cx| {
                this.collect(cx);
                this.arrange(cx);
            }),
            cx.subscribe(&find, |this, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    this.page = 0;
                    this.arrange(cx);
                }
            }),
            cx.subscribe(&map, |this, _, said, cx| {
                let map::Said::Choose(key) = said;
                this.choose(key.clone(), cx);
            }),
        ];
        let mut graph = Self {
            goal,
            map,
            list: false,
            mode: Mode::Overview,
            find,
            category: "",
            kind: "",
            days: 0,
            common: false,
            page: 0,
            chosen: None,
            limit: SOME,
            minutes: 0,
            offers: None,
            other: None,
            own: Arc::default(),
            _heard: heard,
        };
        graph.collect(cx);
        graph.arrange(cx);
        graph
    }
    /// Looks at one thing, as a route asks for it.
    pub fn focus(&mut self, key: &str, cx: &mut Context<Self>) {
        self.choose(key.to_owned(), cx);
    }
    fn choose(&mut self, key: String, cx: &mut Context<Self>) {
        self.chosen = Some(key);
        self.mode = Mode::Focus;
        (self.limit, self.minutes) = (SOME, 0);
        self.arrange(cx);
    }
    fn collect(&mut self, cx: &mut Context<Self>) {
        let goal = self.goal.read(cx);
        if let Some(project) = goal.ready() {
            let asked = goal.asked.ready().cloned().unwrap_or_default();
            self.own = Arc::new(found(&project, &goal.all(), &asked));
        }
    }
    fn waits(&self, cx: &App) -> bool {
        let goal = self.goal.read(cx);
        goal.rows.ready().is_none() || goal.asked.ready().is_none()
    }
    fn since(&self, cx: &App) -> i64 {
        let now = cx.clock().now().timestamp().as_millisecond();
        if self.days > 0 {
            now - self.days * DAY
        } else {
            0
        }
    }
    fn shown(&self, cx: &App) -> Shown {
        let other = self.other.as_ref().and_then(|other| other.project.ready());
        let other = other.map(|(_, found)| found.clone()).unwrap_or_default();
        let paths = self.own.paths.iter().chain(&other.paths);
        let mut all = groups(paths, self.since(cx));
        if self.common {
            all.retain(|group| group.shared);
        }
        let keys = all
            .iter()
            .map(|group| group.item().key.as_str())
            .collect::<HashSet<_>>();
        let ties = self.own.ties.iter().chain(&other.ties);
        let ties =
            ties.filter(|tie| keys.contains(tie.from.as_str()) && keys.contains(tie.to.as_str()));
        let ties = ties.cloned().collect::<Vec<_>>();
        let mut kinds: Vec<&'static str> = vec![];
        for tie in &ties {
            if !kinds.contains(&tie.kind) {
                kinds.push(tie.kind);
            }
        }
        let kind = if kinds.contains(&self.kind) {
            self.kind
        } else {
            ""
        };
        let ties = ties
            .into_iter()
            .filter(|tie| kind.is_empty() || tie.kind == kind)
            .collect::<Vec<_>>();
        let ends = ties
            .iter()
            .flat_map(|tie| [tie.from.as_str(), tie.to.as_str()]);
        let ends = ends.collect::<HashSet<_>>();
        let wanted = self.find.read(cx).value().trim().to_lowercase();
        let fits = |group: &&Group| {
            let item = group.item();
            (self.category.is_empty() || item.category == self.category)
                && (kind.is_empty() || ends.contains(item.key.as_str()))
                && group
                    .rows
                    .iter()
                    .any(|row| row.title.to_lowercase().contains(&wanted))
        };
        let groups = all.iter().filter(fits).cloned().collect();
        Shown {
            groups,
            ties,
            kinds,
            all,
        }
    }
    /// Gives the map what it draws.
    fn arrange(&mut self, cx: &mut Context<Self>) {
        let shown = self.shown(cx);
        let places = shown.groups.iter().enumerate();
        let places = places
            .map(|(at, group)| (group.item().key.as_str(), at))
            .collect::<HashMap<_, _>>();
        let mut seen = HashSet::new();
        let mut lines = vec![];
        for tie in &shown.ties {
            let (Some(from), Some(to)) =
                (places.get(tie.from.as_str()), places.get(tie.to.as_str()))
            else {
                continue;
            };
            if from != to && seen.insert((from.min(to), from.max(to))) {
                lines.push(Line {
                    from: *from,
                    to: *to,
                    guessed: tie.kind == "mentions",
                });
            }
        }
        let Some(goal) = self.goal.read(cx).ready() else {
            return cx.notify();
        };
        let mut projects = vec![(goal.id.clone(), goal.title.clone())];
        if let Some((other, _)) = self.other.as_ref().and_then(|other| other.project.ready()) {
            projects.push((other.id.clone(), other.title.clone()));
        }
        // So many lines say nothing at once: their sums are listed above the map instead.
        let bundled = self.mode == Mode::Overview && lines.len() > DENSE;
        let drawn = Drawn {
            projects,
            chosen: self.chosen(&shown).map(|group| group.item().key.clone()),
            groups: shown.groups,
            lines,
            focused: self.mode == Mode::Focus || bundled,
        };
        self.map.update(cx, |map, cx| map.show(drawn, cx));
        cx.notify();
    }
    fn chosen<'a>(&self, shown: &'a Shown) -> Option<&'a Group> {
        let key = self.chosen.as_ref();
        let found = shown
            .all
            .iter()
            .find(|group| Some(&group.item().key) == key);
        found.or(shown.groups.first())
    }
    fn offer(&mut self, cx: &mut Context<Self>) {
        if self.offers.take().is_some() {
            return cx.notify();
        }
        self.offers = Some(Loaded::Waiting);
        let input = api::ProjectListInput {
            related_to: Some(self.goal.read(cx).id.clone()),
            limit: Some(200),
            ..Default::default()
        };
        cx.call::<api::ProjectList>(input, |this, answer, cx| {
            if let Some(offers) = &mut this.offers {
                offers.take(answer.map(|answer| answer.suggestions.unwrap_or_default()));
            }
            cx.notify();
        });
        cx.notify();
    }
    fn compare(&mut self, id: Option<String>, cx: &mut Context<Self>) {
        (self.offers, self.common, self.chosen) = (None, false, None);
        (self.kind, self.mode, self.page) = ("", Mode::Overview, 0);
        self.other = id.clone().map(|id| Other {
            id,
            project: Loaded::Waiting,
        });
        self.arrange(cx);
        let Some(id) = id else { return };
        let (zone, today) = (zone(cx), cx.clock().now().date());
        let wanted = id.clone();
        cx.work(
            move |api| {
                let project = Arc::new(sources::record(&api, &wanted)?);
                let during = sources::window(today, &zone, 0);
                let rows = sources::rows(&api, &project, &Kind::ALL, &zone, during);
                let found = found(&project, &rows, &requests(&api, &project));
                Ok((project, Arc::new(found)))
            },
            move |this, answer, cx| {
                if let Some(other) = this.other.as_mut().filter(|other| other.id == id) {
                    other.project.take(answer);
                    this.arrange(cx);
                }
            },
        );
    }

    fn draw_list(&self, shown: &Shown, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let pages = shown.groups.len().div_ceil(PAGE).max(1);
        let page = self.page.min(pages - 1);
        let chosen = self.chosen(shown).map(|group| group.item().key.clone());
        let mut degree: HashMap<&str, usize> = HashMap::new();
        for tie in &shown.ties {
            *degree.entry(&tie.from).or_default() += 1;
            *degree.entry(&tie.to).or_default() += 1;
        }
        let lines = shown
            .groups
            .iter()
            .skip(page * PAGE)
            .take(PAGE)
            .map(|group| {
                let item = group.item();
                let on = chosen.as_ref() == Some(&item.key);
                let key = item.key.clone();
                let count = degree.get(item.key.as_str()).copied().unwrap_or_default();
                let count = cx.text_with("projects.graph.edgeCount", &[("count", count.into())]);
                row()
                    .id(SharedString::from(key.clone()))
                    .relative()
                    .min_h(px(38.))
                    .gap(px(10.))
                    .px(px(10.))
                    .rounded(px(8.))
                    .pressed(paint.focus_ring)
                    .when(on, |line| {
                        line.bg(paint.primary_container)
                            .text_color(paint.on_primary_container)
                    })
                    .when(!on, |line| line.hover(|line| line.bg(paint.surface_hover)))
                    .on_click(cx.listener(move |this, _, _, cx| this.choose(key.clone(), cx)))
                    .child(draw_face(item, 22., cx))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .child(item.title.clone()),
                    )
                    .children(
                        group
                            .shared
                            .then(|| plain_chip(cx.text("projects.graph.both"), cx)),
                    )
                    .child(
                        small(
                            cx.text(&format!("projects.graph.{}", item.category)),
                            false,
                            cx,
                        )
                        .w(px(90.)),
                    )
                    .child(small(count, false, cx).w(px(80.)))
                    .named(format!("connection {}", item.title))
            });
        let lines = lines.collect::<Vec<_>>();
        let turn = (pages > 1).then(|| {
            let turn = |id: &'static str,
                        icon: &str,
                        label: &str,
                        to: Option<usize>,
                        cx: &mut Context<Self>| {
                icon_button(id, icon, cx.text(label))
                    .disabled(to.is_none())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.page = to.unwrap_or_default();
                        cx.notify();
                    }))
                    .named(id)
            };
            row()
                .justify_center()
                .gap(px(8.))
                .child(turn(
                    "graph-before",
                    "chevron_left",
                    "projects.graph.previous",
                    page.checked_sub(1),
                    cx,
                ))
                .child(format!("{} / {pages}", page + 1))
                .child(turn(
                    "graph-after",
                    "chevron_right",
                    "projects.graph.next",
                    Some(page + 1).filter(|to| *to < pages),
                    cx,
                ))
        });
        column()
            .relative()
            .gap(px(2.))
            .children(lines)
            .children(turn)
            .named("connections")
            .into_any_element()
    }
}

impl Render for Graph {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let shown = self.shown(cx);
        let wide = self.goal.read(cx).wide;
        if self.map.read(cx).wide != wide {
            self.map.update(cx, |map, cx| {
                map.wide = wide;
                cx.notify();
            });
        }
        let other = self.other.as_ref();
        let trouble = other.and_then(|other| match &other.project {
            Loaded::Failed(error) => Some(cx.problem(error)),
            _ => None,
        });
        let behind = other
            .and_then(|other| other.project.ready())
            .is_some_and(|other| other.1.incomplete);
        let unsure = !self.waits(cx) && (self.own.incomplete || behind);
        let unsure = (unsure || trouble.is_some()).then(|| {
            row()
                .gap(px(8.))
                .child(quiet(
                    trouble.unwrap_or_else(|| cx.text("projects.graph.error")),
                    cx,
                ))
                .child(
                    Button::new("graph-again")
                        .ghost()
                        .small()
                        .label(cx.text("projects.graph.retry"))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.goal.update(cx, |goal, cx| goal.read(cx));
                            let other = this.other.as_ref().map(|other| other.id.clone());
                            if other.is_some() {
                                this.compare(other, cx);
                            }
                        }))
                        .named("graph-again"),
                )
        });
        let guesses = !self.list && shown.ties.iter().any(|tie| tie.kind == "mentions");
        let guesses = guesses.then(|| small(cx.text("projects.graph.hint"), false, cx));
        let waits =
            self.waits(cx) || other.is_some_and(|other| matches!(other.project, Loaded::Waiting));
        let body = if shown.groups.is_empty() {
            if waits {
                waiting_rows(6).into_any_element()
            } else {
                empty("hub", cx.text("projects.graph.empty"), None, cx)
                    .h(px(300.))
                    .into_any_element()
            }
        } else {
            let evidence = self.chosen(&shown).cloned();
            let evidence = evidence.map(|group| self.draw_evidence(&group, &shown, cx));
            let main = if self.list {
                self.draw_list(&shown, cx)
            } else {
                self.map.clone().into_any_element()
            };
            row()
                .items_start()
                .gap(px(14.))
                .child(div().flex_1().min_w_0().child(main))
                .children(evidence)
                .into_any_element()
        };
        column()
            .gap(px(12.))
            .child(self.draw_tools(&shown, cx))
            .children(self.draw_offers(cx))
            .child(self.draw_filters(&shown, cx))
            .children(self.draw_sums(&shown, cx))
            .children(guesses)
            .children(unsure)
            .child(body)
    }
}
