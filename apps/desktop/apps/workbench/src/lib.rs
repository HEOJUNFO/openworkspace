//! Workbench: what a person did, what waits for them and what comes next, out of every app they have; and the things
//! they answer for. The page's app is `modules/workbench/client/Workbench.tsx`.

mod activity;
mod data;
mod duties;
mod file;
mod head;
mod held;
mod history;
mod inbox;
mod metrics;
mod overview;
mod period;
mod piles;
mod projects;
mod report;
mod rows;
mod search;
mod shelf;
mod tasks;
mod week;

use duties::Duties;
use gpui::{AppContext, Context, Entity, IntoElement, Render, Window, div, prelude::*};
use overview::Overview;
use ows_ui::{Entry, Named, Page, Paints, Route, page};

pub fn entry() -> Entry {
    ows_ui::texts::add(
        include_str!("../texts/en.json"),
        include_str!("../texts/zh-CN.json"),
    );
    Entry {
        id: "workbench",
        name: "workbench.title",
        icon: "dashboard",
        module: "workbench",
        routes: &["workbench"],
        pinned: true,
        admins: false,
        page: page!(Workbench),
    }
}

/// The two pages of the app. Each is made when it is first opened, and kept.
pub struct Workbench {
    overview: Option<Entity<Overview>>,
    duties: Option<Entity<Duties>>,
    /// Whether the things the person answers for are open.
    managing: bool,
}

impl Workbench {
    fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            overview: None,
            duties: None,
            managing: false,
        }
    }
}

impl Page for Workbench {
    fn go(&mut self, route: &Route, window: &mut Window, cx: &mut Context<Self>) {
        self.managing = route.get("view") == Some("management");
        if self.managing {
            let duties = self
                .duties
                .get_or_insert_with(|| cx.new(|cx| Duties::new(window, cx)));
            duties.update(cx, |duties, cx| duties.enter(window, cx));
        } else {
            let overview = self
                .overview
                .get_or_insert_with(|| cx.new(|cx| Overview::new(window, cx)));
            overview.update(cx, |overview, cx| overview.enter(window, cx));
        }
        cx.notify();
    }
}

impl Render for Workbench {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .relative()
            .size_full()
            .bg(cx.paint().surface)
            .text_color(cx.paint().on_surface)
            .map(|page| match (&self.duties, &self.overview) {
                (Some(duties), _) if self.managing => page.child(duties.clone()),
                (_, Some(overview)) => page.child(overview.clone()),
                _ => page,
            })
            .named("workbench")
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_text_is_there_in_both_languages() {
        ows_ui::texts::check(
            include_str!("../texts/en.json"),
            include_str!("../texts/zh-CN.json"),
            &[
                include_str!("activity.rs"),
                include_str!("duties.rs"),
                include_str!("head.rs"),
                include_str!("held.rs"),
                include_str!("history.rs"),
                include_str!("inbox.rs"),
                include_str!("lib.rs"),
                include_str!("metrics.rs"),
                include_str!("overview.rs"),
                include_str!("period.rs"),
                include_str!("piles.rs"),
                include_str!("projects.rs"),
                include_str!("report.rs"),
                include_str!("search.rs"),
                include_str!("shelf.rs"),
                include_str!("tasks.rs"),
                include_str!("week.rs"),
            ],
            &["workbench."],
        );
    }
}
