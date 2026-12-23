//! New meetings: one for later, whose link is shown at once, and one that begins now.

use super::Home;
use crate::{
    join::{Room, join},
    meeting::guests::GuestLink,
    page::{
        meetings::address_of,
        parts::{copy, fact},
    },
};
use gpui::{AppContext, Context, IntoElement, ParentElement, Styled, Window, div, px};
use gpui_component::button::Button;
use ows_api::meet::{
    MeetingCreate, MeetingCreateInput, SessionCreate, SessionCreateInput, meeting_get::Meeting,
};
use ows_ui::{
    Calls, Named, Paints, Words,
    parts::{Ask, column, quiet, row, toast_problem},
};

impl Home {
    pub(super) fn make_link(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let input = MeetingCreateInput::default();
        cx.call_in::<MeetingCreate>(window, input, |this, answer, window, cx| match answer {
            Ok(answer) => {
                this.meetings.update(cx, |meetings, cx| meetings.read(cx));
                show_link(&answer.meeting, window, cx);
            }
            Err(error) => toast_problem(&error, window, cx),
        });
    }

    pub(super) fn start_now(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let input = SessionCreateInput::default();
        cx.call_in::<SessionCreate>(window, input, |this, answer, window, cx| match answer {
            Ok(answer) => {
                this.meetings.update(cx, |meetings, cx| meetings.read(cx));
                join(&Room::Meeting(answer.meeting.code), window, cx);
            }
            Err(error) => toast_problem(&error, window, cx),
        });
    }
}

/// Shows what others need to join a meeting that was just made.
fn show_link(meeting: &Meeting, window: &mut Window, cx: &mut Context<Home>) {
    let address = address_of(meeting, cx);
    let guests = cx.new(|cx| GuestLink::new(meeting, cx));
    let begins = Home::calls_on(cx);
    let (room, copied) = (Room::Meeting(meeting.code.clone()), address.clone());
    let action = if begins {
        "meet.home.joinNow"
    } else {
        "meet.home.copy"
    };
    Ask::new(cx.text("meet.home.linkTitle"), cx.text(action))
        .width(500.)
        .open(
            move |_, cx| {
                let copied = address.clone();
                column()
                    .gap(px(14.))
                    .child(quiet(cx.text("meet.home.linkText"), cx))
                    .child(
                        row()
                            .gap(px(8.))
                            .p(px(10.))
                            .rounded(px(8.))
                            .bg(cx.paint().surface_container)
                            .child(
                                fact("link", div().truncate().child(address.clone()), cx)
                                    .flex_1()
                                    .min_w_0(),
                            )
                            .child(
                                Button::new("copy-new")
                                    .outline()
                                    .label(cx.text("meet.home.copy"))
                                    .on_click(move |_, window, cx| {
                                        copy(copied.clone(), window, cx);
                                    })
                                    .named("copy-new"),
                            ),
                    )
                    .child(guests.clone())
                    .into_any_element()
            },
            move |window, cx| {
                if begins {
                    join(&room, window, cx);
                } else {
                    copy(copied.clone(), window, cx);
                }
                true
            },
            window,
            cx,
        );
}
