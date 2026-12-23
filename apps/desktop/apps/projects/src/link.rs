//! The dialog that links something of the workspace to the project: a chat, a task, an event, a flow, another project.

use std::sync::Arc;

use gpui::{
    AnyElement, App, AppContext, Context, Entity, FontWeight, IntoElement, Render, SharedString,
    Subscription, Window, div, prelude::*, px,
};
use gpui_component::{
    Sizable, WindowExt,
    button::Button,
    input::{Input, InputEvent, InputState},
};
use ows_api::projects::project_get::Project;
use ows_ui::{
    Calls, Loaded, Named, Paints, When, Words,
    parts::{Ask, Pressed, column, empty, failed, quiet, row, symbol, waiting_rows},
    people::person,
};

use crate::{
    goal::{Goal, zone},
    sources::{self, Item, Kind},
};

pub struct Offers {
    goal: Entity<Goal>,
    of: Arc<Project>,
    kind: Kind,
    /// Which four months of events are offered.
    offset: i64,
    items: Loaded<Vec<Item>>,
    chosen: Option<String>,
    find: Entity<InputState>,
    turn: usize,
    _heard: Subscription,
}

pub fn open(goal: &Entity<Goal>, kind: Kind, window: &mut Window, cx: &mut App) {
    let Some(of) = goal.read(cx).ready() else {
        return;
    };
    let offers = cx.new(|cx| Offers::new(goal.clone(), of, kind, window, cx));
    let shown = offers.clone();
    let title = match kind {
        Kind::Request => cx.text("projects.approval.link"),
        _ => cx.text(&format!("projects.panel.add.{}", kind.id())),
    };
    Ask::new(title, cx.text("projects.links.confirm"))
        .width(620.)
        .open(
            move |_, _| shown.clone().into_any_element(),
            move |window, cx| offers.update(cx, |offers, cx| offers.link(window, cx)),
            window,
            cx,
        );
}

/// What kind of thing it is, how it stands and when it is, in one line.
pub fn details(item: &Item, cx: &App) -> String {
    if item.kind == Kind::Request {
        let state = cx.text(&format!("projects.approval.state.{}", item.status));
        let at = item.start.map(|at| format!(" \u{b7} {}", cx.long(at)));
        return format!("{state}{}", at.unwrap_or_default());
    }
    let mut parts = vec![
        cx.text(&format!("projects.panel.kind.{}", item.kind.id()))
            .to_string(),
    ];
    if !item.status.is_empty() {
        parts.push(
            cx.text(&format!("projects.panel.status.{}", item.status))
                .to_string(),
        );
    }
    match (item.start, item.end) {
        (Some(start), _) if item.all_day => parts.push(cx.clock().date(start)),
        (Some(start), Some(end)) => parts.push(cx.clock().span(start, end)),
        (Some(start), None) => parts.push(cx.long(start).to_string()),
        _ => {}
    }
    parts.join(" \u{b7} ")
}

