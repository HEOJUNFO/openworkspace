//! Projects: what a team works towards, with the people, files, tasks, meetings, chats and approvals that belong to it,
//! each in its own app and all of them here at a glance. The page's app is `modules/projects/client/Projects.tsx`.

mod actions;
mod approvals;
mod axis;
mod bits;
mod brief;
mod checks;
mod communication;
mod dashboard;
mod extras;
mod facts;
mod files;
mod form;
mod gantt;
mod goal;
mod graph;
mod groups;
mod history;
mod link;
mod links;
mod list;
mod map;
mod materials;
mod month;
mod overview;
mod pick_task;
mod plan;
mod policies;
mod progress;
mod reference;
mod relations;
mod reminders;
mod report;
mod review;
mod rooms;
mod share;
mod sources;
mod span;
mod talk;
mod task;
mod team;

use dashboard::Dashboard;
use gpui::{
    AppContext, Context, Div, Entity, IntoElement, Render, Subscription, Window, div, prelude::*,
    px,
};
use gpui_component::scroll::ScrollableElement;
use list::List;
use ows_api::Value;
use ows_ui::{
    Calls, Entry, Named, Page, Paints, Route, Words, open, page,
    parts::{column, side, side_button, side_head, side_row, symbol},
};
use policies::Policies;

pub fn entry() -> Entry {
    ows_ui::texts::add(
        include_str!("../texts/en.json"),
        include_str!("../texts/zh-CN.json"),
    );
    Entry {
        id: "projects",
        name: "projects.nav.goals",
        icon: "folder_special",
        module: "projects",
        routes: &["projects"],
        pinned: false,
        admins: false,
        page: page!(Projects),
    }
}

/// Whose projects the list shows, and those that are over.
const SCOPES: [(&str, &str); 5] = [
    ("all", "folder_open"),
    ("mine", "person"),
    ("team", "group"),
    ("shared", "folder_shared"),
    ("archived", "archive"),
];

enum Shown {
    List,
    Policies(Entity<Policies>),
    Project {
        page: Entity<Dashboard>,
        _heard: [Subscription; 2],
    },
}
pub struct Projects {
    list: Entity<List>,
    shown: Shown,
    /// Whether the organization keeps its policies here.
    policies: bool,
    _heard: [Subscription; 2],
}

impl Page for Projects {
    fn go(&mut self, route: &Route, window: &mut Window, cx: &mut Context<Self>) {
        match (route.part(1), route.part(2)) {
            (Some("p"), Some(id)) => {
                let known = match &self.shown {
                    Shown::Project { page: project, .. } if project.read(cx).id(cx) == id => {
                        Some(project.clone())
                    }
                    _ => None,
                };
                let project = known.unwrap_or_else(|| {
                    let project = cx.new(|cx| Dashboard::new(id.to_owned(), window, cx));
                    let heard = [
                        cx.subscribe(&project, |this, _, _: &dashboard::Changed, cx| {
                            this.list.update(cx, |list, cx| list.read(cx));
                        }),
                        cx.observe(&project, |_, _, cx| cx.notify()),
                    ];
                    self.shown = Shown::Project {
                        page: project.clone(),
                        _heard: heard,
                    };
                    project
                });
                project.update(cx, |project, cx| project.go(route, window, cx));
            }
            (Some("policies"), _) => {
                let wanted = route.get("policy").map(str::to_owned);
                match (&self.shown, &wanted) {
                    (Shown::Policies(page), Some(wanted)) => {
                        page.update(cx, |page, cx| page.want(wanted, cx));
                    }
                    (Shown::Policies(_), None) => {}
                    _ => {
                        let page = cx.new(|cx| Policies::new(wanted, window, cx));
                        self.shown = Shown::Policies(page);
                    }
                }
            }
            _ => {
                self.shown = Shown::List;
                if let Some(scope) = route.get("scope")
                    && let Some((scope, _)) = SCOPES.iter().find(|(one, _)| *one == scope)
                {
                    self.list.update(cx, |list, cx| list.show(scope, cx));
                }
                if route.get("create") == Some("project") {
                    self.begin(window, cx);
                }
            }
        }
        cx.notify();
    }
}

