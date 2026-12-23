//! The list on the left: the places of the app, the meetings that run now, and the ones that come next.

use super::{
    Go, Meet, Place,
    meetings::{end_of, start_of, title_of},
};
use gpui::{
    AnyElement, Context, Div, IntoElement, ParentElement, SharedString, Styled, div, prelude::*, px,
};
use gpui_component::scroll::ScrollableElement;
use ows_api::meet::meeting_get::Meeting;
use ows_ui::{
    Named, Paints, When, Words,
    parts::{column, row, side, side_head, side_row, side_section, symbol},
};

/// How many of the next meetings are shown.
const NEXT: usize = 6;

const PLACES: [(Place, &str, &str, &str); 5] = [
    (
        Place::Meetings,
        "meetings",
        "calendar_month",
        "meet.home.meetings",
    ),
    (Place::All, "all", "history", "meet.home.all"),
    (Place::Calls, "calls", "call", "meet.home.calls"),
    (
        Place::Notes,
        "notes",
        "smart_toy",
        "meet.attend.notesHeading",
    ),
    (
        Place::Settings,
        "settings",
        "settings",
        "meet.settings.title",
    ),
];

impl Meet {
    pub(super) fn draw_side(&self, cx: &mut Context<Self>) -> Div {
        let places = PLACES.map(|(place, name, icon, label)| {
            let open = self.place == place && self.over.is_empty();
            side_row(name, open, cx)
                .child(symbol(icon).size(px(18.)))
                .child(div().flex_1().truncate().child(cx.text(label)))
                .on_click(cx.listener(move |this, _, window, cx| this.turn(place, window, cx)))
                .named(format!("place {name}"))
        });
        let meetings = self.meetings.read(cx).list().to_vec();
        let now = cx.clock().now().timestamp().as_millisecond();
        let (running, others): (Vec<_>, Vec<_>) = meetings
            .into_iter()
            .partition(|meeting| meeting.call.is_some());
        let mut next: Vec<_> = others
            .into_iter()
            .filter(|meeting| {
                end_of(meeting)
                    .or(start_of(meeting))
                    .is_some_and(|end| end > now)
            })
            .collect();
        next.sort_by_key(start_of);
        next.truncate(NEXT);
        side(cx)
            .child(side_head(cx.text("meet.home.product"), div()))
            .child(
                div().flex_1().min_h_0().child(
                    column()
                        .size_full()
                        .overflow_y_scrollbar()
                        .pb(px(12.))
                        .children(places)
                        .children(self.draw_meetings("meet.home.runningNow", running, cx))
                        .children(self.draw_meetings("meet.home.upNext", next, cx)),
                ),
            )
    }

    fn draw_meetings(
        &self,
        title: &str,
        meetings: Vec<Meeting>,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        if meetings.is_empty() {
            return vec![];
        }
        let mut parts = vec![side_section(cx.text(title)).into_any_element()];
        for meeting in meetings {
            let id = meeting.id.clone();
            let runs = meeting.call.is_some();
            let when: SharedString = match start_of(&meeting) {
                _ if runs => cx.text("meet.home.now"),
                Some(start) if cx.clock().at(start).date() == cx.clock().now().date() => {
                    cx.clock().time(start).into()
                }
                Some(start) => cx.clock().date(start).into(),
                None => cx.text("meet.home.anytime"),
            };
            let name = title_of(&meeting, cx);
            let dot = runs.then(|| {
                div()
                    .size(px(8.))
                    .flex_none()
                    .rounded_full()
                    .bg(cx.paint().error)
            });
            parts.push(
                side_row(SharedString::from(id.clone()), false, cx)
                    .children(dot)
                    .child(div().flex_1().min_w_0().truncate().child(name.clone()))
                    .child(
                        row()
                            .flex_none()
                            .text_size(px(12.))
                            .opacity(0.8)
                            .child(when),
                    )
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.lead(Go::Meeting(id.clone()), window, cx);
                    }))
                    .named(format!("next {name}"))
                    .into_any_element(),
            );
        }
        parts
    }
}
