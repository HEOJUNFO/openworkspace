//! An invitation to a meeting that came with a message, answered in place.

use super::Reading;
use crate::known::{CalendarInvite, Message};
use crate::told;
use gpui::{Context, Div, FontWeight, Window, div, prelude::*, px};
use gpui_component::{
    Disableable,
    button::{Button, ButtonVariants},
};
use ows_ui::{
    CallError, Calls, Named, Paints, Route, When, Words, Workspace, open,
    parts::{card, column, quiet, row, symbol, toast_problem},
};
use serde_json::json;

/// The answer that was given, and whether it is still on its way.
#[derive(Clone, Copy)]
pub struct Answered {
    answer: Answer,
    sent: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Answer {
    Yes,
    Maybe,
    No,
}
impl Answer {
    const ALL: [Self; 3] = [Self::Yes, Self::Maybe, Self::No];
    fn name(self) -> &'static str {
        match self {
            Self::Yes => "accepted",
            Self::Maybe => "tentative",
            Self::No => "declined",
        }
    }
}

/// What an answer to an invitation of this workspace says, as calendars read it.
fn reply(invite: &CalendarInvite, uid: &str, answer: Answer, me: &str) -> String {
    let line = |name: &str, value: &Option<String>| {
        value
            .as_deref()
            .map(|value| format!("{name}{}", one_line(value)))
    };
    let lines = [
        Some("BEGIN:VCALENDAR".into()),
        Some("VERSION:2.0".into()),
        Some("METHOD:REPLY".into()),
        Some("BEGIN:VEVENT".into()),
        Some(format!("UID:{uid}")),
        line("SUMMARY:", &invite.summary),
        line("DTSTART:", &invite.start),
        line("DTEND:", &invite.end),
        line("ORGANIZER:mailto:", &invite.organizer),
        Some(format!(
            "ATTENDEE;PARTSTAT={}:mailto:{}",
            answer.name().to_uppercase(),
            one_line(me)
        )),
        Some("END:VEVENT".into()),
        Some("END:VCALENDAR".into()),
    ];
    lines.into_iter().flatten().collect::<Vec<_>>().join("\r\n")
}
/// A value that cannot begin a line of its own.
fn one_line(value: &str) -> String {
    value
        .split(['\r', '\n'])
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

impl Reading {
    pub(super) fn draw_invite(&self, message: &Message, cx: &mut Context<Self>) -> Option<Div> {
        let invite = message.calendar_invite.as_ref()?;
        let paint = cx.paint();
        let when = invite.start.as_deref();
        let when = when.map(|start| told::calendar_span(start, invite.end.as_deref(), cx.clock()));
        let organizer = invite.organizer.as_ref().map(|organizer| {
            cx.text_with("mail.invite.organizer", &[("organizer", organizer.into())])
        });
        let given = self.invites.get(&message.id).copied();
        let buttons = Answer::ALL.map(|answer| {
            let chosen = given.is_some_and(|given| given.answer == answer);
            let button = Button::new(answer.name())
                .label(cx.text(&format!("mail.invite.{}", answer.name())))
                .disabled(given.is_some_and(|given| !given.sent));
            let button = if chosen {
                button.primary()
            } else {
                button.outline()
            };
            let (id, invite) = (message.id.clone(), invite.clone());
            button
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.respond(id.clone(), &invite, answer, window, cx);
                }))
                .named(format!("invite {}", answer.name()))
        });
        let said = given.filter(|given| given.sent).map(|given| {
            quiet(
                cx.text(&format!("mail.invite.responded.{}", given.answer.name())),
                cx,
            )
            .named("invite-said")
        });
        let has_calendar = Workspace::of(cx).has("calendar");
        let calendar = has_calendar.then(|| {
            Button::new("open-calendar")
                .ghost()
                .label(cx.text("mail.invite.openCalendar"))
                .on_click(|_, window, cx| open(Route::of(["calendar"]), window, cx))
                .named("open-calendar")
        });
        let place = invite.location.clone().filter(|place| !place.is_empty());
        Some(
            card(cx)
                .my(px(12.))
                .p(px(14.))
                .gap(px(10.))
                .child(
                    row()
                        .items_start()
                        .gap(px(12.))
                        .child(symbol("event").size(px(24.)).text_color(paint.primary))
                        .child(
                            column()
                                .flex_1()
                                .min_w_0()
                                .child(quiet(cx.text("mail.invite.title"), cx))
                                .child(
                                    div()
                                        .font_weight(FontWeight::BOLD)
                                        .child(invite.summary.clone().unwrap_or_default()),
                                )
                                .children(when.map(|when| div().child(when)))
                                .children(place.map(|place| div().child(place)))
                                .children(organizer.map(|organizer| quiet(organizer, cx))),
                        )
                        .children(calendar),
                )
                .child(row().gap(px(8.)).children(buttons).children(said))
                .named("invite"),
        )
    }

    fn respond(
        &mut self,
        id: String,
        invite: &CalendarInvite,
        answer: Answer,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let before = self.invites.insert(
            id.clone(),
            Answered {
                answer,
                sent: false,
            },
        );
        let uid = one_line(invite.uid.as_deref().unwrap_or_default());
        let me = Workspace::of(cx).me.user.email.clone();
        let me = me.unwrap_or_else(|| self.mailbox.clone());
        // An event of this workspace takes the answer. Another's is taken into the calendar, unless it is refused.
        let call = if uid.ends_with("@open-workspace") {
            Some((
                "calendar.event.respond",
                json!({ "ics": reply(invite, &uid, answer, &me) }),
            ))
        } else if answer == Answer::No {
            None
        } else {
            Some(("calendar.event.import", json!({ "ics": invite.raw })))
        };
        let window = window.window_handle();
        cx.work(
            move |api| call.map_or(Ok(()), |(id, input)| api.call_value(id, &input).map(drop)),
            move |this, done, cx| match done {
                Err(CallError::Refused(refused))
                    if !["not_found", "not_enabled"].contains(&refused.code.as_str()) =>
                {
                    match before {
                        Some(before) => _ = this.invites.insert(id, before),
                        None => _ = this.invites.remove(&id),
                    }
                    cx.defer(move |cx| {
                        let error = CallError::Refused(refused);
                        let _ =
                            window.update(cx, |_, window, cx| toast_problem(&error, window, cx));
                    });
                }
                // An event that is no longer there, or no calendar to keep it in, leaves the answer as it is.
                _ => _ = this.invites.insert(id, Answered { answer, sent: true }),
            },
        );
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_answer_holds_nothing_but_the_answer() {
        let invite = CalendarInvite {
            uid: Some("1@open-workspace".into()),
            summary: Some("Plan\r\nATTENDEE:mailto:eve@example.com".into()),
            start: Some("20260105T090000Z".into()),
            ..Default::default()
        };
        let said = reply(
            &invite,
            "1@open-workspace",
            Answer::Maybe,
            "ada@example.com",
        );
        assert_eq!(said.matches("\r\nATTENDEE").count(), 1);
        assert!(said.contains("PARTSTAT=TENTATIVE:mailto:ada@example.com"));
        assert!(!said.contains("DTEND"));
    }
}
