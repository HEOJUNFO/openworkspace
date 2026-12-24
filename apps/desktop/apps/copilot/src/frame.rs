//! The parts of an app that are opened from the list at its side: one is on screen, and the others stay as they were
//! left.

use gpui::{
    AnyElement, App, IntoElement, ParentElement, SharedString, Styled, Window, div, prelude::*, px,
};
use ows_ui::{
    Named, Route, Words, Workspace, open,
    parts::{count, side_row, symbol},
    workspace::Opened,
};
use std::collections::HashMap;

pub struct Part {
    pub name: &'static str,
    pub icon: &'static str,
    pub title: &'static str,
    /// Whether guests go without it: it is about one's own agent.
    pub members: bool,
    /// Whether it is listed, or reached by its address alone.
    pub listed: bool,
    pub page: fn(&mut Window, &mut App) -> Box<dyn Opened>,
}
impl Part {
    pub const fn new(
        name: &'static str,
        icon: &'static str,
        title: &'static str,
        page: fn(&mut Window, &mut App) -> Box<dyn Opened>,
    ) -> Self {
        Self {
            name,
            icon,
            title,
            members: false,
            listed: true,
            page,
        }
    }
    pub const fn for_members(mut self) -> Self {
        self.members = true;
        self
    }
    pub const fn by_address(mut self) -> Self {
        self.listed = false;
        self
    }
}

/// [`Part::page`] of a page made of the shared parts.
macro_rules! board {
    ($sheet:expr) => {
        |window, cx| {
            Box::new(gpui::AppContext::new(cx, |cx| {
                ows_ui::board::Board::new(window, cx, |_, _| $sheet)
            }))
        }
    };
}
/// The same, for a page that holds fields.
macro_rules! board_with {
    ($sheet:expr) => {
        |window, cx| {
            Box::new(gpui::AppContext::new(cx, |cx| {
                ows_ui::board::Board::new(window, cx, $sheet)
            }))
        }
    };
}
pub(crate) use {board, board_with};

/// Guests have no agent of their own.
pub fn is_member(cx: &App) -> bool {
    let me = &Workspace::of(cx).me;
    let workspace = me.workspace.as_ref();
    workspace.is_some_and(|workspace| workspace.role != "guest")
}

pub struct Frame {
    app: &'static str,
    parts: &'static [Part],
    open: Option<&'static Part>,
    pages: HashMap<&'static str, Box<dyn Opened>>,
}

impl Frame {
    pub fn new(app: &'static str, parts: &'static [Part]) -> Self {
        Self {
            app,
            parts,
            open: None,
            pages: HashMap::new(),
        }
    }
    /// Opens the part the route names, and says whether there is one.
    pub fn go(&mut self, route: &Route, window: &mut Window, cx: &mut App) -> bool {
        let asked = route.part(1).unwrap_or_default();
        self.open = self.parts.iter().find(|part| part.name == asked);
        let Some(part) = self.open else {
            return false;
        };
        if part.members && !is_member(cx) {
            return true;
        }
        let page = self.pages.entry(part.name);
        let page = page.or_insert_with(|| (part.page)(window, cx));
        let mut inner = route.clone();
        inner.path.drain(..2);
        page.go(&inner, window, cx);
        true
    }
    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }
    /// The part that is open. None where the app shows something of its own.
    pub fn view(&self, cx: &App) -> Option<AnyElement> {
        let part = self.open?;
        if part.members && !is_member(cx) {
            return Some(crate::tasks::nobody(cx));
        }
        Some(self.pages.get(part.name)?.view().into_any_element())
    }
    pub fn rows(&self, counts: impl Fn(&str) -> usize, cx: &App) -> Vec<AnyElement> {
        let listed = |part: &&Part| part.listed && (!part.members || is_member(cx));
        let row = |part: &'static Part| {
            let chosen = self.open.is_some_and(|open| open.name == part.name);
            let route = Route::of([self.app, part.name]);
            let title: SharedString = cx.text(part.title);
            side_row(part.name, chosen, cx)
                .child(symbol(part.icon).size(px(18.)))
                .child(div().flex_1().min_w_0().truncate().child(title))
                .children(count(counts(part.name), cx))
                .on_click(move |_, window, cx| open(route.clone(), window, cx))
                .named(format!("part {}", part.name))
                .into_any_element()
        };
        self.parts.iter().filter(listed).map(row).collect()
    }
}
