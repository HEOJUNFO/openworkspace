//! The console: its sections on the left, a search over every page and setting, and the page that is open.

use crate::{
    catalog::{self, Section, Spec},
    home::Home,
    knowledge::Knowledge,
    known::Known,
    module::ModuleSettings,
    settings,
};
use gpui::{
    AnyElement, App, AppContext, Context, Entity, IntoElement, Render, SharedString, Subscription,
    Window, div, prelude::*, px,
};
use gpui_component::{
    input::{Input, InputEvent, InputState},
    scroll::ScrollableElement,
};
use ows_ui::{
    Named, Page, Paints, Route, Words,
    board::Board,
    cards::{front, line, lines},
    open,
    parts::{
        Parts, column, empty, heading, main_head, quiet, row, side, side_head, side_row, symbol,
    },
    workspace::Opened,
};
use std::collections::BTreeSet;

/// The modules whose settings stand under a heading of the long section Apps.
const GROUPS: [(&str, &[&str]); 6] = [
    (
        "collaboration",
        &[
            "mail",
            "calendar",
            "contacts",
            "outbound",
            "chat",
            "notifications",
            "todos",
        ],
    ),
    (
        "documents",
        &[
            "drive",
            "files",
            "office",
            "exchange",
            "features",
            "sites",
            "forms",
            "nextcloud",
        ],
    ),
    (
        "meetings",
        &[
            "rtc",
            "meet",
            "minutes",
            "recording",
            "transcription",
            "translation",
        ],
    ),
    ("intelligence", &["models", "copilot", "knowledge"]),
    ("automation", &["automation", "projects"]),
    (
        "services",
        &["identity", "admin", "organization", "authorization"],
    ),
];

/// A place in the navigation.
#[derive(Clone)]
pub struct Place {
    pub id: String,
    pub section: Section,
    group: Option<&'static str>,
    order: u16,
    pub name: SharedString,
    pub route: Route,
}

/// Every place the person has, in the order of the navigation: the pages, and the settings of the modules that have no
/// page of their own.
pub fn places(cx: &App) -> Vec<Place> {
    let mut places: Vec<Place> = crate::pages::SPECS
        .iter()
        .filter(|spec| spec.is_open(cx))
        .map(|spec| place_of(spec, cx))
        .collect();
    let settings = Known::of(cx).settings.ready().cloned().unwrap_or_default();
    let mut seen = BTreeSet::from(["drive".to_owned()]);
    for setting in settings.iter() {
        let module = &setting.module;
        if !seen.insert(module.clone()) || catalog::find(&format!("{module}.settings")).is_some() {
            continue;
        }
        let (section, order) = match module.as_str() {
            "workspace" => (Section::Account, 10),
            "localization" => (Section::Account, 30),
            _ => (Section::Apps, 100 + seen.len() as u16),
        };
        let group = GROUPS
            .iter()
            .find(|(_, modules)| modules.contains(&module.as_str()));
        places.push(Place {
            id: module.clone(),
            section,
            group: group
                .map(|(group, _)| *group)
                .filter(|_| section == Section::Apps),
            order,
            name: settings::module_name(setting, cx),
            route: Route::of(["admin", module]),
        });
    }
    places.sort_by_key(|place| (place.section, place.order));
    places
}
fn place_of(spec: &Spec, cx: &App) -> Place {
    Place {
        id: spec.id.to_owned(),
        section: spec.section,
        group: spec.group,
        order: spec.order,
        name: spec.name(cx),
        route: Route::of(["admin", "p", spec.id]),
    }
}

pub struct Console {
    search: Entity<InputState>,
    /// The page that is open, by its id. None is the home of the console.
    current: Option<(String, Box<dyn Opened>)>,
    /// Where in the page.
    inside: Route,
    home: Entity<Board<Home>>,
    /// What is unfolded in the navigation.
    unfolded: BTreeSet<String>,
    lost: bool,
    _heard: Vec<Subscription>,
}

