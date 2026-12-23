//! The page: the views of the groups on the left, and the list or the group that is open.

use crate::{
    create,
    group::Detail,
    list::{List, Stars},
    shared::*,
};
use ows_api::organization::{GroupCreation, GroupCreationInput};
use ows_ui::{Page, workspace::Opened};

const VIEWS: [(&str, &str); 5] = [
    ("my_groups", "group"),
    ("recent", "schedule"),
    ("all", "domain"),
    ("favorite", "folder"),
    ("stars", "star"),
];

pub struct Groups {
    view: String,
    /// What is open: a view's list, or a group, by its name or id.
    current: Option<(String, Box<dyn Opened>)>,
    /// Where in it.
    inside: Route,
    creates: bool,
}

impl Groups {
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = GroupCreationInput {};
        cx.call::<GroupCreation>(input, |this, answer, _| {
            this.creates = answer.is_ok_and(|answer| answer.allowed);
        });
        Self {
            view: "my_groups".into(),
            current: None,
            inside: Route::default(),
            creates: false,
        }
    }

    fn draw_side(&self, on_list: bool, cx: &mut Context<Self>) -> AnyElement {
        let create = self.creates.then(|| {
            icon_button("create", "add", cx.text("groups.create"))
                .on_click(|_, window, cx| create::ask(window, cx))
                .named("create")
        });
        let rows = VIEWS.map(|(view, icon)| {
            let is_open = on_list && self.view == view;
            side_row(view, is_open, cx)
                .child(symbol(icon).size(px(18.)))
                .child(cx.text(&format!("groups.app.filter.{view}")))
                .on_click(move |_, window, cx| {
                    open(Route::of(["groups"]).with("view", view), window, cx);
                })
                .named(format!("view {view}"))
        });
        let create = create.map(IntoElement::into_any_element);
        side(cx)
            .child(side_head(
                cx.text("groups.app.title"),
                row().children(create),
            ))
            .child(column().px(px(8.)).children(rows))
            .into_any_element()
    }
}

impl Page for Groups {
    fn go(&mut self, route: &Route, window: &mut Window, cx: &mut Context<Self>) {
        if route.get("create").is_some() {
            create::ask(window, cx);
        }
        let id = route.part(1).map(str::to_owned);
        if id.is_none() {
            let asked = route.get("view").map(str::to_owned);
            let browsing = route.get("browse").map(|_| "all".to_owned());
            let known = |view: &String| VIEWS.iter().any(|(known, _)| known == view);
            if let Some(view) = asked.or(browsing).filter(known) {
                self.view = view;
            }
        }
        let name = id.clone().unwrap_or_else(|| format!("view {}", self.view));
        if self.current.as_ref().is_none_or(|(open, _)| *open != name) {
            let view = self.view.clone();
            let page: Box<dyn Opened> = match id {
                Some(id) => Box::new(
                    cx.new(|cx| Board::new(window, cx, |window, cx| Detail::new(id, window, cx))),
                ),
                None if view == "stars" => {
                    Box::new(cx.new(|cx| Board::new(window, cx, Stars::new)))
                }
                None => Box::new(
                    cx.new(|cx| Board::new(window, cx, |window, cx| List::new(view, window, cx))),
                ),
            };
            self.current = Some((name, page));
            self.inside = Route::default();
        }
        let inside = Route {
            path: route.path.iter().skip(2).cloned().collect(),
            query: route.query.clone(),
        };
        if let Some((_, page)) = &self.current
            && inside != self.inside
        {
            page.go(&inside, window, cx);
            self.inside = inside;
        }
        cx.notify();
    }
}

impl Render for Groups {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page = self.current.as_ref();
        let on_list = page.is_none_or(|(name, _)| name.starts_with("view "));
        row()
            .items_stretch()
            .size_full()
            .child(self.draw_side(on_list, cx))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .children(page.map(|(_, page)| page.view())),
            )
    }
}
