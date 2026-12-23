//! Flows: what starts by itself, and what it does then. The page's app is `modules/automation/client/`. This one shows
//! the starters and templates, the person's flows, their runs, the library of steps and the connections, and edits a
//! flow as a chart. Definitions are read and written exactly as the page does, so that either opens the other's.

mod activity;
mod catalog;
mod chart;
mod choose;
mod connections;
mod draw;
mod editor;
mod flow;
mod home;
mod import;
mod library;
mod mine;
mod model;
mod picker;
mod run;
mod start;
mod traces;
mod words;

use catalog::Catalog;
use gpui::{
    AnyView, AppContext, Context, Entity, IntoElement, Render, SharedString, Window, div,
    prelude::*, px,
};
use gpui_component::button::{Button, ButtonVariants};
use ows_ui::{
    Entry, Named, Page, Paints, Route, Words, Workspace, open, page,
    parts::{Ask, column, quiet, row, side, side_head, side_row, side_section, symbol},
    workspace::open_in_browser,
};

pub fn entry() -> Entry {
    // The page's own words, and the few this client needs beside them.
    ows_ui::texts::add(
        include_str!(concat!(env!("OUT_DIR"), "/words.en.json")),
        include_str!(concat!(env!("OUT_DIR"), "/words.zh-CN.json")),
    );
    ows_ui::texts::add(
        include_str!("../texts/en.json"),
        include_str!("../texts/zh-CN.json"),
    );
    Entry {
        id: "flows",
        name: "flows.nav.studio",
        icon: "account_tree",
        module: "automation",
        routes: &["flows"],
        pinned: false,
        admins: false,
        page: page!(Flows),
    }
}

/// The places of the list on the left, in the page's order.
const PLACES: [(&str, &str, &str); 5] = [
    ("", "explore", "flows.nav.discover"),
    ("mine", "account_tree", "flows.nav.mine"),
    ("activity", "history", "flows.nav.activity"),
    ("traces", "route", "flows.nav.traces"),
    ("catalog", "apps", "flows.catalog.title"),
];

pub struct Flows {
    catalog: Entity<Catalog>,
    place: String,
    view: AnyView,
}

impl Flows {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        words::learn_names();
        let catalog = Catalog::open(cx);
        let view = cx.new(|cx| home::Discover::new(window, cx)).into();
        Self {
            catalog,
            place: String::new(),
            view,
        }
    }

    fn list(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let places = PLACES.iter().map(|(place, icon, label)| {
            side_row(
                SharedString::from(format!("place {place}")),
                self.place == *place,
                cx,
            )
            .on_click(move |_, window, cx| open(route(place), window, cx))
            .child(symbol(icon).size(px(18.)))
            .child(cx.text(label))
            .named(format!("place {place}"))
        });
        let places: Vec<_> = places.collect();
        let connections = connections::TABS.iter().map(|(tab, icon)| {
            let place = format!("connections/{tab}");
            let to = Route::of(["flows", "connections", tab]);
            side_row(
                SharedString::from(format!("place {place}")),
                self.place == place,
                cx,
            )
            .on_click(move |_, window, cx| open(to.clone(), window, cx))
            .child(symbol(icon).size(px(18.)))
            .child(cx.text(&format!("flows.hub.tabs.{tab}")))
            .named(format!("place {place}"))
        });
        let connections: Vec<_> = connections.collect();
        side(cx)
            .child(side_head(
                cx.text("flows.nav.studio"),
                Button::new("new-flow")
                    .primary()
                    .icon(symbol("add"))
                    .label(cx.text("flows.nav.create"))
                    .on_click(cx.listener(|_, _, window, cx| home::from_nothing(window, cx)))
                    .named("new-flow"),
            ))
            .children(places)
            .child(
                side_row("place approvals", false, cx)
                    .on_click(|_, window, cx| open(Route::of(["approvals"]), window, cx))
                    .child(symbol("task_alt").size(px(18.)))
                    .child(cx.text("flows.nav.approvals"))
                    .named("place approvals"),
            )
            .when(Workspace::of(cx).has("copilot"), |side| {
                // Skills are the assistant's own pages, which the page's app only frames.
                side.child(
                    side_row("place skills", false, cx)
                        .on_click(|_, _, cx| open_in_browser(&Route::of(["flows", "skills"]), cx))
                        .child(symbol("school").size(px(18.)))
                        .child(div().flex_1().child(cx.text("flows.nav.skills")))
                        .child(symbol("open_in_new").size(px(14.)).opacity(0.7))
                        .named("place skills"),
                )
            })
            .child(side_section(cx.text("flows.connectors.title")))
            .children(connections)
    }
}