impl Offers {
    fn new(
        goal: Entity<Goal>,
        of: Arc<Project>,
        kind: Kind,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let hint = cx.text("projects.panel.search");
        let find = cx.new(|cx| InputState::new(window, cx).placeholder(hint));
        find.update(cx, |find, cx| find.focus(window, cx));
        let heard = cx.subscribe(&find, |_, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        });
        let mut offers = Self {
            goal,
            of,
            kind,
            offset: 0,
            items: Loaded::Waiting,
            chosen: None,
            find,
            turn: 0,
            _heard: heard,
        };
        offers.read(cx);
        offers
    }
    fn during(&self, cx: &App) -> (i64, i64) {
        sources::window(cx.clock().now().date(), &zone(cx), self.offset)
    }
    fn read(&mut self, cx: &mut Context<Self>) {
        self.turn += 1;
        self.items = Loaded::Waiting;
        let (turn, kind, of) = (self.turn, self.kind, self.of.clone());
        let (zone, during) = (zone(cx), self.during(cx));
        cx.work(
            move |api| sources::offered(&api, kind, &of, &zone, during),
            move |this, answer, _| {
                if this.turn == turn {
                    this.items.take(answer);
                }
            },
        );
        cx.notify();
    }
    fn turn_to(&mut self, by: i64, cx: &mut Context<Self>) {
        self.offset += by;
        self.read(cx);
    }
    fn link(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(id) = self.chosen.clone() else {
            return false;
        };
        let (kind, role) = self.kind.resource();
        self.goal.update(cx, |goal, cx| {
            goal.link(kind, role, &id, window, cx, |_, window, cx| {
                window.close_dialog(cx)
            });
        });
        false
    }
    fn draw_item(&self, item: &Item, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let on = self.chosen.as_ref() == Some(&item.id);
        let id = item.id.clone();
        let title = if item.title.is_empty() && item.kind != Kind::Request {
            cx.text(&format!("projects.panel.kind.{}", item.kind.id()))
        } else {
            item.title.clone().into()
        };
        let summary = item
            .project
            .as_ref()
            .and_then(|project| project.summary.clone());
        let summary = summary.map(|summary| summary.replace('\n', " "));
        row()
            .id(SharedString::from(format!("offer {id}")))
            .relative()
            .flex_none()
            .min_h(px(46.))
            .gap(px(12.))
            .px(px(10.))
            .py(px(6.))
            .rounded(px(8.))
            .pressed(paint.focus_ring)
            .when(on, |line| {
                line.bg(paint.primary_container)
                    .text_color(paint.on_primary_container)
            })
            .when(!on, |line| {
                line.hover(|line| line.bg(paint.surface_container))
            })
            .on_click(cx.listener(move |this, _, _, cx| {
                this.chosen = Some(id.clone());
                cx.notify();
            }))
            .child(symbol(item.kind.icon()).size(px(18.)))
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .truncate()
                            .font_weight(FontWeight::MEDIUM)
                            .child(title.clone()),
                    )
                    .child(
                        div()
                            .truncate()
                            .text_size(px(12.))
                            .child(summary.unwrap_or_else(|| details(item, cx))),
                    ),
            )
            .children(item.owner.as_ref().map(|owner| {
                person(
                    &owner.id,
                    owner.name.clone(),
                    owner.picture.clone(),
                    22.,
                    cx,
                )
            }))
            .children(on.then(|| symbol("check").size(px(18.))))
            .named(format!("offer {title}"))
            .into_any_element()
    }
}
impl Render for Offers {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let wanted = self.find.read(cx).value().trim().to_lowercase();
        let body = match &self.items {
            Loaded::Waiting => waiting_rows(4).into_any_element(),
            Loaded::Failed(error) => {
                failed(error, cx.listener(|this, _, _, cx| this.read(cx)), cx).into_any_element()
            }
            Loaded::Ready(items) => {
                let found = items
                    .iter()
                    .filter(|item| item.title.to_lowercase().contains(&wanted))
                    .take(200)
                    .cloned()
                    .collect::<Vec<_>>();
                if found.is_empty() {
                    let words = cx.text("projects.panel.noResults");
                    empty(self.kind.icon(), words, None, cx).into_any_element()
                } else {
                    column()
                        .id("offers")
                        .max_h(px(360.))
                        .overflow_y_scroll()
                        .gap(px(2.))
                        .children(
                            found
                                .iter()
                                .map(|item| self.draw_item(item, cx))
                                .collect::<Vec<_>>(),
                        )
                        .into_any_element()
                }
            }
        };
        let months = (self.kind == Kind::Event).then(|| {
            let (from, to) = self.during(cx);
            let words = cx.text_with(
                "projects.panel.range",
                &[
                    ("from", cx.clock().date(from).into()),
                    ("to", cx.clock().date(to - 1).into()),
                ],
            );
            let turn = |id: &'static str, label: &str, by: i64, cx: &mut Context<Self>| {
                Button::new(id)
                    .outline()
                    .small()
                    .label(cx.text(label))
                    .on_click(cx.listener(move |this, _, _, cx| this.turn_to(by, cx)))
                    .named(id)
            };
            row()
                .justify_between()
                .child(turn("months-before", "projects.panel.previous", -1, cx))
                .child(quiet(words, cx))
                .child(turn("months-after", "projects.panel.next", 1, cx))
        });
        let lead = match self.kind {
            Kind::Event => "projects.scope.eventHelp",
            Kind::Calendar => "projects.scope.calendarHelp",
            _ => "projects.panel.permission",
        };
        column()
            .gap(px(12.))
            .child(quiet(cx.text(lead), cx))
            .children(months)
            .child(
                div()
                    .relative()
                    .child(Input::new(&self.find))
                    .named("find-offer"),
            )
            .child(body)
    }
}
