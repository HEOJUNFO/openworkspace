//! Approvals: what waits for the person's decision and what they asked others for, new requests out of templates, who
//! decides while they are away, and for those who manage them the templates, categories, records and numbers. The
//! page's app is `modules/approvals/client/Approvals.tsx`.

mod about;
mod analytics;
mod answers;
mod categories;
mod chain;
mod chooser;
mod cover;
mod decide;
mod definition;
mod delegate;
mod designer;
mod draft;
mod edit;
mod fields;
mod filter;
mod form;
mod inbox;
mod lines;
mod linked;
mod materials;
mod model;
mod outline;
mod paper;
mod policy;
mod preview;
mod project;
mod request;
mod route;
mod starters;
mod take;
mod templates;
mod tools;
mod way;

use about::About;
use analytics::Analytics;
use categories::Categories;
use chooser::Chooser;
use delegate::Delegations;
use gpui::{
    AnyView, AppContext, Context, Div, Entity, IntoElement, Render, SharedString, Subscription,
    Window, div, prelude::*, px,
};
use gpui_component::scroll::ScrollableElement;
use inbox::Inbox;
use ows_ui::{
    Entry, Named, Page, Paints, Route, Words, open, page,
    parts::{column, count, side, side_button, side_head, side_row, side_section, symbol},
};
use paper::Paper;
use request::RequestView;
use templates::Templates;

pub fn entry() -> Entry {
    ows_ui::texts::add(
        include_str!("../texts/en.json"),
        include_str!("../texts/zh-CN.json"),
    );
    Entry {
        id: "approvals",
        name: "approvals.name",
        icon: "approval",
        module: "approvals",
        routes: &["approvals"],
        pinned: false,
        admins: false,
        page: page!(Approvals),
    }
}

const VIEWS: [(&str, &str); 5] = [
    ("awaiting_me", "schedule"),
    ("sent", "outbox"),
    ("decided_by_me", "task_alt"),
    ("copied_to_me", "folder_copy"),
    ("all", "checklist"),
];

/// What stands beside the list on the left.
#[derive(Clone, Debug, PartialEq)]
enum Place {
    View(&'static str),
    Records,
    New,
    Templates,
    Delegations,
    Categories,
    Analytics,
}

pub struct Approvals {
    about: Entity<About>,
    inbox: Entity<Inbox>,
    place: Place,
    request: Option<(String, Entity<RequestView>, Subscription)>,
    /// The pane that fills the page, where it is not the list, with what it says.
    pane: Option<(AnyView, Option<Subscription>)>,
    /// The project a new request is for.
    project: Option<String>,
    _heard: [Subscription; 2],
}

impl Page for Approvals {
    fn go(&mut self, route: &Route, window: &mut Window, cx: &mut Context<Self>) {
        match route.part(1) {
            None => {
                self.close_request(cx);
                let place = match self.place {
                    Place::View(view) => Place::View(view),
                    _ => Place::View("awaiting_me"),
                };
                self.show(place, window, cx);
            }
            Some("new") => {
                self.project = route.get("project").map(str::to_owned);
                match route.get("template") {
                    Some(template) => self.begin(template.to_owned(), window, cx),
                    None => self.choose(window, cx),
                }
            }
            Some("templates") => {
                let wanted = route
                    .get("edit")
                    .or(route.get("starter"))
                    .map(str::to_owned);
                let page = cx.new(|cx| Templates::new(wanted, self.about.clone(), window, cx));
                let heard = cx.subscribe_in(
                    &page,
                    window,
                    |_, _, templates::Said::Begin(id), window, cx| {
                        open(inbox::place("new").with("template", id), window, cx);
                    },
                );
                self.put(Place::Templates, page.into(), Some(heard), cx);
            }
            Some("records") => self.show(Place::Records, window, cx),
            Some("delegations") => {
                let page = cx.new(|cx| Delegations::new(self.about.clone(), window, cx));
                self.put(Place::Delegations, page.into(), None, cx);
            }
            Some("categories") => {
                let page = cx.new(|cx| Categories::new(self.about.clone(), cx));
                self.put(Place::Categories, page.into(), None, cx);
            }
            Some("analytics") => {
                let wanted = route.get("report").map(str::to_owned);
                let page = cx.new(|cx| Analytics::new(wanted, self.about.clone(), window, cx));
                let heard = cx.subscribe_in(
                    &page,
                    window,
                    |this, _, asked: &analytics::Requests, window, cx| {
                        this.inbox.update(cx, |inbox, cx| {
                            inbox.show_counted(asked.0.clone(), window, cx)
                        });
                        (this.place, this.pane) = (Place::Records, None);
                        cx.notify();
                    },
                );
                self.put(Place::Analytics, page.into(), Some(heard), cx);
            }
            Some(id) => self.open_request(id.to_owned(), window, cx),
        }
    }
    fn waiting(&self, cx: &gpui::App) -> usize {
        self.about.read(cx).waiting
    }
}

impl Approvals {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let about = cx.new(About::new);
        let inbox = cx.new(|cx| Inbox::new(about.clone(), window, cx));
        let heard = [
            cx.observe(&about, |_, _, cx| cx.notify()),
            cx.subscribe_in(&inbox, window, |this, _, said, window, cx| match said {
                inbox::Said::Open(id) => open(Route::of(["approvals", id]), window, cx),
                inbox::Said::Decided => this.about.update(cx, |about, cx| about.read(cx)),
            }),
        ];
        Self {
            about,
            inbox,
            place: Place::View("awaiting_me"),
            request: None,
            pane: None,
            project: None,
            _heard: heard,
        }
    }

