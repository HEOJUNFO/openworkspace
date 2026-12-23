//! Draws the form of a booking page, with the week it makes beside it.

use crate::{
    choice::choice,
    dialogs::problem_text,
    periods::{WORKDAY, another},
    questions::length_text,
    schedule::{DURATIONS, Schedule},
    times::line,
};
use gpui::{
    AnyElement, App, Context, Div, Entity, FontWeight, Render, SharedString, Window, div,
    prelude::*, px,
};
use gpui_component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
    checkbox::Checkbox,
    date_picker::DatePicker,
    input::{Input, InputState},
    scroll::ScrollableElement,
    select::Select,
};
use jiff::civil::Weekday;
use ows_ui::{
    Named, Paints, When, Words, Workspace,
    parts::{column, field, icon_button, main_head, quiet, row},
};
use std::collections::BTreeSet;

/// A part of the form: what it is about, and a sentence that explains it.
fn part(icon: &str, title: &str, hint: SharedString, body: impl IntoElement, cx: &App) -> Div {
    line(
        icon,
        column()
            .gap(px(8.))
            .child(
                column()
                    .child(div().font_weight(FontWeight::MEDIUM).child(cx.text(title)))
                    .children((!hint.is_empty()).then(|| quiet(hint, cx))),
            )
            .child(body),
        cx,
    )
}
fn number(name: &'static str, label: &str, input: &Entity<InputState>, cx: &App) -> Div {
    field(
        cx.text(label),
        div()
            .relative()
            .w(px(120.))
            .child(Input::new(input))
            .named(name),
        cx,
    )
}

impl Schedule {
    fn draw_duration(&self, cx: &mut Context<Self>) -> Div {
        let mut options: Vec<_> = DURATIONS
            .iter()
            .map(|minutes| (Some(*minutes), length_text(*minutes, cx)))
            .collect();
        options.push((None, cx.text("calendar.schedule.custom")));
        let chosen = (!self.own_duration).then_some(self.duration);
        let this = cx.entity();
        let choice = choice(
            "duration",
            cx.text("calendar.schedule.durationTitle"),
            options,
            &chosen,
            true,
            move |minutes, window, cx| {
                this.update(cx, |this, cx| {
                    this.own_duration = minutes.is_none();
                    this.duration = minutes.unwrap_or(this.duration);
                    let text = this.duration.to_string();
                    this.duration_field
                        .update(cx, |field, cx| field.set_value(text, window, cx));
                    this.show_hours(cx);
                });
            },
        );
        let own = self.own_duration.then(|| {
            div()
                .relative()
                .w(px(90.))
                .child(Input::new(&self.duration_field).small())
                .named("own-duration")
        });
        part(
            "schedule",
            "calendar.schedule.durationTitle",
            cx.text("calendar.schedule.durationHint"),
            row().gap(px(8.)).child(choice).children(own),
            cx,
        )
    }

