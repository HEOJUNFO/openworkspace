//! One appointment that was made on a booking page, for whom it was made with or who made it.

use crate::{Calendar, dialogs::problem_text, stage::Full, times::line};
use gpui::{
    AnyElement, AppContext, Context, EventEmitter, FontWeight, Render, SharedString, Window, div,
    prelude::*, px,
};
use gpui_component::button::{Button, ButtonVariants};
use jiff::Timestamp;
use ows_api::calendar::{
    BookingCancel, BookingCancelInput, BookingGet, BookingGetInput, BookingGetOutput,
};
use ows_ui::{
    Calls, Loaded, Named, Paints, When, Words,
    parts::{column, confirm, empty, failed, icon_button, main_head, quiet, waiting_rows},
};

pub struct Booking {
    id: String,
    found: Loaded<BookingGetOutput>,
    problem: Option<SharedString>,
    sending: bool,
}
pub struct Left;
impl EventEmitter<Left> for Booking {}
impl Booking {
    fn new(id: String, cx: &mut Context<Self>) -> Self {
        let mut this = Self {
            id,
            found: Loaded::Waiting,
            problem: None,
            sending: false,
        };
        this.read(cx);
        this
    }
    fn read(&mut self, cx: &mut Context<Self>) {
        let input = BookingGetInput {
            booking: self.id.clone(),
        };
        cx.call::<BookingGet>(input, |this, answer, _| this.found.take(answer));
    }
    fn cancel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let this = cx.entity();
        confirm(
            cx.text("calendar.booking.cancelQuestion"),
            "",
            cx.text("calendar.booking.confirmCancel"),
            true,
            move |window, cx| {
                this.update(cx, |this, cx| {
                    this.sending = true;
                    let input = BookingCancelInput {
                        booking: this.id.clone(),
                    };
                    cx.call_in::<BookingCancel>(window, input, |this, answer, _, cx| {
                        this.sending = false;
                        match answer {
                            Ok(_) => this.read(cx),
                            Err(error) => this.problem = Some(cx.problem(&error)),
                        }
                    });
                });
            },
            window,
            cx,
        );
    }
    fn draw(&self, found: &BookingGetOutput, cx: &mut Context<Self>) -> AnyElement {
        let clock = cx.clock();
        let at = |text: &str| {
            text.parse::<Timestamp>()
                .unwrap_or_default()
                .as_millisecond()
        };
        let when = clock.span(at(&found.start), at(&found.end));
        let head = if found.cancelled {
            "calendar.booking.cancelled"
        } else {
            "calendar.booking.manage"
        };
        let reference = [("reference", self.id.as_str().into())];
        let cancel = (!found.cancelled).then(|| {
            Button::new("cancel-booking")
                .danger()
                .loading(self.sending)
                .label(cx.text("calendar.booking.cancelAppointment"))
                .on_click(cx.listener(|this, _, window, cx| this.cancel(window, cx)))
                .named("cancel-booking")
        });
        column()
            .relative()
            .max_w(px(520.))
            .p(px(24.))
            .gap(px(16.))
            .child(
                div()
                    .text_size(px(20.))
                    .font_weight(FontWeight::MEDIUM)
                    .child(cx.text(head)),
            )
            .child(quiet(
                cx.text_with("calendar.booking.reference", &reference),
                cx,
            ))
            .child(line(
                "event",
                column()
                    .child(
                        div()
                            .font_weight(FontWeight::MEDIUM)
                            .when(found.cancelled, gpui::Styled::line_through)
                            .child(found.title.clone()),
                    )
                    .child(when),
                cx,
            ))
            .children(problem_text(self.problem.as_ref(), cx))
            .children(cancel.map(|button| div().child(button)))
            .named("booking")
            .into_any_element()
    }
}
impl Render for Booking {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = match &self.found {
            Loaded::Waiting => div().p(px(24.)).child(waiting_rows(2)).into_any_element(),
            // An appointment is only there for whom it concerns.
            Loaded::Failed(error) if matches!(error.code(), "not_found" | "invalid_input") => {
                empty(
                    "event",
                    cx.text("calendar.booking.verifiedOnly"),
                    None::<SharedString>,
                    cx,
                )
                .relative()
                .named("booking-unknown")
                .into_any_element()
            }
            Loaded::Failed(error) => {
                failed(error, cx.listener(|this, _, _, cx| this.read(cx)), cx).into_any_element()
            }
            Loaded::Ready(found) => {
                let found = found.clone();
                self.draw(&found, cx)
            }
        };
        column()
            .size_full()
            .bg(cx.paint().surface)
            .child(
                main_head(cx)
                    .child(
                        icon_button("booking-close", "arrow_back", cx.text("calendar.close"))
                            .on_click(cx.listener(|_, _, _, cx| cx.emit(Left)))
                            .named("booking-close"),
                    )
                    .child(cx.text("calendar.booking.manage")),
            )
            .child(div().flex_1().min_h_0().child(body))
    }
}
impl Calendar {
    pub(crate) fn show_booking(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.close(window, cx);
        let id = id.to_owned();
        let view = cx.new(|cx| Booking::new(id, cx));
        let heard = cx.subscribe_in(&view, window, |this, _, _: &Left, window, cx| {
            this.close(window, cx);
        });
        self.full = Some(Full::of(view, heard));
        cx.notify();
    }
}
