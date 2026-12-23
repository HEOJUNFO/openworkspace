//! The reply that is sent while the person is away.

use super::{Sheet, is_stale, wrong};
use crate::known::Away;
use gpui::{
    AppContext, Context, Entity, IntoElement, Render, SharedString, Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, WindowExt,
    date_picker::{DatePicker, DatePickerState},
    input::{Input, InputState, Textarea, TextareaState},
    radio::{Radio, RadioGroup},
};
use jiff::{Timestamp, ToSpan, civil::Date, tz::TimeZone};
use ows_api::mail::{
    VacationGet, VacationGetInput, VacationGetOutput, VacationUpdate, VacationUpdateInput,
};
use ows_ui::{
    Calls, Loaded, Named, Off, When, Words,
    parts::{banner, column, failed, field, quiet, row, waiting},
};

/// What the fields say.
#[derive(Clone, Debug, Default, PartialEq)]
struct Form {
    subject: String,
    text: String,
    first: Option<Date>,
    last: Option<Date>,
}
impl Form {
    fn of(saved: &VacationGetOutput, zone: &TimeZone) -> Self {
        let day = |at: &Option<String>, less: i64| {
            let at: Timestamp = at.as_ref()?.parse().ok()?;
            Some(
                at.checked_sub(less.milliseconds())
                    .ok()?
                    .to_zoned_datetime(zone.clone())
                    .date(),
            )
        };
        Self {
            subject: saved.subject.clone().unwrap_or_default(),
            text: saved.text.clone().unwrap_or_default(),
            first: day(&saved.start, 0),
            // It ends when the day after the last one begins.
            last: day(&saved.end, 1),
        }
    }
    /// What to save. A time a program set to the minute stays, as long as its day does.
    fn message(&self, saved: &VacationGetOutput, zone: &TimeZone) -> Option<Away> {
        let was = Self::of(saved, zone);
        let begins = |day: Date| {
            Some(
                day.to_zoned_datetime(zone.clone())
                    .ok()?
                    .timestamp()
                    .to_string(),
            )
        };
        (was != *self).then(|| Away {
            start: if was.first == self.first {
                saved.start.clone()
            } else {
                self.first.and_then(begins)
            },
            end: if was.last == self.last {
                saved.end.clone()
            } else {
                self.last.and_then(|day| begins(day.tomorrow().ok()?))
            },
            subject: Some(self.subject.clone()),
            text: Some(self.text.clone()),
        })
    }
}