    /// The periods of one day, with one more and one less.
    fn draw_periods(
        &self,
        name: String,
        periods: &[Entity<crate::periods::Period>],
        take: impl Fn(&mut Self) -> Option<&mut Vec<Entity<crate::periods::Period>>> + Clone + 'static,
        copy: Option<usize>,
        cx: &mut Context<Self>,
    ) -> Div {
        let values: Vec<_> = periods.iter().map(|one| one.read(cx).value()).collect();
        let next = another(&values);
        let more = {
            let take = take.clone();
            icon_button(
                SharedString::from(format!("add {name}")),
                "add",
                cx.text("calendar.schedule.addPeriod"),
            )
            .xsmall()
            .disabled(next.is_none())
            .on_click(cx.listener(move |this, _, window, cx| {
                let period = this.period(next.unwrap_or(WORKDAY), window, cx);
                if let Some(periods) = take(this) {
                    periods.push(period);
                }
                this.show_hours(cx);
            }))
            .named(format!("add {name}"))
        };
        if periods.is_empty() {
            return row()
                .gap(px(6.))
                .h(px(28.))
                .child(quiet(cx.text("calendar.schedule.unavailable"), cx))
                .child(more);
        }
        let last = periods.len() - 1;
        let mut more = Some(more);
        let rows: Vec<_> = periods
            .iter()
            .enumerate()
            .map(|(at, period)| {
                let take = take.clone();
                let copied = copy.filter(|_| at == 0).map(|day| {
                    icon_button(
                        ("copy", day),
                        "content_copy",
                        cx.text("calendar.schedule.copyHours"),
                    )
                    .xsmall()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let open = this.copying.as_ref().map(|(day, _)| *day);
                        this.copying = (open != Some(day)).then(|| (day, BTreeSet::new()));
                        cx.notify();
                    }))
                    .named(format!("copy-hours {day}"))
                });
                row()
                    .relative()
                    .gap(px(4.))
                    .child(period.clone())
                    .child(
                        icon_button(
                            SharedString::from(format!("remove {name} {at}")),
                            "close",
                            cx.text("calendar.schedule.removePeriod"),
                        )
                        .xsmall()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Some(periods) = take(this) {
                                periods.remove(at);
                            }
                            this.show_hours(cx);
                        }))
                        .named(format!("remove {name} {at}")),
                    )
                    .children(if at == last { more.take() } else { None })
                    .children(copied)
                    .named(format!("period {name} {at}"))
            })
            .collect();
        column().gap(px(4.)).children(rows)
    }

    fn draw_week(&self, cx: &mut Context<Self>) -> Div {
        let clock = cx.clock();
        let names: Vec<_> = (0..7)
            .map(|day| {
                let weekday = Weekday::from_monday_zero_offset(day).unwrap_or(Weekday::Monday);
                clock.weekday(weekday, false)
            })
            .collect();
        let days: Vec<_> = (0..7)
            .map(|day| {
                let periods = self.draw_periods(
                    format!("day {day}"),
                    &self.week[day],
                    move |this| this.week.get_mut(day),
                    Some(day),
                    cx,
                );
                let copying = self.copying.as_ref().filter(|(from, _)| *from == day);
                let copying = copying.map(|(_, to)| self.draw_copy(day, to, &names, cx));
                column()
                    .child(
                        row()
                            .items_start()
                            .gap(px(8.))
                            .child(
                                div()
                                    .w(px(44.))
                                    .flex_none()
                                    .pt(px(5.))
                                    .child(names[day].clone()),
                            )
                            .child(periods),
                    )
                    .children(copying)
            })
            .collect();
        let zone = field(
            cx.text("calendar.timeZone"),
            div()
                .relative()
                .w(px(260.))
                .child(Select::new(&self.zone).small())
                .named("schedule-zone"),
            cx,
        );
        part(
            "calendar_month",
            "calendar.schedule.availability",
            cx.text("calendar.schedule.weeklyHint"),
            column().gap(px(8.)).children(days).child(zone),
            cx,
        )
    }
    fn draw_copy(
        &self,
        from: usize,
        to: &BTreeSet<usize>,
        names: &[String],
        cx: &mut Context<Self>,
    ) -> Div {
        let paint = cx.paint();
        let days: Vec<_> = (0..7)
            .filter(|day| *day != from)
            .map(|day| {
                div()
                    .relative()
                    .child(
                        Checkbox::new(("copy-to", day))
                            .checked(to.contains(&day))
                            .label(names[day].clone())
                            .on_change(cx.listener(move |this, on: &bool, _, cx| {
                                if let Some((_, to)) = &mut this.copying {
                                    if *on {
                                        to.insert(day);
                                    } else {
                                        to.remove(&day);
                                    }
                                }
                                cx.notify();
                            })),
                    )
                    .named(format!("copy-to {day}"))
            })
            .collect();
        column()
            .relative()
            .my(px(6.))
            .p(px(12.))
            .gap(px(8.))
            .rounded(px(10.))
            .bg(paint.surface_container)
            .child(cx.text("calendar.schedule.copyHours"))
            .child(row().flex_wrap().gap(px(12.)).children(days))
            .child(
                row()
                    .justify_end()
                    .gap(px(8.))
                    .child(
                        Button::new("copy-cancel")
                            .ghost()
                            .small()
                            .label(cx.text("calendar.cancel"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.copying = None;
                                cx.notify();
                            }))
                            .named("copy-cancel"),
                    )
                    .child(
                        Button::new("copy-apply")
                            .primary()
                            .small()
                            .disabled(to.is_empty())
                            .label(cx.text("calendar.schedule.apply"))
                            .on_click(
                                cx.listener(|this, _, window, cx| this.copy_hours(window, cx)),
                            )
                            .named("copy-apply"),
                    ),
            )
            .named("copying")
    }

    fn draw_own_days(&self, cx: &mut Context<Self>) -> Div {
        let clock = cx.clock().clone();
        let days: Vec<_> = self
            .own_days
            .iter()
            .map(|(day, periods)| {
                let day = *day;
                let periods = self.draw_periods(
                    day.to_string(),
                    periods,
                    move |this| {
                        let mut days = this.own_days.iter_mut();
                        days.find(|(one, _)| *one == day)
                            .map(|(_, periods)| periods)
                    },
                    None,
                    cx,
                );
                row()
                    .relative()
                    .items_start()
                    .gap(px(8.))
                    .child(
                        div()
                            .w(px(110.))
                            .flex_none()
                            .pt(px(5.))
                            .child(clock.date_of(day)),
                    )
                    .child(div().flex_1().child(periods))
                    .child(
                        icon_button(
                            SharedString::from(format!("restore {day}")),
                            "undo",
                            cx.text("calendar.schedule.restoreHours"),
                        )
                        .xsmall()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.own_days.retain(|(one, _)| *one != day);
                            this.show_hours(cx);
                        }))
                        .named(format!("restore {day}")),
                    )
                    .named(format!("own-day {day}"))
            })
            .collect();
        let add = div()
            .relative()
            .w(px(260.))
            .child(
                DatePicker::new(&self.another_day)
                    .small()
                    .placeholder(cx.text("calendar.schedule.adjustDate")),
            )
            .named("adjust-date");
        part(
            "event_available",
            "calendar.schedule.adjusted",
            cx.text("calendar.schedule.adjustHint"),
            column().gap(px(8.)).children(days).child(add),
            cx,
        )
    }

    fn draw_guest_part(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let this = cx.entity();
        let mut ways = vec![(false, cx.text("calendar.schedule.noMeet"))];
        if Workspace::of(cx).has("meet") || self.meet {
            ways.insert(0, (true, cx.text("calendar.schedule.meet")));
        }
        let meet = choice(
            "conferencing",
            cx.text("calendar.schedule.conferencing"),
            ways,
            &self.meet,
            true,
            move |meet, _, cx| {
                this.update(cx, |this, cx| {
                    this.meet = meet;
                    cx.notify();
                });
            },
        );
        let this = cx.entity();
        let mail = choice(
            "confirmation",
            cx.text("calendar.schedule.mail"),
            vec![
                (false, cx.text("calendar.schedule.text")),
                (true, cx.text("calendar.schedule.invite")),
            ],
            &self.invite,
            true,
            move |invite, _, cx| {
                this.update(cx, |this, cx| {
                    this.invite = invite;
                    cx.notify();
                });
            },
        );
        let host = div()
            .relative()
            .max_w(px(360.))
            .child(Input::new(&self.host))
            .named("host-name");
        let description = div()
            .relative()
            .child(self.description.clone())
            .named("schedule-description");
        let nothing = SharedString::default;
        vec![
            part("person", "calendar.schedule.identity", nothing(), host, cx).into_any_element(),
            part(
                "videocam",
                "calendar.schedule.conferencing",
                cx.text("calendar.schedule.meetingHint"),
                row().child(meet),
                cx,
            )
            .into_any_element(),
            part(
                "notes",
                "calendar.schedule.description",
                cx.text("calendar.schedule.descriptionHint"),
                description,
                cx,
            )
            .into_any_element(),
            part(
                "group",
                "calendar.schedule.form",
                nothing(),
                self.draw_questions(cx),
                cx,
            )
            .into_any_element(),
            part(
                "mail",
                "calendar.schedule.confirmations",
                nothing(),
                column()
                    .gap(px(12.))
                    .child(row().child(mail))
                    .child(self.draw_reminders(cx)),
                cx,
            )
            .into_any_element(),
        ]
    }
}

