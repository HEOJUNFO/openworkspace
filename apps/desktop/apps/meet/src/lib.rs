//! Meet. The page's app is `modules/meet/client`; the calls themselves are the module `rtc`.

pub mod call;

use call::{At, CallView, Desk};
use gpui::{Context, Entity, EntityId, Render, Subscription, Window, div, prelude::*, px};
use gpui_component::{
    button::{Button, ButtonVariants},
    input::{Input, InputEvent, InputState},
};
use ows_api::meet::{SessionCreate, SessionCreateInput};
use ows_ui::{
    Calls, Entry, Named, Page, Paints, Route, Words, open, page,
    parts::{column, empty, heading, main_head, row, symbol, toast_problem},
};

pub fn entry() -> Entry {
    ows_ui::texts::add(
        include_str!("../texts/en.json"),
        include_str!("../texts/zh-CN.json"),
    );
    ows_ui::workspace::over(call::ringing);
    Entry {
        id: "meet",
        name: "meet.name",
        icon: "videocam",
        module: "meet",
        routes: &["meet"],
        pinned: true,
        admins: false,
        page: page!(Meet),
    }
}

/// The app's page: the call where there is one, and otherwise the two ways into a meeting.
pub struct Meet {
    desk: Entity<Desk>,
    view: Option<(EntityId, Entity<CallView>)>,
    code: Entity<InputState>,
    making: bool,
    _subscriptions: Vec<Subscription>,
}

impl Meet {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let desk = Desk::of(cx);
        let placeholder = cx.text("meet.start.code");
        let code = cx.new(|cx| InputState::new(window, cx).placeholder(placeholder));
        let entered = cx.subscribe_in(&code, window, |this, _, event, window, cx| {
            if let InputEvent::PressEnter { .. } = event {
                this.join(window, cx);
            }
        });
        let changed = cx.observe_in(&desk, window, Self::follow);
        let mut this = Self {
            desk: desk.clone(),
            view: None,
            code,
            making: false,
            _subscriptions: vec![entered, changed],
        };
        this.follow(desk, window, cx);
        this
    }

    /// Keeps the view of the call there is, unless a window of its own shows it.
    fn follow(&mut self, desk: Entity<Desk>, window: &mut Window, cx: &mut Context<Self>) {
        let desk = desk.read(cx);
        let room = desk.room.clone().filter(|_| desk.window.is_none());
        let known = self.view.as_ref().map(|(of, _)| *of);
        if room.as_ref().map(Entity::entity_id) != known {
            self.view = room.map(|room| {
                let of = room.entity_id();
                (of, cx.new(|cx| CallView::new(room, false, window, cx)))
            });
        }
        cx.notify();
    }

    fn join(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let typed = self.code.read(cx).value().trim().to_owned();
        // A whole link is as good as the code at its end.
        let code = typed.rsplit('/').next().unwrap_or_default().to_owned();
        if !code.is_empty() {
            open(At::Meeting(code).route(), window, cx);
        }
    }

    fn make(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.making = true;
        cx.call_in::<SessionCreate>(
            window,
            SessionCreateInput::default(),
            |this, answer, window, cx| {
                this.making = false;
                match answer {
                    Ok(answer) => open(At::Meeting(answer.meeting.code).route(), window, cx),
                    Err(error) => toast_problem(&error, window, cx),
                }
            },
        );
        cx.notify();
    }

    fn start(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        column()
            .size_full()
            .items_center()
            .justify_center()
            .gap(px(16.))
            .child(
                symbol("videocam-fill")
                    .size(px(48.))
                    .text_color(cx.paint().primary),
            )
            .child(
                div()
                    .text_size(px(22.))
                    .line_height(px(28.))
                    .child(cx.text("meet.start.title")),
            )
            .child(
                row()
                    .gap(px(12.))
                    .child(
                        div().relative().child(
                            Button::new("new-meeting")
                                .primary()
                                .icon(symbol("videocam").size(px(18.)))
                                .label(cx.text("meet.start.new"))
                                .loading(self.making)
                                .on_click(cx.listener(|this, _, window, cx| this.make(window, cx)))
                                .named("new-meeting"),
                        ),
                    )
                    .child(
                        div()
                            .relative()
                            .w(px(240.))
                            .child(Input::new(&self.code))
                            .named("code"),
                    )
                    .child(
                        div().relative().child(
                            Button::new("join-code")
                                .outline()
                                .label(cx.text("meet.start.join"))
                                .on_click(cx.listener(|this, _, window, cx| this.join(window, cx)))
                                .named("join-code"),
                        ),
                    ),
            )
    }

    fn apart(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let lead = Some(cx.text("meet.window.lead"));
        empty("pip", cx.text("meet.window.title"), lead, cx).child(
            row()
                .gap(px(8.))
                .child(
                    div().relative().child(
                        Button::new("show-window")
                            .outline()
                            .label(cx.text("meet.window.show"))
                            .on_click(|_, _, cx| call::open_apart(cx))
                            .named("show-window"),
                    ),
                )
                .child(
                    div().relative().child(
                        Button::new("bring-back")
                            .primary()
                            .label(cx.text("meet.window.back"))
                            .on_click(|_, _, cx| call::bring_back(cx))
                            .named("bring-back-here"),
                    ),
                ),
        )
    }
}

impl Page for Meet {
    fn go(&mut self, route: &Route, window: &mut Window, cx: &mut Context<Self>) {
        match (route.part(1), route.part(2)) {
            (Some("call"), Some(call)) => {
                let answers = route.get("answer") == Some("1");
                call::go(At::Call(call.to_owned()), answers, window, cx);
            }
            (Some(code), _) => call::go(At::Meeting(code.to_owned()), false, window, cx),
            (None, _) => call::put_away(cx),
        }
    }
    fn shown(&mut self, shown: bool, _: &mut Window, cx: &mut Context<Self>) {
        self.desk.update(cx, |desk, cx| desk.show(shown, cx));
    }
}

impl Render for Meet {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let apart = self.desk.read(cx).window.is_some();
        match &self.view {
            Some((_, view)) => div().size_full().child(view.clone()),
            None => column()
                .size_full()
                .child(main_head(cx).child(heading(cx.text("meet.name"))))
                .child(if apart {
                    self.apart(cx).into_any_element()
                } else {
                    self.start(cx).into_any_element()
                }),
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_apps_texts() {
        ows_ui::texts::check(
            include_str!("../texts/en.json"),
            include_str!("../texts/zh-CN.json"),
            &[
                include_str!("lib.rs"),
                include_str!("call/mod.rs"),
                include_str!("call/bar.rs"),
                include_str!("call/chat.rs"),
                include_str!("call/host.rs"),
                include_str!("call/lobby.rs"),
                include_str!("call/look.rs"),
                include_str!("call/over.rs"),
                include_str!("call/people.rs"),
                include_str!("call/room.rs"),
                include_str!("call/share.rs"),
                include_str!("call/stage.rs"),
                include_str!("call/view.rs"),
                include_str!("call/window.rs"),
            ],
            &["meet."],
        );
    }
}
