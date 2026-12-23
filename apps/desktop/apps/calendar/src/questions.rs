//! What a booking page asks of who books, and when it reminds them.

use crate::{choice::choice, schedule::Schedule, words::offer};
use gpui::{AppContext, Context, Div, SharedString, Window, div, prelude::*, px};
use gpui_component::{
    Disableable, Sizable,
    button::Button,
    checkbox::Checkbox,
    input::{Input, InputState},
};
use ows_ui::{
    Named, Paints, Words,
    parts::{Ask, column, field, icon_button, quiet, row},
};
use serde::{Deserialize, Serialize};

const MOST_QUESTIONS: usize = 10;
const MOST_REMINDERS: usize = 5;
/// The reminders that are offered, in minutes before, and in which order more are added.
const LEADS: [i64; 7] = [0, 5, 10, 15, 30, 60, 1440];
const NEXT: [i64; 5] = [1440, 10, 60, 30, 5];
/// The units a time before is counted in, and the longest one: four weeks.
const UNITS: [(i64, &str); 4] = [
    (1, "calendar.schedule.minuteUnit"),
    (60, "calendar.schedule.hourUnit"),
    (1440, "calendar.schedule.dayUnit"),
    (10_080, "calendar.schedule.weekUnit"),
];
const LONGEST_LEAD: i64 = 40_320;

/// A question, as the server keeps it.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct Asked {
    pub id: String,
    pub label: String,
    pub required: bool,
    #[serde(rename = "type")]
    pub kind: String,
}

fn unit_of(minutes: i64) -> i64 {
    let mut units = UNITS.iter().rev().map(|(unit, _)| *unit);
    units
        .find(|unit| minutes > 0 && minutes % unit == 0)
        .unwrap_or(1)
}
pub fn length_text(minutes: i64, cx: &gpui::App) -> SharedString {
    let unit = unit_of(minutes);
    let id = match unit {
        10_080 => "calendar.schedule.weeks",
        1440 => "calendar.schedule.days",
        60 => "calendar.schedule.hours",
        _ => "calendar.schedule.minutes",
    };
    cx.text_with(id, &[("count", (minutes / unit).into())])
}
fn before_text(minutes: i64, cx: &gpui::App) -> SharedString {
    if minutes == 0 {
        return cx.text("calendar.schedule.atStart");
    }
    let time = length_text(minutes, cx);
    cx.text_with(
        "calendar.schedule.before",
        &[("time", time.as_ref().into())],
    )
}

