//! Calls without a meeting: people to call, one or several, and the calls there were.

use crate::{
    join::{Room, join},
    page::{Go, Session, names::Names},
};
use gpui::{
    AnyElement, AppContext, Context, Entity, EventEmitter, IntoElement, ParentElement, Render,
    Role, SharedString, Styled, Subscription, Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
    scroll::ScrollableElement,
};
use ows_api::{
    meet::{CallStart, CallStartInput},
    rtc::{CallList, CallListInput, call_list::Call},
};
use ows_ui::{
    Calls as _, Loaded, Named, Paints, When, Words, Workspace,
    parts::{
        chip, column, empty, failed, heading, main_head, quiet, row, symbol, toast_problem,
        waiting_rows,
    },
    pick::People,
    when::length,
};

/// How many calls the history shows.
const RECENT: i64 = 50;

pub struct Calls {
    names: Entity<Names>,
    people: Entity<People>,
    recent: Loaded<Vec<Call>>,
    calling: bool,
    _subscriptions: Vec<Subscription>,
}
impl EventEmitter<Go> for Calls {}

impl Calls {
    pub fn new(names: Entity<Names>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = cx.text("meet.calls.search");
        let me = Workspace::of(cx).me.user.id.clone();
        let people = cx.new(|cx| People::new(search, window, cx).without([me]));
        let subscriptions = vec![
            cx.observe(&people, |_, _, cx| cx.notify()),
            cx.observe(&names, |_, _, cx| cx.notify()),
            cx.follow(&["rtc.call."], Self::read),
        ];
        let mut this = Self {
            names,
            people,
            recent: Loaded::Waiting,
            calling: false,
            _subscriptions: subscriptions,
        };
        this.read(cx);
        this
    }

    fn read(&mut self, cx: &mut Context<Self>) {
        let input = CallListInput {
            limit: Some(RECENT),
        };
        cx.read::<CallList>("", input, |this, answer, cx| {
            // The calls of meetings are with their meetings.
            let own = |call: &Call| call.origin.r#type == concat!("meet", ".call");
            this.recent.take(answer.map(|answer| {
                let calls = answer.calls.into_iter();
                calls.filter(own).collect()
            }));
            let callers = this.recent.ready().into_iter().flatten();
            let callers: Vec<_> = callers.map(|call| call.created_by.clone()).collect();
            this.names.update(cx, |names, cx| names.want(callers, cx));
        });
    }

    fn call(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let users = self.people.read(cx).ids();
        if users.is_empty() || self.calling {
            return;
        }
        self.calling = true;
        cx.call_in::<CallStart>(
            window,
            CallStartInput { users },
            |this, answer, window, cx| {
                this.calling = false;
                match answer {
                    Ok(answer) => {
                        this.people
                            .update(cx, |people, cx| people.clear(window, cx));
                        let id = answer.call.id;
                        join(&Room::Call { id, answer: false }, window, cx);
                        this.read(cx);
                    }
                    Err(error) => toast_problem(&error, window, cx),
                }
            },
        );
    }

    fn draw_row(&self, call: &Call, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let mine = call.created_by == Workspace::of(cx).me.user.id;
        let label = if mine {
            cx.text("meet.calls.outgoing")
        } else {
            let name = self.names.read(cx).name(&call.created_by, cx);
            cx.text_with("meet.calls.incoming", &[("name", name.to_string().into())])
        };
        let live = !matches!(call.state.as_str(), "ended" | "failed");
        let started = call.started_at.unwrap_or(call.created_at);
        let lasted = call
            .ended_at
            .filter(|_| call.started_at.is_some())
            .map(|ended| length((ended - started) / 1000));
        let state = if live {
            chip(
                cx.text("meet.calls.state.live"),
                paint.error_container,
                paint.on_error_container,
            )
            .into_any_element()
        } else {
            quiet(cx.text("meet.calls.state.ended"), cx).into_any_element()
        };
        let session = Session {
            call: call.id.clone(),
            meeting: None,
            started,
            ended: call.ended_at,
        };
        let room = Room::Call {
            id: call.id.clone(),
            answer: false,
        };
        let joins = live.then(|| {
            Button::new("join-call")
                .small()
                .primary()
                .label(cx.text("meet.home.join"))
                .on_click(move |_, window, cx| {
                    cx.stop_propagation();
                    join(&room, window, cx);
                })
                .named(format!("join call {}", call.id))
        });
        row()
            .id(SharedString::from(call.id.clone()))
            .role(Role::Button)
            .aria_label(label.clone())
            .relative()
            .gap(px(12.))
            .px(px(12.))
            .py(px(10.))
            .rounded(px(8.))
            .cursor_pointer()
            .hover(|row| row.bg(paint.surface_container))
            .child(
                symbol(if mine {
                    "arrow_upward"
                } else {
                    "arrow_downward"
                })
                .size(px(18.))
                .text_color(paint.on_surface_variant),
            )
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .child(label)
                    .child(quiet(cx.long(started), cx)),
            )
            .children(lasted.map(|lasted| quiet(lasted, cx)))
            .child(state)
            .children(joins)
            .on_click(cx.listener(move |_, _, _, cx| cx.emit(Go::Held(session.clone()))))
            .named(format!("call {}", call.id))
            .into_any_element()
    }

    fn draw_recent(&self, cx: &mut Context<Self>) -> AnyElement {
        match &self.recent {
            Loaded::Waiting => waiting_rows(5).into_any_element(),
            Loaded::Failed(error) => {
                failed(error, cx.listener(|this, _, _, cx| this.read(cx)), cx).into_any_element()
            }
            Loaded::Ready(calls) if calls.is_empty() => empty(
                "call",
                cx.text("meet.calls.heroTitle"),
                Some(cx.text("meet.calls.noHistory")),
                cx,
            )
            .into_any_element(),
            Loaded::Ready(calls) => {
                let calls: Vec<_> = calls.iter().map(|call| self.draw_row(call, cx)).collect();
                column()
                    .size_full()
                    .overflow_y_scrollbar()
                    .px(px(8.))
                    .pb(px(16.))
                    .children(calls)
                    .into_any_element()
            }
        }
    }
}

impl Render for Calls {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let chosen = self.people.read(cx).chosen().len();
        let label = if chosen > 1 {
            cx.text_with("meet.calls.callGroup", &[("count", chosen.into())])
        } else {
            cx.text("meet.calls.call")
        };
        let on = super::Home::calls_on(cx);
        column()
            .size_full()
            .child(main_head(cx).child(heading(cx.text("meet.home.calls"))))
            .child(
                column()
                    .flex_none()
                    .gap(px(8.))
                    .p(px(16.))
                    .child(quiet(cx.text("meet.calls.heroSubtitle"), cx))
                    .child(
                        row()
                            .items_start()
                            .gap(px(8.))
                            .child(
                                div()
                                    .relative()
                                    .flex_1()
                                    .min_w_0()
                                    .child(self.people.clone())
                                    .named("people"),
                            )
                            .child(
                                Button::new("call")
                                    .primary()
                                    .icon(symbol("call").size(px(18.)))
                                    .label(label)
                                    .loading(self.calling)
                                    .disabled(chosen == 0 || !on)
                                    .on_click(
                                        cx.listener(|this, _, window, cx| this.call(window, cx)),
                                    )
                                    .named("call"),
                            ),
                    ),
            )
            .child(
                div()
                    .px(px(20.))
                    .pb(px(6.))
                    .child(crate::page::parts::section(cx.text("meet.calls.history"))),
            )
            .child(div().flex_1().min_h_0().child(self.draw_recent(cx)))
    }
}