impl Projects {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let list = cx.new(|cx| List::new(window, cx));
        let heard = [
            cx.observe(&list, |_, _, cx| cx.notify()),
            cx.subscribe_in(&list, window, |this, _, said, window, cx| match said {
                list::Said::Open(id) => open(Route::of(["projects", "p", id]), window, cx),
                list::Said::New => this.begin(window, cx),
            }),
        ];
        cx.work(
            |api| api.get::<Value>("/workspace-api/session"),
            |this: &mut Self, answer, cx| {
                let session = answer.unwrap_or_default();
                let on = session["enabledSuites"].as_array().into_iter().flatten();
                this.policies = on.into_iter().any(|suite| suite == "policies");
                cx.notify();
            },
        );
        Self {
            list,
            shown: Shown::List,
            policies: false,
            _heard: heard,
        }
    }
    fn begin(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let list = self.list.clone();
        form::edit(
            None,
            move |_, cx| list.update(cx, |list, cx| list.read(cx)),
            window,
            cx,
        );
    }

    fn draw_side(&self, cx: &mut Context<Self>) -> Div {
        let (scope, begins) = (self.list.read(cx).scope, self.list.read(cx).begins);
        let scopes = SCOPES.map(|(id, icon)| {
            let here = !matches!(self.shown, Shown::Policies(_)) && scope == id;
            let label = if id == "archived" {
                cx.text("projects.archived")
            } else {
                cx.text(&format!("projects.filter.{id}"))
            };
            side_row(id, here, cx)
                .child(symbol(icon).size(px(18.)))
                .child(div().flex_1().truncate().child(label))
                .on_click(move |_, window, cx| {
                    open(Route::of(["projects"]).with("scope", id), window, cx);
                })
                .named(format!("scope {id}"))
        });
        let begin = begins.then(|| {
            side_button("new-project", "add", cx.text("projects.create"), cx)
                .on_click(cx.listener(|this, _, window, cx| this.begin(window, cx)))
                .named("new-project")
        });
        let policies = self.policies.then(|| {
            side_row("policies", matches!(self.shown, Shown::Policies(_)), cx)
                .child(symbol("policy").size(px(18.)))
                .child(
                    div()
                        .flex_1()
                        .truncate()
                        .child(cx.text("projects.nav.myPolicies")),
                )
                .on_click(|_, window, cx| open(Route::of(["projects", "policies"]), window, cx))
                .named("my-policies")
        });
        side(cx)
            .child(side_head(
                cx.text("projects.nav.goals"),
                div().children(begin),
            ))
            .child(
                div().flex_1().min_h_0().child(
                    column()
                        .size_full()
                        .overflow_y_scrollbar()
                        .pb(px(12.))
                        .children(scopes)
                        .children(policies.map(|line| div().pt(px(12.)).child(line))),
                ),
            )
    }
}
impl Render for Projects {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let main = match &self.shown {
            Shown::List => self.list.clone().into_any_element(),
            Shown::Policies(page) => page.clone().into_any_element(),
            Shown::Project { page, .. } => page.clone().into_any_element(),
        };
        let wide = match &self.shown {
            Shown::Project { page, .. } => page.read(cx).wide(cx),
            _ => false,
        };
        div()
            .flex()
            .size_full()
            .bg(paint.surface)
            .text_color(paint.on_surface)
            .children((!wide).then(|| self.draw_side(cx)))
            .child(div().flex_1().min_w_0().h_full().child(main))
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
                include_str!("actions.rs"),
                include_str!("approvals.rs"),
                include_str!("axis.rs"),
                include_str!("bits.rs"),
                include_str!("brief.rs"),
                include_str!("checks.rs"),
                include_str!("communication.rs"),
                include_str!("dashboard.rs"),
                include_str!("extras.rs"),
                include_str!("facts.rs"),
                include_str!("files.rs"),
                include_str!("form.rs"),
                include_str!("gantt.rs"),
                include_str!("gantt/draw.rs"),
                include_str!("gantt/head.rs"),
                include_str!("goal.rs"),
                include_str!("graph.rs"),
                include_str!("graph/tools.rs"),
                include_str!("graph/side.rs"),
                include_str!("groups.rs"),
                include_str!("history.rs"),
                include_str!("link.rs"),
                include_str!("links.rs"),
                include_str!("list.rs"),
                include_str!("map.rs"),
                include_str!("materials.rs"),
                include_str!("month.rs"),
                include_str!("overview.rs"),
                include_str!("pick_task.rs"),
                include_str!("plan.rs"),
                include_str!("policies.rs"),
                include_str!("progress.rs"),
                include_str!("reference.rs"),
                include_str!("relations.rs"),
                include_str!("reminders.rs"),
                include_str!("report.rs"),
                include_str!("review.rs"),
                include_str!("rooms.rs"),
                include_str!("share.rs"),
                include_str!("sources.rs"),
                include_str!("sources/offered.rs"),
                include_str!("span.rs"),
                include_str!("talk.rs"),
                include_str!("task.rs"),
                include_str!("task/timing.rs"),
                include_str!("team.rs"),
                include_str!("team/joining.rs"),
                include_str!("lib.rs"),
            ],
            &["projects."],
        );
    }

    /// The texts whose ids are put together from what stands in a project.
    #[test]
    fn built_ids_have_texts() {
        use crate::{dashboard, sources::Kind};
        let texts: serde_json::Value =
            serde_json::from_str(include_str!("../texts/en.json")).unwrap();
        let sections = dashboard::SECTIONS.iter().chain(&dashboard::MORE);
        let sections = sections.map(|id| format!("projects.nav.{id}"));
        let kinds = Kind::ALL.map(|kind| format!("projects.panel.kind.{}", kind.id()));
        for id in sections.chain(kinds) {
            assert!(texts[&id].is_string(), "{id}");
        }
    }
}