pub struct Vacation {
    mailbox: String,
    saved: Loaded<VacationGetOutput>,
    enabled: bool,
    subject: Entity<InputState>,
    text: Entity<TextareaState>,
    first: Entity<DatePickerState>,
    last: Entity<DatePickerState>,
    problem: Option<SharedString>,
}
impl Vacation {
    pub fn new(mailbox: String, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let this = Self {
            mailbox,
            saved: Loaded::Waiting,
            enabled: false,
            subject: cx.new(|cx| InputState::new(window, cx)),
            text: cx.new(|cx| TextareaState::new(window, cx)),
            first: cx.new(|cx| DatePickerState::new(window, cx)),
            last: cx.new(|cx| DatePickerState::new(window, cx)),
            problem: None,
        };
        this.read(window, cx);
        this
    }
    fn read(&self, window: &mut Window, cx: &mut Context<Self>) {
        let input = VacationGetInput {
            mailbox: self.mailbox.clone(),
        };
        cx.call_in::<VacationGet>(window, input, |this, answer, window, cx| {
            if let Ok(saved) = &answer {
                let form = Form::of(saved, &cx.clock().zone);
                this.enabled = saved.enabled;
                this.subject
                    .update(cx, |field, cx| field.set_value(form.subject, window, cx));
                this.text
                    .update(cx, |field, cx| field.set_value(form.text, window, cx));
                let day = |day: Option<Date>| gpui_component::calendar::Date::Single(day);
                this.first
                    .update(cx, |field, cx| field.set_date(day(form.first), window, cx));
                this.last
                    .update(cx, |field, cx| field.set_date(day(form.last), window, cx));
            }
            this.saved.take(answer);
            cx.notify();
        });
    }
    fn form(&self, cx: &gpui::App) -> Form {
        let day = |field: &Entity<DatePickerState>| field.read(cx).date().start();
        Form {
            subject: self.subject.read(cx).value().to_string(),
            text: self.text.read(cx).value().to_string(),
            first: day(&self.first),
            last: day(&self.last),
        }
    }
}
impl Sheet for Vacation {
    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(saved) = self.saved.ready() else {
            return;
        };
        if saved.restriction.as_deref() == Some("active_filter") {
            return;
        }
        let form = self.form(cx);
        if form
            .first
            .zip(form.last)
            .is_some_and(|(first, last)| last < first)
        {
            self.problem = Some(cx.text("mail.vacation.order"));
            return cx.notify();
        }
        let message = form
            .message(saved, &cx.clock().zone)
            .filter(|_| self.enabled);
        if message.is_none() && saved.enabled == self.enabled {
            return window.close_dialog(cx);
        }
        let input = VacationUpdateInput {
            enabled: self.enabled,
            expected_state: saved.state.clone(),
            mailbox: self.mailbox.clone(),
            message,
        };
        cx.call_in::<VacationUpdate>(window, input, |this, answer, window, cx| match answer {
            Ok(_) => window.close_dialog(cx),
            Err(error) => {
                this.problem = Some(cx.problem(&error));
                if is_stale(&error) {
                    this.read(window, cx);
                }
                cx.notify();
            }
        });
    }
}
impl Render for Vacation {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let saved = match &self.saved {
            Loaded::Waiting => return column().child(waiting(cx)),
            Loaded::Failed(error) => {
                let again = cx.listener(|this: &mut Self, _, window, cx| this.read(window, cx));
                return column().child(failed(error, again, cx));
            }
            Loaded::Ready(saved) => saved,
        };
        let filtered = saved.restriction.as_deref() == Some("active_filter");
        let restricted = saved.restriction.as_ref().map(|_| {
            banner(
                "info",
                cx.text(if filtered {
                    "mail.vacation.filter"
                } else {
                    "mail.vacation.rich"
                }),
                cx,
            )
        });
        let fixed = !self.enabled || saved.restriction.is_some();
        let turn = RadioGroup::vertical("vacation")
            .selected_index(Some(usize::from(self.enabled)))
            .child(
                Radio::new("vacation-off")
                    .label(cx.text("mail.vacation.off"))
                    .named("vacation-off"),
            )
            .child(
                Radio::new("vacation-on")
                    .label(cx.text("mail.vacation.on"))
                    .named("vacation-on"),
            )
            .disabled(filtered)
            .on_click(cx.listener(|this, at: &usize, _, cx| {
                this.enabled = *at == 1;
                cx.notify();
            }));
        let zone = cx.clock().zone.iana_name().unwrap_or("UTC").to_owned();
        let day = |name: &str, label: &str, state: &Entity<DatePickerState>| {
            let picker = DatePicker::new(state).cleanable(true).disabled(fixed);
            let picker = div().relative().w(px(200.)).child(picker).named(name);
            field(cx.text(label), picker, cx)
        };
        let days = row()
            .gap(px(16.))
            .child(day("vacation-first", "mail.vacation.first", &self.first))
            .child(day("vacation-last", "mail.vacation.last", &self.last));
        let subject = div()
            .relative()
            .child(Input::new(&self.subject).off(fixed, cx));
        let text = div()
            .relative()
            .child(Textarea::new(&self.text).h(px(100.)).off(fixed, cx));
        let mailbox = [("mailbox", (&self.mailbox).into())];
        column()
            .gap(px(12.))
            .child(quiet(cx.text_with("mail.vacation.recipient", &mailbox), cx))
            .children(restricted)
            .child(div().relative().child(turn).named("vacation"))
            .child(days)
            .child(quiet(
                cx.text_with("mail.vacation.zone", &[("zone", (&zone).into())]),
                cx,
            ))
            .child(field(
                cx.text("mail.web.subject"),
                subject.named("vacation-subject"),
                cx,
            ))
            .child(field(
                cx.text("mail.vacation.message"),
                text.named("vacation-text"),
                cx,
            ))
            .children(wrong(self.problem.clone(), cx))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_day_is_within_the_time_away() {
        let zone = TimeZone::get("Asia/Shanghai").unwrap();
        let mut saved = VacationGetOutput {
            start: Some("2027-01-04T01:30:00Z".into()),
            ..Default::default()
        };
        let mut form = Form::of(&saved, &zone);
        assert_eq!(form.first, Some(Date::constant(2027, 1, 4)));
        assert_eq!(form.message(&saved, &zone), None);
        form.last = Some(Date::constant(2027, 1, 8));
        let message = form.message(&saved, &zone).unwrap();
        // The beginning keeps the minute a program gave it.
        assert_eq!(message.start, saved.start);
        assert_eq!(message.end.as_deref(), Some("2027-01-08T16:00:00Z"));
        saved.end = message.end;
        assert_eq!(Form::of(&saved, &zone).last, form.last);
    }
}