impl Console {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let known = Known::begin(cx);
        let hint = cx.text("admin.searchSettings");
        let search = cx.new(|cx| InputState::new(window, cx).placeholder(hint));
        let _heard = vec![
            cx.observe(&known, |_, _, cx| cx.notify()),
            cx.subscribe_in(&search, window, |this, _, event, window, cx| match event {
                InputEvent::PressEnter { .. } => {
                    if let Some((route, ..)) = this.found(cx).into_iter().next() {
                        open(route, window, cx);
                    }
                }
                _ => cx.notify(),
            }),
        ];
        Self {
            search,
            current: None,
            inside: Route::default(),
            home: cx.new(|cx| Board::new(window, cx, Home::new)),
            unfolded: BTreeSet::new(),
            lost: false,
            _heard,
        }
    }

    fn words(&self, cx: &App) -> String {
        self.search.read(cx).value().trim().to_lowercase()
    }
    /// The pages and settings the words fit: where each is, what it is called, and what it belongs to.
    fn found(&self, cx: &App) -> Vec<(Route, SharedString, SharedString, &'static str)> {
        let words = self.words(cx);
        if words.is_empty() {
            return vec![];
        }
        let mut found: Vec<_> = places(cx)
            .into_iter()
            .filter(|place| place.name.to_lowercase().contains(&words))
            .map(|place| {
                let section = place.section;
                (place.route, place.name, section.name(cx), section.icon())
            })
            .collect();
        let settings = Known::of(cx).settings.ready().cloned().unwrap_or_default();
        for setting in settings.iter() {
            let name = settings::label(setting, cx);
            if name.to_lowercase().contains(&words) || setting.key.to_lowercase().contains(&words) {
                let route = Route::of(["admin", &setting.module]).with("setting", &setting.key);
                found.push((route, name, settings::module_name(setting, cx), "tune"));
            }
            if found.len() > 60 {
                break;
            }
        }
        found
    }

    fn draw_nav(&self, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let places = places(cx);
        let current = self.current.as_ref().map(|(id, _)| id.as_str());
        let mut rows: Parts = vec![
            side_row("home", current.is_none(), cx)
                .child(symbol("home").size(px(18.)))
                .child(cx.text("admin.home"))
                .on_click(|_, window, cx| open(Route::of(["admin"]), window, cx))
                .named("page home")
                .into_any_element(),
        ];
        let is_open = |place: &Place| current == Some(place.id.as_str());
        for section in Section::ALL {
            let mine: Vec<_> = places
                .iter()
                .filter(|place| place.section == section)
                .collect();
            if mine.is_empty() {
                continue;
            }
            let unfolded =
                self.unfolded.contains(section.id()) || mine.iter().any(|place| is_open(place));
            rows.push(self.draw_fold(
                section.id(),
                Some(section.icon()),
                section.name(cx),
                unfolded,
                cx,
            ));
            if !unfolded {
                continue;
            }
            let mut groups: Vec<&'static str> = vec![];
            for place in &mine {
                match place.group {
                    None => rows.push(draw_place(place, is_open(place), 34., cx)),
                    Some(group) if !groups.contains(&group) => groups.push(group),
                    Some(_) => {}
                }
            }
            for group in groups {
                let mine: Vec<_> = mine
                    .iter()
                    .filter(|place| place.group == Some(group))
                    .collect();
                let unfolded =
                    self.unfolded.contains(group) || mine.iter().any(|place| is_open(place));
                let name = cx.text(&format!("admin.nav.{group}"));
                rows.push(self.draw_fold(group, None, name, unfolded, cx));
                if unfolded {
                    rows.extend(
                        mine.iter()
                            .map(|place| draw_place(place, is_open(place), 48., cx)),
                    );
                }
            }
        }
        side(cx)
            .child(side_head(cx.text("admin.name"), div()))
            .child(
                div()
                    .relative()
                    .px(px(10.))
                    .pb(px(8.))
                    .child(
                        Input::new(&self.search)
                            .cleanable(true)
                            .prefix(symbol("search").size(px(16.))),
                    )
                    .named("search-console"),
            )
            .child(
                div().flex_1().min_h_0().child(
                    div()
                        .size_full()
                        .overflow_y_scrollbar()
                        .child(column().px(px(8.)).pb(px(16.)).children(rows)),
                ),
            )
            .child(
                column()
                    .flex_none()
                    .px(px(16.))
                    .py(px(10.))
                    .border_t_1()
                    .border_color(paint.outline_variant)
                    .child(div().truncate().child(Known::organization_name(cx)))
                    .child(div().text_size(px(12.)).opacity(0.8).child(cx.text(
                        if Known::is_deployment(cx) {
                            "admin.scope.deployment"
                        } else if Known::is_whole(cx) {
                            "admin.scope.organization"
                        } else {
                            "admin.scope.delegated"
                        },
                    ))),
            )
            .into_any_element()
    }

    /// A heading of the navigation that unfolds what is under it.
    fn draw_fold(
        &self,
        id: &'static str,
        icon: Option<&str>,
        name: SharedString,
        unfolded: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        side_row(SharedString::from(id), false, cx)
            .when(icon.is_none(), |row| row.pl(px(34.)))
            .children(icon.map(|icon| symbol(icon).size(px(18.))))
            .child(div().flex_1().min_w_0().truncate().child(name))
            .child(
                symbol(if unfolded {
                    "keyboard_arrow_down"
                } else {
                    "chevron_right"
                })
                .size(px(16.)),
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                if !this.unfolded.remove(id) {
                    this.unfolded.insert(id.to_owned());
                }
                cx.notify();
            }))
            .named(format!("fold {id}"))
            .into_any_element()
    }

    fn draw_found(&self, cx: &mut Context<Self>) -> AnyElement {
        let found = self.found(cx);
        let none = found.is_empty();
        let rows: Parts = found
            .into_iter()
            .enumerate()
            .map(|(at, (route, name, under, icon))| {
                let label = name.clone();
                line(Some(front(icon, cx)), name, [under], vec![], cx)
                    .id(("found", at))
                    .px(px(8.))
                    .cursor_pointer()
                    .hover(|row| row.bg(cx.paint().surface_hover))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.search
                            .update(cx, |search, cx| search.set_value("", window, cx));
                        open(route.clone(), window, cx);
                    }))
                    .named(format!("found {label}"))
                    .into_any_element()
            })
            .collect();
        column()
            .size_full()
            .child(main_head(cx).child(heading(cx.text("admin.searchResults"))))
            .child(
                div().flex_1().min_h_0().child(
                    div().size_full().overflow_y_scrollbar().child(
                        div()
                            .p(px(16.))
                            .max_w(px(760.))
                            .child(lines(rows, cx))
                            .children(none.then(|| quiet(cx.text("ui.nothingFound"), cx))),
                    ),
                ),
            )
            .into_any_element()
    }
}

