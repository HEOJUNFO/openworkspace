//! What waits for the person and what they were told, from every app: the list with its details, the requests they
//! decide and those they made, the card that appears by itself, and Do not disturb. The page's are
//! `modules/notifications/client` and the requests of `modules/identity/client`.

mod act;
mod asked;
mod card;
mod detail;
mod inbox;
mod notice;
mod pacing;
mod preview;
mod quiet;
mod request;
mod requests;
mod settings;
mod words;

use gpui::{
    AnyElement, App, Context, Div, Entity, Focusable, IntoElement, Render, Subscription, Window,
    div, prelude::*, px,
};
use gpui_component::scroll::ScrollableElement;
use inbox::{Inbox, STATES};
use ows_ui::{
    Entry, Named, Page, Route, When, Words, Workspace, open, page,
    parts::{column, count, row, side, side_button, side_head, side_row, side_section, symbol},
};
use quiet::Quiet;
use request::One;
use requests::{ROLES, Requests};
pub use settings::part as settings;

pub fn entry() -> Entry {
    ows_ui::texts::add(
        include_str!("../texts/en.json"),
        include_str!("../texts/zh-CN.json"),
    );
    ows_ui::workspace::over(card::view);
    Entry {
        id: "notifications",
        name: "notices.title",
        icon: "notifications",
        // Requests are there without the module that tells people of them.
        module: "",
        routes: &["notifications", "requests"],
        pinned: false,
        admins: false,
        page: page!(Notices),
    }
}

enum Place {
    Inbox,
    Requests,
    One(Entity<One>),
}

pub struct Notices {
    place: Place,
    inbox: Entity<Inbox>,
    requests: Entity<Requests>,
    quiet: Entity<Quiet>,
    _changes: [Subscription; 3],
}

impl Notices {
    fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        let inbox = cx.new(Inbox::new);
        let requests = cx.new(Requests::new);
        let quiet = Quiet::of(cx);
        let changes = [
            cx.subscribe(&inbox, |_, _, _: &inbox::Counted, cx| cx.notify()),
            cx.subscribe(&requests, |_, _, _: &requests::Counted, cx| cx.notify()),
            cx.observe(&quiet, |_, _, cx| cx.notify()),
        ];
        Self {
            place: Place::Inbox,
            inbox,
            requests,
            quiet,
            _changes: changes,
        }
    }

    fn draw_side(&self, cx: &mut Context<Self>) -> Div {
        let told = Workspace::of(cx).has("notifications");
        let (state, unread) = {
            let inbox = self.inbox.read(cx);
            (inbox.state(), inbox.unread)
        };
        let on_inbox = matches!(self.place, Place::Inbox);
        let states = STATES.iter().map(|(id, icon, label)| {
            let new = if *id == "unread" { unread } else { 0 };
            side_row(*id, on_inbox && state == *id, cx)
                .child(symbol(icon).size(px(18.)))
                .child(div().flex_1().truncate().child(cx.text(label)))
                .children(count(new, cx))
                .on_click(move |_, window, cx| {
                    let route = Route::of(["notifications"]).with("status", *id);
                    open(route, window, cx);
                })
                .named(format!("list {id}"))
        });
        let states: Vec<_> = states.collect();
        let (role, waiting) = {
            let requests = self.requests.read(cx);
            (requests.role, requests.waiting())
        };
        let on_requests = matches!(self.place, Place::Requests);
        let roles = ROLES.iter().enumerate().map(|(at, (id, icon, label, _))| {
            let waits = if at == 0 { waiting } else { 0 };
            side_row(*id, on_requests && role == at, cx)
                .child(symbol(icon).size(px(18.)))
                .child(div().flex_1().truncate().child(cx.text(label)))
                .children(count(waits, cx))
                .on_click(move |_, window, cx| {
                    open(Route::of(["requests"]).with("role", *id), window, cx);
                })
                .named(format!("list {id}"))
        });
        let roles: Vec<_> = roles.collect();
        let until = self.quiet.read(cx).until(cx.clock());
        let actions = row().children(told.then(|| {
            row()
                .child(
                    side_button("quiet", "bedtime", cx.text("notices.doNotDisturb"), cx)
                        .on_click(|_, window, cx| quiet::ask(window, cx))
                        .named("quiet-button"),
                )
                .child(
                    side_button("settings", "tune", cx.text("notices.settings"), cx)
                        .on_click(|_, window, cx| {
                            open(Route::of(["settings", "attention"]), window, cx);
                        })
                        .named("notice-settings"),
                )
        }));
        // While nothing pops up, the side says so, and until when.
        let quiet = until.map(|until| {
            side_row("quiet-on", false, cx)
                .child(symbol("bedtime").size(px(18.)))
                .child(
                    column()
                        .flex_1()
                        .min_w_0()
                        .py(px(4.))
                        .child(cx.text("notices.doNotDisturbOn"))
                        .child(
                            div()
                                .text_size(px(12.))
                                .opacity(0.8)
                                .child(quiet::left(cx, until)),
                        ),
                )
                .on_click(|_, window, cx| quiet::ask(window, cx))
                .named("quiet-on")
        });
        side(cx)
            .child(side_head(cx.text("notices.title"), actions))
            .child(
                div().flex_1().min_h_0().child(
                    column()
                        .size_full()
                        .overflow_y_scrollbar()
                        .pb(px(12.))
                        .children(quiet)
                        .when(told, |side| side.children(states))
                        .child(side_section(cx.text("notices.request.heading")))
                        .children(roles),
                ),
            )
    }
}

