//! The events, steps and blocks a flow can be made of, searched and filtered. The library shows all of them, the
//! editor those that fit where a step is put in.

use crate::{
    catalog::{Catalog, Choice, Entry, Sort, Suggested},
    choose::{Offer, choose},
    draw::searched,
    words,
};
use gpui::{
    App, AppContext, Context, Div, Entity, EventEmitter, FocusHandle, Focusable, FontWeight,
    IntoElement, KeyDownEvent, Render, Role, ScrollStrategy, SharedString, Subscription,
    UniformListScrollHandle, Window, div, prelude::*, px, uniform_list,
};
use gpui_component::{
    button::{Button, ButtonVariants},
    input::{InputEvent, InputState},
};
use ows_ui::{
    Named, Paints, Words,
    parts::{column, failed, icon_button, quiet, row, symbol, waiting},
    pick::choice_button,
};
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq)]
pub enum What {
    /// Everything, to look around in.
    Library,
    Steps,
    Events,
}

/// What was chosen.
pub struct Picked(pub Entry);

#[derive(Clone)]
enum Line {
    Head(SharedString),
    Entry(Rc<Entry>, Option<SharedString>),
}

pub struct Picker {
    catalog: Entity<Catalog>,
    what: What,
    search: Entity<InputState>,
    app: Option<SharedString>,
    sort: Option<Sort>,
    view: &'static str,
    suggested: Vec<Suggested>,
    lines: Vec<Line>,
    /// How many entries fit.
    count: usize,
    /// The line the arrow keys are on.
    at: Option<usize>,
    /// The entry whose details the library shows.
    pub open: Option<String>,
    list: UniformListScrollHandle,
    _subscriptions: [Subscription; 2],
}
impl EventEmitter<Picked> for Picker {}
impl Focusable for Picker {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.search.focus_handle(cx)
    }
}

const VIEWS: [(&str, &str); 4] = [
    ("", "flows.catalog.all"),
    ("common", "flows.catalog.common"),
    ("recent", "flows.catalog.recent"),
    ("favorites", "flows.catalog.favorites"),
];

impl Picker {
    pub fn new(
        catalog: Entity<Catalog>,
        what: What,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let placeholder = cx.text(match what {
            What::Library => "flows.catalog.search",
            What::Steps => "flows.add.search",
            What::Events => "flows.catalog.searchEvents",
        });
        let search = cx.new(|cx| InputState::new(window, cx).placeholder(placeholder));
        let subscriptions = [
            cx.subscribe_in(&search, window, |this, _, event, _, cx| match event {
                InputEvent::Change => this.find(cx),
                InputEvent::PressEnter { .. } => this.take(cx),
                _ => {}
            }),
            cx.observe(&catalog, |this, _, cx| this.find(cx)),
        ];
        let mut this = Self {
            catalog,
            what,
            search,
            app: None,
            sort: None,
            view: "",
            suggested: vec![],
            lines: vec![],
            count: 0,
            at: None,
            open: None,
            list: UniformListScrollHandle::new(),
            _subscriptions: subscriptions,
        };
        this.find(cx);
        this
    }
    /// The steps that fit best where one is put in; they stand first.
    pub fn suggest(&mut self, suggested: Vec<Suggested>, cx: &mut Context<Self>) {
        self.suggested = suggested;
        self.find(cx);
    }

