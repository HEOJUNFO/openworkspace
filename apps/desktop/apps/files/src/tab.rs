//! One file that is open.

use crate::Files;
use gpui::{AppContext, Context, Entity, SharedString, Subscription, Window};
use ows_ui::Route;
use ows_web::{Happened, WebPage};

pub struct Tab {
    pub id: String,
    /// Where in the file it stands: at a comment, or on a slide.
    pub route: Route,
    /// Empty until the server or the page says it.
    pub name: SharedString,
    pub kind: SharedString,
    /// None until the file is known, and while it is put away.
    pub page: Option<Entity<WebPage>>,
    pub looked: usize,
    heard: Option<Subscription>,
}

impl Tab {
    pub fn new(id: String, route: Route) -> Self {
        Self {
            id,
            route,
            name: SharedString::default(),
            kind: SharedString::default(),
            page: None,
            looked: 0,
            heard: None,
        }
    }

    pub fn go(&mut self, route: Route, window: &mut Window, cx: &mut Context<Files>) {
        // A link to the file and nothing in it leaves the person where they are.
        if route.query.is_empty() && route.path.len() == 2 {
            return;
        }
        self.route = route.clone();
        if let Some(page) = &self.page {
            page.update(cx, |page, cx| page.go(route, window, cx));
        }
    }

    pub fn wake(&mut self, frames: Vec<String>, window: &mut Window, cx: &mut Context<Files>) {
        let place = format!("file/{}", self.id);
        let route = self.route.clone();
        let page = cx.new(|cx| WebPage::framing(&[&place], route, frames, window, cx));
        let id = self.id.clone();
        self.heard = Some(
            cx.subscribe(&page, move |this, _, happened, cx| match happened {
                Happened::Titled(_) => this.name_again(&id, cx),
                Happened::Moved(route) => {
                    if let Some(tab) = this.tab_mut(&id) {
                        tab.route = route.clone();
                    }
                }
            }),
        );
        self.page = Some(page);
    }

    pub fn sleep(&mut self) {
        self.page = None;
        self.heard = None;
    }

    pub fn icon(&self) -> &'static str {
        match self.kind.as_str() {
            "doc" => "description",
            "smartdoc" => "article",
            "sheet" => "table_chart",
            "slide" => "slideshow",
            "base" => "dataset",
            "board" => "draw",
            "pdf" => "picture_as_pdf",
            "site" => "web",
            "form" => "list_alt",
            _ => "draft",
        }
    }
}