impl Render for Schedule {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let public = self
            .schedule
            .as_ref()
            .is_some_and(|one| one.public_id.is_some());
        let head = main_head(cx)
            .child(
                icon_button("schedule-close", "close", cx.text("calendar.close"))
                    .on_click(cx.listener(|this, _, window, cx| this.leave(window, cx)))
                    .named("schedule-close"),
            )
            .child(
                div()
                    .relative()
                    .flex_1()
                    .child(Input::new(&self.title).large().appearance(false))
                    .named("schedule-title"),
            )
            .child(
                Button::new("save-schedule")
                    .primary()
                    .loading(self.sending)
                    .label(cx.text(if public {
                        "calendar.schedule.savePublic"
                    } else {
                        "calendar.schedule.saveDraft"
                    }))
                    .on_click(cx.listener(|this, _, window, cx| this.save(window, cx)))
                    .named("save-schedule"),
            );
        let calendar = (self.calendars.len() > 1).then(|| {
            let choice = self.calendar_choice(cx);
            part(
                "event",
                "calendar.calendar",
                SharedString::default(),
                row().child(choice),
                cx,
            )
        });
        let range = part(
            "event_upcoming",
            "calendar.schedule.range",
            SharedString::default(),
            row()
                .items_start()
                .gap(px(16.))
                .child(number(
                    "advance",
                    "calendar.schedule.advance",
                    &self.advance,
                    cx,
                ))
                .child(number("notice", "calendar.schedule.lead", &self.lead, cx)),
            cx,
        );
        let limits = part(
            "tune",
            "calendar.schedule.limits",
            SharedString::default(),
            row()
                .items_start()
                .gap(px(16.))
                .child(number(
                    "buffer",
                    "calendar.schedule.buffer",
                    &self.buffer,
                    cx,
                ))
                .child(number("limit", "calendar.schedule.limit", &self.limit, cx)),
            cx,
        );
        let body = column()
            .p(px(20.))
            .gap(px(22.))
            .children(problem_text(self.problem.as_ref(), cx))
            .child(self.draw_duration(cx))
            .child(self.draw_week(cx))
            .child(range)
            .child(self.draw_own_days(cx))
            .child(limits)
            .children(calendar)
            .children(self.draw_guest_part(cx));
        column()
            .id("schedule-form")
            .relative()
            .size_full()
            .text_size(px(13.))
            .bg(paint.surface)
            .child(head)
            .child(
                row()
                    .flex_1()
                    .min_h_0()
                    .items_stretch()
                    .child(
                        div()
                            .relative()
                            .w(px(470.))
                            .flex_none()
                            .h_full()
                            .border_r_1()
                            .border_color(paint.outline_variant)
                            .child(
                                div()
                                    .id("schedule-body")
                                    .size_full()
                                    .overflow_y_scroll()
                                    .track_scroll(&self.scroll)
                                    .child(body),
                            )
                            .vertical_scrollbar(&self.scroll)
                            .named("schedule-body"),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .child(self.preview.clone()),
                    ),
            )
            .named("schedule-form")
    }
}