    fn find(&mut self, cx: &mut Context<Self>) {
        self.catalog.update(cx, Catalog::in_language);
        let catalog = self.catalog.read(cx);
        let query = self.search.read(cx).value().trim().to_lowercase();
        let logic = cx.text(Sort::Logic.label());
        let offered = |entry: &&Entry| match (self.what, &entry.choice) {
            (What::Steps, Choice::Event(_)) => false,
            (What::Events, choice) => matches!(choice, Choice::Event(_)),
            _ => true,
        };
        let plain =
            query.is_empty() && self.app.is_none() && self.sort.is_none() && self.view.is_empty();
        let promoted: Vec<_> = self
            .suggested
            .iter()
            .filter(|_| plain)
            .filter_map(|one| {
                let entry = catalog
                    .entries
                    .iter()
                    .find(|entry| entry.id == one.id && entry.is_ready())?;
                let mut entry = entry.clone();
                if let (Choice::Control(_, list), Some(found)) = (&mut entry.choice, &one.list) {
                    *list = Some(found.clone());
                }
                Some((entry, one.reason.clone()))
            })
            .take(3)
            .collect();
        let recent = catalog.recent();
        let mut found: Vec<(usize, &Entry)> = catalog
            .entries
            .iter()
            .filter(offered)
            .filter(|entry| self.app.as_ref().is_none_or(|app| entry.app == *app))
            .filter(|entry| self.sort.is_none_or(|sort| entry.sort == sort))
            .filter(|entry| !promoted.iter().any(|(one, _)| one.id == entry.id))
            .filter_map(|entry| {
                let place = recent.iter().position(|id| *id == entry.id);
                match self.view {
                    "common" if !entry.common => return None,
                    "favorites" if !catalog.is_favorite(&entry.id) => return None,
                    "recent" => place?,
                    _ => 0,
                };
                let rank = entry.rank(&query)?;
                Some(if !query.is_empty() {
                    (rank, entry)
                } else if self.view == "recent" {
                    (place.unwrap_or_default(), entry)
                } else if entry.sort == Sort::Ai || entry.group == logic {
                    (0, entry)
                } else {
                    (if entry.common { 1 } else { 2 }, entry)
                })
            })
            .collect();
        found.sort_by_key(|(order, _)| *order);
        self.count = found.len() + promoted.len();
        let mut lines = vec![];
        if !promoted.is_empty() {
            lines.push(Line::Head(cx.text("flows.suggest.title")));
            let shown = promoted.into_iter();
            lines.extend(shown.map(|(entry, reason)| Line::Entry(Rc::new(entry), Some(reason))));
        }
        if query.is_empty() && self.view != "recent" {
            let mut groups: Vec<(SharedString, Vec<&Entry>)> = vec![];
            for (_, entry) in found {
                match groups.iter_mut().find(|(name, _)| *name == entry.group) {
                    Some((_, entries)) => entries.push(entry),
                    None => groups.push((entry.group.clone(), vec![entry])),
                }
            }
            for (name, entries) in groups {
                lines.push(Line::Head(name));
                lines.extend(
                    entries
                        .into_iter()
                        .map(|entry| Line::Entry(Rc::new(entry.clone()), None)),
                );
            }
        } else {
            lines.extend(
                found
                    .into_iter()
                    .map(|(_, entry)| Line::Entry(Rc::new(entry.clone()), None)),
            );
        }
        self.lines = lines;
        self.at = (!query.is_empty()).then(|| self.next(None, true)).flatten();
        self.list.scroll_to_item(0, ScrollStrategy::Top);
        cx.notify();
    }

    fn may(&self, line: &Line) -> bool {
        matches!(line, Line::Entry(entry, _) if self.what == What::Library || entry.is_ready())
    }
    /// The next line that can be chosen from here.
    fn next(&self, from: Option<usize>, down: bool) -> Option<usize> {
        let fits = |at: &usize| self.may(&self.lines[*at]);
        match (from, down) {
            (None, _) => (0..self.lines.len()).find(fits),
            (Some(from), true) => (from + 1..self.lines.len()).find(fits),
            (Some(from), false) => (0..from).rev().find(fits),
        }
    }
    fn take(&mut self, cx: &mut Context<Self>) {
        if let Some(Line::Entry(entry, _)) = self.at.and_then(|at| self.lines.get(at)) {
            self.pick((**entry).clone(), cx);
        }
    }
    fn pick(&mut self, entry: Entry, cx: &mut Context<Self>) {
        if self.what == What::Library {
            self.open = Some(entry.id.clone());
        } else if entry.is_ready() {
            self.catalog
                .update(cx, |catalog, cx| catalog.used(&entry.id, cx));
        } else {
            return;
        }
        cx.emit(Picked(entry));
        cx.notify();
    }
    fn pressed(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let down = match event.keystroke.key.as_str() {
            "down" => true,
            "up" => false,
            _ => return,
        };
        if let Some(at) = self.next(self.at, down) {
            self.at = Some(at);
            self.list.scroll_to_item(at, ScrollStrategy::Nearest);
        }
        cx.stop_propagation();
        cx.notify();
    }

    fn is_filtered(&self) -> bool {
        self.app.is_some() || self.sort.is_some() || !self.view.is_empty()
    }
    /// The apps that have events or steps here, those with the most first.
    fn apps(&self, cx: &App) -> Vec<(SharedString, String, usize, usize)> {
        let mut apps: Vec<(SharedString, String, usize, usize)> = vec![];
        for entry in self.catalog.read(cx).entries.iter() {
            if entry.app.is_empty() {
                continue;
            }
            let is_event = matches!(entry.choice, Choice::Event(_));
            let at = apps
                .iter()
                .position(|app| app.0 == entry.app)
                .unwrap_or_else(|| {
                    apps.push((entry.app.clone(), entry.module.clone(), 0, 0));
                    apps.len() - 1
                });
            if is_event {
                apps[at].2 += 1;
            } else {
                apps[at].3 += 1;
            }
        }
        apps.sort_by_key(|(_, _, events, steps)| std::cmp::Reverse(events + steps));
        apps
    }