impl Schedule {
    pub(crate) fn draw_questions(&self, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let usual = [
            "calendar.booking.first",
            "calendar.booking.last",
            "calendar.booking.email",
        ];
        let usual = usual.map(|id| {
            let text = cx.text(id);
            div()
                .px(px(10.))
                .py(px(4.))
                .rounded_full()
                .bg(paint.surface_container)
                .child(format!("{text}*"))
        });
        let rows: Vec<_> = self
            .questions
            .iter()
            .enumerate()
            .map(|(at, one)| {
                let label = if one.kind == "phone" {
                    cx.text("calendar.schedule.phone")
                } else {
                    one.label.clone().into()
                };
                let text = if one.required {
                    format!("{label}*")
                } else {
                    label.to_string()
                };
                let remove = [("label", label.as_ref().into())];
                row()
                    .gap(px(4.))
                    .child(
                        Button::new(("question", at))
                            .outline()
                            .small()
                            .label(text)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.ask_question(Some(at), window, cx);
                            }))
                            .named(format!("question {label}")),
                    )
                    .child(
                        icon_button(
                            ("remove-question", at),
                            "close",
                            cx.text_with("calendar.schedule.removeQuestion", &remove),
                        )
                        .xsmall()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.questions.remove(at);
                            cx.notify();
                        }))
                        .named(format!("remove-question {label}")),
                    )
            })
            .collect();
        column()
            .gap(px(8.))
            .child(row().flex_wrap().gap(px(6.)).children(usual))
            .children(rows)
            .child(quiet(
                format!("* {}", cx.text("calendar.schedule.required")),
                cx,
            ))
            .child(
                row().child(
                    offer("add-question", "add", cx.text("calendar.schedule.addItem"))
                        .disabled(self.questions.len() >= MOST_QUESTIONS)
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.ask_question(None, window, cx);
                        }))
                        .named("add-question"),
                ),
            )
    }

    fn ask_question(&mut self, at: Option<usize>, window: &mut Window, cx: &mut Context<Self>) {
        let old = at.and_then(|at| self.questions.get(at).cloned());
        let others = self.questions.iter().enumerate();
        let has_phone = others
            .into_iter()
            .any(|(other, one)| Some(other) != at && one.kind == "phone");
        let new = old.is_none();
        let one = old.unwrap_or_else(|| Asked {
            id: format!("question-{}", jiff::Timestamp::now().as_nanosecond()),
            kind: if has_phone { "text" } else { "phone" }.into(),
            ..Default::default()
        });
        let hint = cx.text("calendar.schedule.question");
        let label = one.label.clone();
        let label = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(hint)
                .default_value(label)
        });
        let draft = cx.new(|_| one);
        let (this, asked, written) = (cx.entity(), draft.clone(), label.clone());
        let (title, action) = if new {
            ("calendar.schedule.addItem", "calendar.schedule.add")
        } else {
            ("calendar.schedule.editItem", "calendar.save")
        };
        Ask::new(cx.text(title), cx.text(action)).width(420.).open(
            move |_, cx| {
                let one = draft.read(cx).clone();
                let mut kinds = vec![("text".to_owned(), cx.text("calendar.schedule.customItem"))];
                if !has_phone {
                    kinds.insert(0, ("phone".into(), cx.text("calendar.schedule.phone")));
                }
                let (chosen, marked) = (draft.clone(), draft.clone());
                let kind = choice(
                    "question-kind",
                    cx.text("calendar.schedule.itemType"),
                    kinds,
                    &one.kind,
                    true,
                    move |kind, _, cx| {
                        chosen.update(cx, |one, cx| {
                            one.kind = kind;
                            cx.notify();
                        });
                    },
                );
                let text = (one.kind == "text").then(|| {
                    div()
                        .relative()
                        .child(Input::new(&label))
                        .named("question-label")
                });
                column()
                    .gap(px(14.))
                    .child(row().child(kind))
                    .children(text)
                    .child(
                        div()
                            .relative()
                            .child(
                                Checkbox::new("question-required")
                                    .checked(one.required)
                                    .label(cx.text("calendar.schedule.required"))
                                    .on_change(move |on: &bool, _, cx| {
                                        marked.update(cx, |one, cx| {
                                            one.required = *on;
                                            cx.notify();
                                        });
                                    }),
                            )
                            .named("question-required"),
                    )
                    .into_any_element()
            },
            move |window, cx| {
                let mut one = asked.read(cx).clone();
                one.label = if one.kind == "phone" {
                    cx.text("calendar.schedule.phone").to_string()
                } else {
                    written.read(cx).value().trim().to_owned()
                };
                if one.label.is_empty() {
                    written.update(cx, |label, cx| label.focus(window, cx));
                    return false;
                }
                this.update(cx, |this, cx| {
                    match at.and_then(|at| this.questions.get_mut(at)) {
                        Some(old) => *old = one,
                        None => this.questions.push(one),
                    }
                    cx.notify();
                });
                true
            },
            window,
            cx,
        );
    }

    pub(crate) fn draw_reminders(&self, cx: &mut Context<Self>) -> Div {
        let on = !self.reminders.is_empty();
        let rows: Vec<_> = self
            .reminders
            .iter()
            .enumerate()
            .map(|(at, lead)| {
                let taken = |minutes: &i64| minutes == lead || !self.reminders.contains(minutes);
                let mut leads: Vec<_> = LEADS.into_iter().filter(taken).collect();
                if !leads.contains(lead) {
                    leads.push(*lead);
                }
                let options = leads.into_iter();
                let mut options: Vec<_> = options
                    .map(|minutes| (Some(minutes), before_text(minutes, cx)))
                    .collect();
                options.push((None, cx.text("calendar.schedule.customReminderOption")));
                let (this, chosen) = (cx.entity(), Some(*lead));
                let label = [("count", (at + 1).into())];
                let choice = choice(
                    format!("lead {at}"),
                    cx.text_with("calendar.schedule.reminderTime", &label),
                    options,
                    &chosen,
                    true,
                    move |lead, window, cx| {
                        this.update(cx, |this, cx| match lead {
                            Some(lead) => {
                                this.reminders[at] = lead;
                                cx.notify();
                            }
                            None => this.ask_lead(at, window, cx),
                        });
                    },
                );
                let remove = icon_button(
                    ("remove-lead", at),
                    "close",
                    cx.text("calendar.schedule.removeReminder"),
                );
                row()
                    .gap(px(4.))
                    .child(choice)
                    .children((self.reminders.len() > 1).then(|| {
                        remove
                            .xsmall()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.reminders.remove(at);
                                cx.notify();
                            }))
                            .named(format!("remove-lead {at}"))
                    }))
            })
            .collect();
        let more = (on && self.reminders.len() < MOST_REMINDERS).then(|| {
            row().child(
                offer("add-lead", "add", cx.text("calendar.schedule.addReminder"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        let next = NEXT.iter().find(|one| !this.reminders.contains(one));
                        this.reminders.extend(next);
                        cx.notify();
                    }))
                    .named("add-lead"),
            )
        });
        column()
            .gap(px(8.))
            .child(
                div()
                    .relative()
                    .child(
                        Checkbox::new("remind")
                            .checked(on)
                            .label(cx.text("calendar.schedule.emailReminder"))
                            .on_change(cx.listener(|this, on: &bool, _, cx| {
                                this.reminders = if *on { vec![1440] } else { vec![] };
                                cx.notify();
                            })),
                    )
                    .named("remind"),
            )
            .child(quiet(cx.text("calendar.schedule.reminderHint"), cx))
            .children(rows)
            .children(more)
    }

    /// A reminder at a time that is not among those offered.
    fn ask_lead(&mut self, at: usize, window: &mut Window, cx: &mut Context<Self>) {
        let old = self.reminders[at];
        let unit = cx.new(|_| unit_of(old));
        let amount = (old / unit_of(old)).to_string();
        let amount = cx.new(|cx| InputState::new(window, cx).default_value(amount));
        let problem = cx.new(|_| None::<SharedString>);
        let (this, counted, written, wrong) =
            (cx.entity(), unit.clone(), amount.clone(), problem.clone());
        Ask::new(
            cx.text("calendar.schedule.customReminder"),
            cx.text("calendar.done"),
        )
        .width(420.)
        .open(
            move |_, cx| {
                let turned = unit.clone();
                let units = UNITS.map(|(unit, id)| (unit, cx.text(id)));
                let units = choice(
                    "lead-unit",
                    cx.text("calendar.schedule.unit"),
                    units.into(),
                    unit.read(cx),
                    true,
                    move |unit, _, cx| {
                        turned.update(cx, |one, cx| {
                            *one = unit;
                            cx.notify();
                        });
                    },
                );
                let amount = div()
                    .relative()
                    .w(px(100.))
                    .child(Input::new(&amount))
                    .named("lead-amount");
                column()
                    .gap(px(10.))
                    .child(field(
                        cx.text("calendar.schedule.amount"),
                        row().gap(px(8.)).child(amount).child(units),
                        cx,
                    ))
                    .children(crate::dialogs::problem_text(problem.read(cx).as_ref(), cx))
                    .into_any_element()
            },
            move |window, cx| {
                let amount = written.read(cx).value().trim().parse::<i64>().ok();
                let minutes = amount.map(|amount| amount * *counted.read(cx));
                let minutes = minutes.filter(|minutes| (0..=LONGEST_LEAD).contains(minutes));
                let taken = this.read(cx).reminders.iter().enumerate();
                let taken = taken
                    .into_iter()
                    .any(|(other, one)| other != at && Some(*one) == minutes);
                let text = match minutes {
                    Some(minutes) if !taken => {
                        this.update(cx, |this, cx| {
                            this.reminders[at] = minutes;
                            cx.notify();
                        });
                        return true;
                    }
                    Some(_) => "calendar.schedule.duplicateReminder",
                    None => "calendar.schedule.invalidReminder",
                };
                let text = cx.text(text);
                wrong.update(cx, |wrong, _| *wrong = Some(text));
                window.refresh();
                false
            },
            window,
            cx,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::unit_of;

    #[test]
    fn a_time_is_counted_in_its_largest_unit() {
        assert_eq!(
            [0, 5, 60, 90, 1440, 10_080].map(unit_of),
            [1, 1, 60, 1, 1440, 10_080]
        );
    }
}
