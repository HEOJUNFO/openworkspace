//! The page of who acts for the person: what each may do, what each did, and the agents they look after for the
//! organization. What waits for a decision and connecting another are places of their own.

use crate::{access::Access, activity::Activity, shared::Shared};
use gpui::{
    AnyElement, AppContext, Context, Entity, IntoElement, ParentElement, Render, SharedString,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use ows_ui::{
    Named, Page, Route, Words, Workspace,
    board::Board,
    open,
    parts::{side, side_head, side_row, side_section, symbol},
};

pub struct Agents {
    open: Open,
    access: Option<Entity<Board<Access>>>,
    activity: Option<Entity<Board<Activity>>>,
    shared: Option<Entity<Board<Shared>>>,
}

#[derive(Clone, Copy, PartialEq)]
enum Open {
    Access,
    Activity,
    Shared,
}

/// Guests look after no agent of the organization, and have none of their own.
fn is_member(cx: &gpui::App) -> bool {
    let workspace = Workspace::of(cx).me.workspace.as_ref();
    workspace.is_some_and(|workspace| workspace.role != "guest")
}

impl Agents {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            open: Open::Access,
            access: None,
            activity: None,
            shared: None,
        }
    }

    fn row(
        &self,
        name: &'static str,
        icon: &str,
        title: SharedString,
        to: Route,
        chosen: bool,
        cx: &Context<Self>,
    ) -> AnyElement {
        side_row(name, chosen, cx)
            .child(symbol(icon).size(px(18.)))
            .child(div().flex_1().min_w_0().truncate().child(title))
            .on_click(move |_, window, cx| open(to.clone(), window, cx))
            .named(format!("part {name}"))
            .into_any_element()
    }
}

impl Page for Agents {
    fn go(&mut self, route: &Route, window: &mut Window, cx: &mut Context<Self>) {
        let chosen = route.part(2).map(str::to_owned);
        match route.part(1) {
            Some("activity") => {
                self.open = Open::Activity;
                let board = self.activity.get_or_insert_with(|| {
                    cx.new(|cx| Board::new(window, cx, |_, _| Activity::default()))
                });
                board.update(cx, |board, cx| {
                    if board.sheet.of(chosen) {
                        board.again(cx);
                    }
                });
            }
            Some("shared") if is_member(cx) => {
                self.open = Open::Shared;
                let board = self
                    .shared
                    .get_or_insert_with(|| cx.new(|cx| Board::new(window, cx, |_, _| Shared)));
                if let Some(id) = chosen {
                    board.update(cx, |board, cx| Shared::show(board, id, window, cx));
                }
            }
            // The page lists what waits for a decision here where there is no assistant. The client has one place.
            Some("pending") => {
                window.defer(cx, |window, cx| {
                    open(Route::of(["copilot", "approvals"]), window, cx);
                });
            }
            _ => {
                self.open = Open::Access;
                self.access
                    .get_or_insert_with(|| cx.new(|cx| Board::new(window, cx, |_, _| Access)));
            }
        }
        cx.notify();
    }
}

impl Render for Agents {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = match self.open {
            Open::Access => self.access.clone().map(IntoElement::into_any_element),
            Open::Activity => self.activity.clone().map(IntoElement::into_any_element),
            Open::Shared => self.shared.clone().map(IntoElement::into_any_element),
        };
        let mut rows = vec![
            self.row(
                "access",
                "verified_user",
                cx.text("agents.title"),
                Route::of(["agents"]),
                self.open == Open::Access,
                cx,
            ),
            self.row(
                "activity",
                "history",
                cx.text("agents.tab.activity"),
                Route::of(["agents", "activity"]),
                self.open == Open::Activity,
                cx,
            ),
            self.row(
                "pending",
                "fact_check",
                cx.text("agents.tab.pending"),
                Route::of(["copilot", "approvals"]),
                false,
                cx,
            ),
        ];
        if is_member(cx) {
            rows.push(self.row(
                "shared",
                "group",
                cx.text("agents.shared.title"),
                Route::of(["agents", "shared"]),
                self.open == Open::Shared,
                cx,
            ));
        }
        let more = [
            self.row(
                "connect",
                "link",
                cx.text("agents.connect.title"),
                Route::of(["connect"]),
                false,
                cx,
            ),
            self.row(
                "learning",
                "school",
                cx.text("agents.own.learning"),
                Route::of(["my-learning"]),
                false,
                cx,
            ),
        ];
        div()
            .size_full()
            .flex()
            .child(
                side(cx)
                    .child(side_head(cx.text("agents.own.name"), div()))
                    .children(rows)
                    .child(side_section(cx.text("agents.own.more")))
                    .children(more),
            )
            .child(div().flex_1().min_w_0().h_full().children(view))
    }
}