fn route(place: &str) -> Route {
    if place.is_empty() {
        Route::of(["flows"])
    } else {
        Route::of(["flows", place])
    }
}

impl Page for Flows {
    fn go(&mut self, route: &Route, window: &mut Window, cx: &mut Context<Self>) {
        let id = route.part(2).unwrap_or_default().to_owned();
        let catalog = self.catalog.clone();
        let mut place = route.part(1).unwrap_or_default().to_owned();
        self.view = match (place.as_str(), id.as_str()) {
            ("f", id) if !id.is_empty() => cx
                .new(|cx| editor::Editor::new(id, catalog, window, cx))
                .into(),
            ("r", id) if !id.is_empty() => cx.new(|cx| run::page::RunPage::new(id, cx)).into(),
            ("mine", _) => cx.new(|cx| mine::Mine::new(catalog, window, cx)).into(),
            ("activity", _) => cx.new(|cx| activity::Activity::new(None, cx)).into(),
            ("traces", id) => {
                let named = |name: &str| route.get(name).map(str::to_owned);
                let of = Some(id.to_owned())
                    .filter(|id| !id.is_empty())
                    .or(named("trace"))
                    .map(traces::Of::Trace)
                    .or(named("correlation").map(traces::Of::Correlation))
                    .or(named("run").map(traces::Of::Run));
                cx.new(|cx| traces::Traces::new(of, window, cx)).into()
            }
            ("catalog", _) => cx
                .new(|cx| library::Library::new(catalog, window, cx))
                .into(),
            ("connections", tab) => {
                let tab = connections::tab(tab);
                place = format!("connections/{tab}");
                cx.new(|cx| connections::Connections::new(tab, cx)).into()
            }
            ("approvals", _) => return open(Route::of(["approvals"]), window, cx),
            // A report's delivery, a record's anchor and the assistant's skills are shown by the page.
            ("report" | "external-ref" | "skills", _) => return open_in_browser(route, cx),
            _ => {
                place.clear();
                cx.new(|cx| home::Discover::new(window, cx)).into()
            }
        };
        self.place = place;
        if route.get("create") == Some("flow") {
            // A link may ask for a new flow, but the person makes it.
            let hint = cx.text("flows.nav.flowHint");
            let this = cx.entity();
            Ask::new(cx.text("flows.nav.create"), cx.text("flows.nav.create")).open(
                move |_, cx| quiet(hint.clone(), cx).into_any_element(),
                move |window, cx| {
                    this.update(cx, |_, cx| home::from_nothing(window, cx));
                    true
                },
                window,
                cx,
            );
        }
        cx.notify();
    }
}

impl Render for Flows {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        // The chart takes the whole width.
        let wide = matches!(self.place.as_str(), "f" | "r");
        row()
            .items_stretch()
            .size_full()
            .bg(paint.surface)
            .text_color(paint.on_surface)
            .when(!wide, |page| page.child(self.list(cx)))
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .child(self.view.clone()),
            )
    }
}

#[cfg(test)]
mod tests {
    use ows_ui::Language;
    use std::{fs, path::Path};

    fn sources(folder: &Path, all: &mut Vec<(String, String)>) {
        for file in fs::read_dir(folder).unwrap() {
            let path = file.unwrap().path();
            if path.is_dir() {
                sources(&path, all);
            } else {
                let code = fs::read_to_string(&path).unwrap();
                all.push((path.display().to_string(), code));
            }
        }
    }

    /// Every text the code names is there, in both languages. Most are the page's own: one that is renamed there fails
    /// here.
    #[test]
    fn texts_are_complete() {
        ows_ui::texts::check(
            include_str!("../texts/en.json"),
            include_str!("../texts/zh-CN.json"),
            &[],
            &["flows."],
        );
        super::entry();
        let mut all = vec![];
        sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut all);
        let mut missing = vec![];
        for (file, code) in &all {
            for word in code.split('"').skip(1).step_by(2) {
                let is_id = word.starts_with("flows.")
                    && !word.ends_with('.')
                    && word
                        .bytes()
                        .all(|byte| byte.is_ascii_alphanumeric() || b".-_".contains(&byte));
                let there = |language: Language| language.text_if(word).is_some();
                if is_id && !(there(Language::English) && there(Language::Chinese)) {
                    missing.push(format!("{word} in {file}"));
                }
            }
        }
        assert!(missing.is_empty(), "no text for {missing:#?}");
    }
}