impl Page for Notices {
    fn go(&mut self, route: &Route, window: &mut Window, cx: &mut Context<Self>) {
        let told = Workspace::of(cx).has("notifications");
        self.place = match (route.part(0), route.part(1)) {
            (Some("requests"), Some(id)) => {
                let id = id.to_owned();
                Place::One(cx.new(|cx| One::new(id, window, cx)))
            }
            (Some("notifications"), Some("settings")) if told => {
                return open(Route::of(["settings", "attention"]), window, cx);
            }
            (Some("notifications"), _) if told => {
                self.inbox
                    .update(cx, |inbox, cx| inbox.go(route, window, cx));
                Place::Inbox
            }
            _ => {
                self.requests
                    .update(cx, |requests, cx| requests.go(route, window, cx));
                Place::Requests
            }
        };
        cx.notify();
    }
    fn waiting(&self, cx: &App) -> usize {
        self.inbox.read(cx).unread
    }
    fn shown(&mut self, shown: bool, window: &mut Window, cx: &mut Context<Self>) {
        if shown {
            let focus = match &self.place {
                Place::Inbox => self.inbox.focus_handle(cx),
                Place::Requests => self.requests.focus_handle(cx),
                Place::One(one) => one.focus_handle(cx),
            };
            focus.focus(window, cx);
        }
    }
}

impl Render for Notices {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content: AnyElement = match &self.place {
            Place::Inbox => self.inbox.clone().into_any_element(),
            Place::Requests => self.requests.clone().into_any_element(),
            Place::One(one) => one.clone().into_any_element(),
        };
        div()
            .flex()
            .size_full()
            .child(self.draw_side(cx))
            .child(div().flex_1().min_w_0().h_full().child(content))
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn both_languages_say_everything() {
        ows_ui::texts::check(
            include_str!("../texts/en.json"),
            include_str!("../texts/zh-CN.json"),
            &[
                include_str!("act.rs"),
                include_str!("asked.rs"),
                include_str!("card.rs"),
                include_str!("detail.rs"),
                include_str!("inbox.rs"),
                include_str!("lib.rs"),
                include_str!("notice.rs"),
                include_str!("preview.rs"),
                include_str!("quiet.rs"),
                include_str!("request.rs"),
                include_str!("requests.rs"),
                include_str!("settings.rs"),
                include_str!("words.rs"),
            ],
            &["notices."],
        );
    }
}