    fn filters(&self, cx: &mut Context<Self>) -> Div {
        let this = cx.entity();
        let title = cx.text("flows.catalog.apps");
        let shown = self.app.clone().unwrap_or_else(|| title.clone());
        let of = this.clone();
        let mut sorts = vec![(None, cx.text("flows.catalog.types"))];
        let kinds = Sort::ALL
            .into_iter()
            .filter(|sort| self.what == What::Library || *sort != Sort::Event);
        sorts.extend(kinds.map(|sort| (Some(sort), cx.text(sort.label()))));
        let views = VIEWS
            .iter()
            .map(|(key, label)| (*key, cx.text(label)))
            .collect();
        let by_sort = this.clone();
        row()
            .flex_wrap()
            .gap(px(8.))
            .child(
                Button::new("picker-app")
                    .outline()
                    .dropdown_caret(true)
                    .label(shown)
                    .on_click(move |_, window, cx| {
                        let apps = of.read(cx).apps(cx);
                        let mut offers = vec![Offer::new("", title.clone())];
                        offers.extend(apps.into_iter().map(|(name, module, events, steps)| {
                            let counts = [("events", events.into()), ("steps", steps.into())];
                            Offer::new(name.to_string(), name)
                                .line(cx.text_with("flows.catalog.counts", &counts))
                                .icon(words::icon(&module))
                        }));
                        let of = of.clone();
                        choose(
                            title.clone(),
                            cx.text("flows.choose.search"),
                            offers,
                            move |app, _, cx| {
                                of.update(cx, |this, cx| {
                                    this.app = (!app.is_empty()).then(|| app.into());
                                    this.find(cx);
                                });
                            },
                            window,
                            cx,
                        );
                    })
                    .named("picker-app"),
            )
            .when(self.what != What::Events, |filters| {
                filters.child(choice_button(
                    "picker-type",
                    &self.sort,
                    sorts,
                    move |sort, _, cx| {
                        by_sort.update(cx, |this, cx| {
                            this.sort = sort;
                            this.find(cx);
                        });
                    },
                ))
            })
            .child(choice_button(
                "picker-view",
                &self.view,
                views,
                move |view, _, cx| {
                    this.update(cx, |this, cx| {
                        this.view = view;
                        this.find(cx);
                    });
                },
            ))
    }