    fn show(&mut self, place: Place, _: &mut Window, cx: &mut Context<Self>) {
        self.pane = None;
        match &place {
            Place::View(view) => self
                .inbox
                .update(cx, |inbox, cx| inbox.show(view, false, cx)),
            Place::Records => self
                .inbox
                .update(cx, |inbox, cx| inbox.show("all", true, cx)),
            _ => {}
        }
        self.place = place;
        cx.notify();
    }

    /// Lays a page over the list.
    fn put(
        &mut self,
        place: Place,
        pane: AnyView,
        heard: Option<Subscription>,
        cx: &mut Context<Self>,
    ) {
        self.close_request(cx);
        (self.place, self.pane) = (place, Some((pane, heard)));
        cx.notify();
    }

    fn open_request(&mut self, id: String, window: &mut Window, cx: &mut Context<Self>) {
        self.pane = None;
        if !matches!(self.place, Place::View(_) | Place::Records) {
            self.place = Place::View("awaiting_me");
        }
        if self
            .request
            .as_ref()
            .is_some_and(|(known, _, _)| *known == id)
        {
            return cx.notify();
        }
        let view = cx.new(|cx| RequestView::new(id.clone(), self.about.clone(), window, cx));
        let heard = cx.subscribe_in(&view, window, |this, _, said, window, cx| match said {
            request::Said::Close => open(Route::of(["approvals"]), window, cx),
            request::Said::Changed => this.renew(cx),
            request::Said::Decided(id, done) => {
                this.offer_next(id, done.clone(), window, cx);
                this.renew(cx);
            }
        });
        self.inbox
            .update(cx, |inbox, cx| inbox.set_open(Some(id.clone()), cx));
        self.request = Some((id, view, heard));
        cx.notify();
    }
    fn close_request(&mut self, cx: &mut Context<Self>) {
        self.request = None;
        self.inbox.update(cx, |inbox, cx| inbox.set_open(None, cx));
    }
    fn renew(&mut self, cx: &mut Context<Self>) {
        self.inbox.update(cx, |inbox, cx| inbox.read(cx));
        self.about.update(cx, |about, cx| about.read(cx));
    }
    /// Says that a decision is made, with a way on to the next request that waits.
    fn offer_next(
        &mut self,
        id: &str,
        done: SharedString,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(next) = self.inbox.read(cx).next_after(id) else {
            return ows_ui::parts::toast(done, window, cx);
        };
        let route = Route::of(["approvals", &next]);
        ows_ui::parts::toast_with(
            format!("{done} {}", cx.text("approvals.next.waits")),
            cx.text("approvals.action.next"),
            move |window, cx| open(route.clone(), window, cx),
            window,
            cx,
        );
    }