fn draw_place(place: &Place, is_open: bool, indent: f32, cx: &App) -> AnyElement {
    let route = place.route.clone();
    side_row(SharedString::from(place.id.clone()), is_open, cx)
        .pl(px(indent))
        .child(div().min_w_0().truncate().child(place.name.clone()))
        .on_click(move |_, window, cx| open(route.clone(), window, cx))
        .named(format!("page {}", place.id))
        .into_any_element()
}

impl Page for Console {
    fn go(&mut self, route: &Route, window: &mut Window, cx: &mut Context<Self>) {
        self.lost = false;
        let (id, rest) = match (route.part(1), route.part(2)) {
            (None, _) => {
                self.current = None;
                cx.notify();
                return;
            }
            (Some("p"), Some(page)) => (page.to_owned(), 3),
            // A module that has a page of its own for its settings opens that one.
            (Some(module), _) => {
                let own = format!("{module}.settings");
                let own = catalog::find(&own).map(|spec| spec.id.to_owned());
                let module = if module == "drive" { "files" } else { module };
                (own.unwrap_or_else(|| module.to_owned()), 2)
            }
        };
        let inside = Route {
            path: route.path.iter().skip(rest).cloned().collect(),
            query: route.query.clone(),
        };
        let same = self.current.as_ref().is_some_and(|(open, _)| *open == id);
        if !same {
            let page: Option<Box<dyn Opened>> = match catalog::find(&id) {
                Some(spec) => Some((spec.make)(window, cx)),
                None if id.contains('.') => None,
                // Knowledge has more than its settings.
                None if id == "knowledge" => Some(Box::new(
                    cx.new(|cx| Board::new(window, cx, Knowledge::new)),
                )),
                None => {
                    let module = id.clone();
                    Some(Box::new(cx.new(|cx| {
                        Board::new(window, cx, |window, cx| {
                            ModuleSettings::new(module, window, cx)
                        })
                    })))
                }
            };
            self.lost = page.is_none();
            self.current = page.map(|page| (id, page));
            self.inside = Route::default();
        }
        if let Some((_, page)) = &self.current
            && inside != self.inside
        {
            page.go(&inside, window, cx);
            self.inside = inside;
        }
        cx.notify();
    }
}

impl Render for Console {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let main = if !self.words(cx).is_empty() {
            self.draw_found(cx)
        } else if self.lost {
            empty("search", cx.text("admin.noPage"), None, cx).into_any_element()
        } else {
            match &self.current {
                Some((_, page)) => page.view().into_any_element(),
                None => self.home.clone().into_any_element(),
            }
        };
        row()
            .items_stretch()
            .size_full()
            .child(self.draw_nav(cx))
            .child(div().flex_1().min_w_0().h_full().child(main))
    }
}