    /// The largest apps, to begin with where nothing is looked for yet.
    fn tiles(&self, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let tiles: Vec<_> = self
            .apps(cx)
            .into_iter()
            .take(6)
            .map(|(name, module, events, steps)| {
                let counts = [("events", events.into()), ("steps", steps.into())];
                let app = name.clone();
                row()
                    .id(SharedString::from(format!("app {name}")))
                    .role(Role::Button)
                    .relative()
                    .w(px(176.))
                    .gap(px(10.))
                    .p(px(10.))
                    .rounded(px(10.))
                    .border_1()
                    .border_color(paint.outline_variant)
                    .cursor_pointer()
                    .hover(|tile| tile.bg(paint.surface_hover))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.app = Some(app.clone());
                        this.find(cx);
                    }))
                    .child(symbol(words::icon(&module)).size(px(20.)))
                    .child(
                        column()
                            .min_w_0()
                            .child(div().truncate().child(name.clone()))
                            .child(
                                quiet(cx.text_with("flows.catalog.counts", &counts), cx)
                                    .text_size(px(11.))
                                    .truncate(),
                            ),
                    )
                    .named(format!("app {name}"))
            })
            .collect();
        row().flex_wrap().gap(px(8.)).children(tiles)
    }

    fn line(&self, at: usize, cx: &mut Context<Self>) -> gpui::AnyElement {
        let paint = cx.paint();
        let (entry, reason) = match &self.lines[at] {
            Line::Head(text) => {
                return row()
                    .h(px(56.))
                    .items_end()
                    .pb(px(6.))
                    .px(px(8.))
                    .text_size(px(13.))
                    .font_weight(FontWeight::BOLD)
                    .child(text.clone())
                    .into_any_element();
            }
            Line::Entry(entry, reason) => (entry.clone(), reason.clone()),
        };
        let ready = self.may(&self.lines[at]);
        let marked = self.catalog.read(cx).is_favorite(&entry.id);
        let line = match &entry.choice {
            Choice::Call(function) if !entry.is_ready() => {
                let why = &function.availability;
                words::unavailable(&why.state, why.reason.as_deref(), cx)
            }
            _ => reason.unwrap_or_else(|| entry.hint.clone()),
        };
        let open = self.open.as_ref() == Some(&entry.id) || self.at == Some(at);
        let favorite = cx.text_with(
            "flows.catalog.favorite",
            &[("name", entry.label.clone().into())],
        );
        let id = entry.id.clone();
        let star = icon_button(
            SharedString::from(format!("mark {id}")),
            if marked { "star-fill" } else { "star" },
            favorite,
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            cx.stop_propagation();
            this.catalog.update(cx, |catalog, cx| catalog.mark(&id, cx));
        }))
        .named(format!("mark {}", entry.id));
        let hover = SharedString::from(format!("line {}", entry.id));
        let group_words = (!entry.app.is_empty() && self.app.is_none() && entry.group != entry.app)
            .then(|| entry.app.clone());
        row()
            .id(SharedString::from(format!("entry {}", entry.id)))
            .role(Role::Button)
            .aria_label(entry.label.clone())
            .group(hover.clone())
            .relative()
            .h(px(56.))
            .w_full()
            .px(px(8.))
            .gap(px(10.))
            .rounded(px(8.))
            .map(|line| {
                if ready {
                    line.cursor_pointer()
                        .hover(|line| line.bg(paint.surface_hover))
                } else {
                    line.opacity(0.6)
                }
            })
            .when(open, |line| line.bg(paint.surface_hover))
            .on_click(cx.listener({
                let entry = entry.clone();
                move |this, _, _, cx| this.pick((*entry).clone(), cx)
            }))
            .child(symbol(entry.icon()).flex_none().size(px(20.)))
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .child(div().truncate().child(entry.label.clone()))
                    .child(
                        quiet(
                            match group_words {
                                Some(app) => format!("{app} \u{b7} {line}").into(),
                                None => line,
                            },
                            cx,
                        )
                        .text_size(px(12.))
                        .truncate(),
                    ),
            )
            .child(
                div()
                    .when(!marked, |star| {
                        star.invisible().group_hover(hover, |star| star.visible())
                    })
                    .child(star),
            )
            .named(format!("entry {}", entry.id))
            .into_any_element()
    }
}

impl Render for Picker {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let catalog = self.catalog.read(cx);
        if let Some(problem) = catalog.problem.clone() {
            let again = cx.listener(|this, _, _, cx| this.catalog.update(cx, Catalog::read));
            return column().size_full().child(failed(&problem, again, cx));
        }
        if !catalog.is_ready() {
            return column().size_full().child(waiting(cx));
        }
        let plain = self.search.read(cx).value().trim().is_empty() && !self.is_filtered();
        let count = cx.text_with("flows.catalog.results", &[("count", self.count.into())]);
        let list = uniform_list(
            "entries",
            self.lines.len(),
            cx.processor(|this, range: std::ops::Range<usize>, _, cx| {
                range.map(|at| this.line(at, cx)).collect()
            }),
        )
        .track_scroll(&self.list)
        .flex_1()
        .min_h_0();
        column()
            .size_full()
            .gap(px(10.))
            .on_key_down(cx.listener(Self::pressed))
            .child(searched("search-steps", &self.search))
            .child(self.filters(cx))
            .when(self.what == What::Library && plain, |picker| {
                picker.child(self.tiles(cx))
            })
            .child(
                row()
                    .justify_between()
                    .min_h(px(28.))
                    .child(quiet(count, cx).text_size(px(12.)))
                    .when(!plain, |line| {
                        line.child(
                            Button::new("clear-filters")
                                .ghost()
                                .label(cx.text("flows.activity.clearFilters"))
                                .on_click(cx.listener(|this, _, window, cx| {
                                    (this.app, this.sort, this.view) = (None, None, "");
                                    this.search
                                        .update(cx, |search, cx| search.set_value("", window, cx));
                                    this.find(cx);
                                }))
                                .named("clear-filters"),
                        )
                    }),
            )
            .map(|picker| {
                if self.lines.is_empty() {
                    picker.child(quiet(cx.text("flows.catalog.empty"), cx).py(px(16.)))
                } else {
                    picker.child(list)
                }
            })
    }
}