    fn choose(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let chooser = cx.new(|cx| Chooser::new(self.about.clone(), window, cx));
        let heard = cx.subscribe_in(&chooser, window, |this, _, said, window, cx| match said {
            chooser::Said::Chosen(template) => this.write((**template).clone(), window, cx),
            chooser::Said::Templates => open(inbox::place("templates"), window, cx),
        });
        self.put(Place::New, chooser.into(), Some(heard), cx);
    }
    /// Begins a request of a template a link names, once the templates are read.
    fn begin(&mut self, template: String, window: &mut Window, cx: &mut Context<Self>) {
        let known = self
            .about
            .read(cx)
            .published()
            .into_iter()
            .find(|one| one.id == template);
        match known {
            Some(template) => self.write(template, window, cx),
            None => self.choose(window, cx),
        }
    }
    fn write(&mut self, template: model::Template, window: &mut Window, cx: &mut Context<Self>) {
        let (about, project) = (self.about.clone(), self.project.clone());
        let paper = cx.new(|cx| match project {
            Some(project) => Paper::of_project(template, project, about, window, cx),
            None => Paper::new(template, about, window, cx),
        });
        let heard = cx.subscribe_in(&paper, window, |this, _, said, window, cx| match said {
            paper::Said::Sent(request) => {
                this.show(Place::View("sent"), window, cx);
                this.renew(cx);
                open(Route::of(["approvals", &request.id]), window, cx);
            }
            paper::Said::Left => this.choose(window, cx),
        });
        self.put(Place::New, paper.into(), Some(heard), cx);
    }

    fn draw_side(&self, cx: &mut Context<Self>) -> Div {
        let about = self.about.read(cx);
        let (waiting, order, analyze, manages) = (
            about.waiting,
            about.can_order(),
            about.can_analyze(),
            about.manages(cx),
        );
        let line = |id: &'static str,
                    icon: &'static str,
                    label: &str,
                    place: Place,
                    badge: usize,
                    cx: &mut Context<Self>| {
            let open_now = self.place == place;
            side_row(id, open_now, cx)
                .child(symbol(icon).size(px(18.)))
                .child(div().flex_1().truncate().child(cx.text(label)))
                .children(count(badge, cx))
                .on_click(cx.listener(move |this, _, window, cx| this.go_to(&place, window, cx)))
                .named(id)
        };
        let views = VIEWS.map(|(view, icon)| {
            let badge = if view == "awaiting_me" { waiting } else { 0 };
            line(
                view,
                icon,
                &format!("approvals.view.{view}"),
                Place::View(view),
                badge,
                cx,
            )
        });
        let away = line(
            "delegations",
            "event_busy",
            "approvals.nav.delegations",
            Place::Delegations,
            0,
            cx,
        );
        let templates = line(
            "templates",
            "edit_document",
            "approvals.nav.templates",
            Place::Templates,
            0,
            cx,
        );
        let categories = order.then(|| {
            line(
                "categories",
                "label",
                "approvals.categories",
                Place::Categories,
                0,
                cx,
            )
        });
        let records = (manages || analyze).then(|| {
            line(
                "records",
                "inventory_2",
                "approvals.records",
                Place::Records,
                0,
                cx,
            )
        });
        let analytics = analyze.then(|| {
            line(
                "analytics",
                "bar_chart",
                "approvals.analytics",
                Place::Analytics,
                0,
                cx,
            )
        });
        let new = side_button(
            "new-request",
            "add",
            cx.text("approvals.nav.newRequest"),
            cx,
        )
        .on_click(cx.listener(|_, _, window, cx| open(inbox::place("new"), window, cx)))
        .named("new-request");
        side(cx)
            .child(side_head(cx.text("approvals.name"), new))
            .child(
                div().flex_1().min_h_0().child(
                    column()
                        .size_full()
                        .overflow_y_scrollbar()
                        .pb(px(12.))
                        .children(views)
                        .child(away)
                        .child(side_section(cx.text("approvals.manage")))
                        .child(templates)
                        .children(categories)
                        .children(records)
                        .children(analytics),
                ),
            )
    }
    fn go_to(&mut self, place: &Place, window: &mut Window, cx: &mut Context<Self>) {
        match place {
            Place::View(view) => {
                self.place = Place::View(view);
                open(Route::of(["approvals"]), window, cx);
            }
            Place::Records => open(inbox::place("records"), window, cx),
            Place::New => open(inbox::place("new"), window, cx),
            Place::Templates => open(inbox::place("templates"), window, cx),
            Place::Delegations => open(inbox::place("delegations"), window, cx),
            Place::Categories => open(inbox::place("categories"), window, cx),
            Place::Analytics => open(inbox::place("analytics"), window, cx),
        }
    }
}

