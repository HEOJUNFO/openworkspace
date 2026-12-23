//! The times a meeting was held. Each leads to what it left behind.

use crate::page::{Go, Session, parts::note};
use gpui::{
    AnyElement, Context, EventEmitter, IntoElement, ParentElement, Render, Role, SharedString,
    Styled, Subscription, Window, prelude::*, px,
};
use ows_api::meet::{SessionList, SessionListInput, session_list::Call};
use ows_ui::{
    Calls, Loaded, Named, Paints, When, Words,
    parts::{chip, column, failed, quiet, row, symbol, waiting_rows},
    when::length,
};

/// How many times are listed. The newest come first.
const RECENT: i64 = 50;

pub struct History {
    meeting: String,
    calls: Loaded<Vec<Call>>,
    _followed: Subscription,
}
impl EventEmitter<Go> for History {}

impl History {
    pub fn new(meeting: String, cx: &mut Context<Self>) -> Self {
        let mut this = Self {
            meeting,
            calls: Loaded::Waiting,
            _followed: cx.follow(&["rtc.call."], Self::read),
        };
        this.read(cx);
        this
    }

    fn read(&mut self, cx: &mut Context<Self>) {
        let input = SessionListInput {
            meeting: self.meeting.clone(),
            limit: Some(RECENT),
        };
        cx.read::<SessionList>(&self.meeting.clone(), input, |this, answer, _| {
            this.calls.take(answer.map(|answer| answer.calls));
        });
    }

    fn draw_row(&self, call: &Call, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let started = call.started_at.unwrap_or(call.created_at);
        let session = Session {
            call: call.id.clone(),
            meeting: Some(self.meeting.clone()),
            started,
            ended: call.ended_at,
            left: None,
        };
        let live = !matches!(call.state.as_str(), "ended" | "failed");
        let lasted = call.ended_at.map(|ended| length((ended - started) / 1000));
        let when = cx.long(started);
        row()
            .id(SharedString::from(call.id.clone()))
            .role(Role::Button)
            .aria_label(when.clone())
            .relative()
            .gap(px(10.))
            .px(px(10.))
            .h(px(44.))
            .rounded(px(8.))
            .cursor_pointer()
            .hover(|row| row.bg(paint.surface_container))
            .child(symbol("history").size(px(18.)))
            .child(gpui::div().flex_1().min_w_0().child(when))
            .children(lasted.map(|lasted| quiet(lasted, cx)))
            .children(live.then(|| {
                chip(
                    cx.text("meet.home.inProgress"),
                    paint.error_container,
                    paint.on_error_container,
                )
            }))
            .child(symbol("chevron_right").size(px(18.)))
            .on_click(cx.listener(move |_, _, _, cx| cx.emit(Go::Held(session.clone()))))
            .named("held")
            .into_any_element()
    }
}

impl Render for History {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        match &self.calls {
            Loaded::Waiting => waiting_rows(3),
            Loaded::Failed(error) => failed(error, cx.listener(|this, _, _, cx| this.read(cx)), cx),
            Loaded::Ready(calls) if calls.is_empty() => {
                note("info", cx.text("meet.attendance.noCalls"), cx)
            }
            Loaded::Ready(calls) => {
                let calls: Vec<_> = calls.iter().map(|call| self.draw_row(call, cx)).collect();
                column()
                    .gap(px(4.))
                    .child(quiet(cx.text("meet.detail.heldLead"), cx))
                    .children(calls)
            }
        }
    }
}