impl Render for Approvals {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let main = div()
            .flex_1()
            .min_w_0()
            .h_full()
            .bg(paint.surface)
            .text_color(paint.on_surface);
        let main = match (&self.pane, &self.request) {
            (Some((pane, _)), _) => main.child(pane.clone()),
            (None, Some((_, request, _))) => main.child(
                div()
                    .flex()
                    .size_full()
                    .child(
                        div()
                            .w(px(330.))
                            .flex_none()
                            .h_full()
                            .border_r_1()
                            .border_color(paint.outline_variant)
                            .child(self.inbox.clone()),
                    )
                    .child(div().flex_1().min_w_0().h_full().child(request.clone())),
            ),
            (None, None) => main.child(self.inbox.clone()),
        };
        div()
            .flex()
            .size_full()
            .child(self.draw_side(cx))
            .child(main)
    }
}

#[cfg(test)]
mod tests {
    /// Every text the code names is there, in both languages.
    #[test]
    fn texts_are_complete() {
        ows_ui::texts::check(
            include_str!("../texts/en.json"),
            include_str!("../texts/zh-CN.json"),
            &[
                include_str!("about.rs"),
                include_str!("analytics.rs"),
                include_str!("analytics/draw.rs"),
                include_str!("answers.rs"),
                include_str!("categories.rs"),
                include_str!("chain.rs"),
                include_str!("chooser.rs"),
                include_str!("cover.rs"),
                include_str!("decide.rs"),
                include_str!("definition.rs"),
                include_str!("delegate.rs"),
                include_str!("filter.rs"),
                include_str!("form.rs"),
                include_str!("form/draw.rs"),
                include_str!("inbox.rs"),
                include_str!("inbox/draw.rs"),
                include_str!("lib.rs"),
                include_str!("lines.rs"),
                include_str!("linked.rs"),
                include_str!("materials.rs"),
                include_str!("paper.rs"),
                include_str!("paper/draw.rs"),
                include_str!("preview.rs"),
                include_str!("project.rs"),
                include_str!("request.rs"),
                include_str!("request/asks.rs"),
                include_str!("request/draw.rs"),
                include_str!("tools.rs"),
                include_str!("take.rs"),
                include_str!("templates.rs"),
                include_str!("route.rs"),
                include_str!("route/parts.rs"),
                include_str!("route/node.rs"),
                include_str!("policy.rs"),
                include_str!("outline.rs"),
                include_str!("fields.rs"),
                include_str!("designer.rs"),
                include_str!("designer/draw.rs"),
                include_str!("designer/controls.rs"),
                include_str!("designer/begin.rs"),
            ],
            &["approvals."],
        );
    }

    /// The texts whose ids are put together from what the server names.
    #[test]
    fn built_ids_have_texts() {
        let texts: serde_json::Value =
            serde_json::from_str(include_str!("../texts/en.json")).unwrap();
        for (part, ids) in [
            ("subject", crate::filter::KINDS.as_slice()),
            ("status", &crate::filter::STATES),
            ("fieldType", &crate::fields::TYPES),
            ("target", &crate::route::TARGETS),
        ] {
            for id in ids {
                let id = format!("approvals.{part}.{id}");
                assert!(texts[&id].is_string(), "{id}");
            }
        }
    }
}
