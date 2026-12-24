//! Do not disturb: nothing pops up until a time the person chooses, and nothing is lost. A focus time of the calendar
//! does the same by itself. The menu of the person's account and the notifications app both offer it. The page's are `modules/notifications/client/WorkspacePause.tsx` and
//! `platform/client-core/src/ui/DoNotDisturb.tsx`.

use crate::{
    Calls, Named, Paints, When, Words, Workspace,
    parts::{Ask, column, quiet, row},
    pick::{date_field, time_button},
    when::Clock,
};
use gpui::{
    App, Context, Entity, EntityId, Global, Render, SharedString, Task, Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, Sizable, WindowExt,
    button::Button,
    date_picker::{DatePicker, DatePickerState},
    radio::{Radio, RadioGroup},
};
use jiff::civil::{Date, Time};
use ows_api::notifications::{
    AttentionPreferencesGet, AttentionPreferencesGetInput, AttentionPreferencesUpdate,
    AttentionPreferencesUpdateInput,
};
use std::time::Duration;

const MINUTE: i64 = 60_000;
/// What is offered where the server names no lengths: half an hour, one, two, four and eight hours, and a day.
const LENGTHS: [i64; 6] = [30, 60, 120, 240, 480, 1440];

/// Until when nothing pops up, by the person's word and by their calendar.
pub struct Quiet {
    pub manual: Option<i64>,
    pub focus: Option<i64>,
    lengths: Vec<i64>,
    /// Waits for the end, so that whoever shows it hears of it.
    ends: Option<Task<()>>,
}
/// The one of the workspace that is open; another workspace has another one.
struct Kept(EntityId, Entity<Quiet>);
impl Global for Kept {}

impl Quiet {
    pub fn of(cx: &mut App) -> Entity<Self> {
        let hub = Workspace::hub(cx).entity_id();
        let kept = cx.try_global::<Kept>().filter(|kept| kept.0 == hub);
        if let Some(kept) = kept {
            return kept.1.clone();
        }
        let quiet = cx.new(|cx| {
            let mut this = Self {
                manual: None,
                focus: None,
                lengths: LENGTHS.into(),
                ends: None,
            };
            this.read(cx);
            this
        });
        cx.set_global(Kept(hub, quiet.clone()));
        quiet
    }
    /// Asks the workspace again, such as before it is shown.
    pub fn read(&mut self, cx: &mut Context<Self>) {
        if !Workspace::of(cx).has("notifications") {
            return;
        }
        let input = AttentionPreferencesGetInput::default();
        cx.read::<AttentionPreferencesGet>("", input, |this, answer, cx| {
            if let Ok(answer) = answer {
                this.lengths = answer.pause_minutes.unwrap_or_else(|| LENGTHS.into());
                this.heard(answer.paused_until, answer.focus_until, cx);
            }
        });
    }
    /// What the server says of it, with whatever else it was asked.
    pub fn heard(&mut self, manual: Option<f64>, focus: Option<f64>, cx: &mut Context<Self>) {
        let (manual, focus) = (manual.map(|at| at as i64), focus.map(|at| at as i64));
        if (manual, focus) != (self.manual, self.focus) {
            (self.manual, self.focus) = (manual, focus);
            let clock = cx.clock();
            let left = self.until(clock).map(|until| until - now(clock));
            self.ends = left.map(|left| {
                let left = Duration::from_millis(left.unsigned_abs() + 1);
                cx.spawn(async move |this, cx| {
                    cx.background_executor().timer(left).await;
                    let _ = this.update(cx, |_, cx| cx.notify());
                })
            });
            cx.notify();
        }
    }
    pub fn until(&self, clock: &Clock) -> Option<i64> {
        let now = now(clock);
        self.manual.max(self.focus).filter(|until| *until > now)
    }
}
fn now(clock: &Clock) -> i64 {
    clock.now().timestamp().as_millisecond()
}

/// Asks until when.
pub fn ask(window: &mut Window, cx: &mut App) {
    let kept = Quiet::of(cx);
    kept.update(cx, |kept, cx| kept.read(cx));
    let view = cx.new(|cx| Asking::new(kept.clone(), window, cx));
    let on = kept.read(cx).manual.is_some_and(|at| at > now(cx.clock()));
    let action = if on {
        "ui.quiet.update"
    } else {
        "ui.quiet.start"
    };
    let shown = view.clone();
    Ask::new(cx.text("ui.quiet"), cx.text(action))
        .width(460.)
        .open(
            move |_, _| shown.clone().into_any_element(),
            move |window, cx| {
                view.update(cx, |view, cx| view.agree(window, cx));
                false
            },
            window,
            cx,
        );
}

struct Asking {
    kept: Entity<Quiet>,
    /// Which of the lengths, or the one after them: a time of its own.
    chosen: Option<usize>,
    date: Entity<DatePickerState>,
    time: Option<Time>,
    busy: bool,
    problem: Option<SharedString>,
}

/// The one moment a clock on the wall shows a time, or none where it shows it twice or never.
fn moment(clock: &Clock, date: Date, time: Time) -> Option<i64> {
    let at = date.to_datetime(time);
    let at = clock.zone.to_ambiguous_timestamp(at).unambiguous().ok()?;
    Some(at.as_millisecond())
}

impl Asking {
    fn new(kept: Entity<Quiet>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let clock = cx.clock().clone();
        let next = clock.now();
        let hour = Time::constant(next.hour(), 0, 0, 0);
        let (date, time) = match next.hour() {
            23 => (
                next.date().tomorrow().unwrap_or(next.date()),
                Time::midnight(),
            ),
            _ => (next.date(), hour.saturating_add(jiff::Span::new().hours(1))),
        };
        let date = date_field(Some(date), window, cx);
        cx.observe(&kept, |_, _, cx| cx.notify()).detach();
        let on = kept.read(cx).manual.is_some_and(|at| at > now(&clock));
        Self {
            kept,
            chosen: (!on).then_some(0),
            date,
            time: Some(time),
            busy: false,
            problem: None,
        }
    }

    fn agree(&mut self, window: &Window, cx: &mut Context<Self>) {
        let Some(chosen) = self.chosen else {
            return;
        };
        let clock = cx.clock().clone();
        let now = now(&clock);
        let length = self.kept.read(cx).lengths.get(chosen).copied();
        let until = match length {
            Some(minutes) => Some(now + minutes * MINUTE),
            None => {
                let date = self.date.read(cx).date().start();
                date.zip(self.time)
                    .and_then(|(date, time)| moment(&clock, date, time))
            }
        };
        match until.filter(|until| *until > now) {
            Some(until) => self.save(Some(until), window, cx),
            None => {
                self.problem = Some(cx.text("ui.quiet.invalid"));
                cx.notify();
            }
        }
    }
    fn save(&mut self, until: Option<i64>, window: &Window, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        (self.busy, self.problem) = (true, None);
        let input = AttentionPreferencesUpdateInput {
            paused_until: Some(until),
            ..Default::default()
        };
        cx.call_in::<AttentionPreferencesUpdate>(window, input, |this, answer, window, cx| {
            this.busy = false;
            match answer {
                Ok(answer) => {
                    this.kept.update(cx, |kept, cx| {
                        kept.heard(answer.paused_until, answer.focus_until, cx);
                    });
                    window.close_dialog(cx);
                }
                Err(error) => this.problem = Some(cx.problem(&error)),
            }
            cx.notify();
        });
        cx.notify();
    }
}

impl Render for Asking {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let clock = cx.clock().clone();
        let now = now(&clock);
        let kept = self.kept.read(cx);
        let running = |until: Option<i64>| until.filter(|until| *until > now);
        let (manual, focus) = (running(kept.manual), running(kept.focus));
        let lengths = kept.lengths.clone();
        let say = |id: &str, at: i64, cx: &App| {
            cx.text_with(id, &[("time", moment_text(&clock, at).into())])
        };
        let lead = match (manual, focus) {
            (Some(until), Some(_)) => Some(say("ui.quiet.manual", until, cx)),
            (Some(until), None) => Some(say("ui.quiet.active", until, cx)),
            (None, None) => Some(cx.text("ui.quiet.hint")),
            (None, Some(_)) => None,
        };
        let focus = focus.map(|until| say("ui.quiet.focus", until, cx));
        let resume = manual.map(|_| {
            let label = if focus.is_some() {
                "ui.quiet.endManual"
            } else {
                "ui.quiet.resume"
            };
            Button::new("resume")
                .small()
                .label(cx.text(label))
                .disabled(self.busy)
                .on_click(cx.listener(|this, _, window, cx| this.save(None, window, cx)))
                .named("resume")
        });
        let radios = lengths.iter().map(|minutes| {
            let (id, count) = match minutes % 60 {
                0 => ("ui.quiet.hours", minutes / 60),
                _ => ("ui.quiet.minutes", *minutes),
            };
            let label = cx.text_with(id, &[("count", count.into())]);
            let until = say("ui.quiet.until", now + minutes * MINUTE, cx);
            Radio::new(SharedString::from(format!("length {minutes}")))
                .accessibility_label(format!("{label}, {until}"))
                .child(
                    row()
                        .relative()
                        .w_full()
                        .gap(px(12.))
                        .child(div().w(px(110.)).child(label))
                        .child(quiet(until, cx))
                        .named(format!("length {minutes}")),
                )
        });
        let own = Radio::new("length custom").child(
            div()
                .relative()
                .child(cx.text("ui.quiet.custom"))
                .named("length custom"),
        );
        let custom = self.chosen == Some(lengths.len());
        let zone = clock.zone.iana_name().unwrap_or("UTC").to_owned();
        let this = cx.entity().downgrade();
        let time = time_button("quiet-time", self.time, None, move |time, _, cx| {
            let _ = this.update(cx, |this, cx| {
                (this.time, this.problem) = (time, None);
                cx.notify();
            });
        });
        let radios: Vec<_> = radios.chain([own]).collect();
        column()
            .relative()
            .gap(px(12.))
            .children(lead.map(|lead| div().child(lead)))
            .children(focus.map(|focus| div().child(focus)))
            .children(resume.map(|resume| row().child(resume)))
            .child(
                RadioGroup::vertical("lengths")
                    .children(radios)
                    .selected_index(self.chosen)
                    .disabled(self.busy)
                    .on_change(cx.listener(|this, at: &usize, _, cx| {
                        (this.chosen, this.problem) = (Some(*at), None);
                        cx.notify();
                    })),
            )
            .when(custom, |body| {
                body.child(
                    column()
                        .gap(px(6.))
                        .pl(px(24.))
                        .child(quiet(
                            cx.text_with("ui.quiet.end", &[("zone", zone.into())]),
                            cx,
                        ))
                        .child(
                            row()
                                .gap(px(8.))
                                .child(
                                    div()
                                        .relative()
                                        .w(px(180.))
                                        .child(DatePicker::new(&self.date))
                                        .named("quiet-date"),
                                )
                                .child(time),
                        ),
                )
            })
            .children(self.problem.clone().map(|problem| {
                div()
                    .relative()
                    .text_color(cx.paint().error)
                    .child(problem)
                    .named("problem")
            }))
            .named("quiet")
    }
}

/// A time that is soon: the clock alone where it is today.
pub fn moment_text(clock: &Clock, at: i64) -> String {
    if clock.at(at).date() == clock.now().date() {
        clock.time(at)
    } else {
        format!("{} {}", clock.date(at), clock.time(at))
    }
}

/// How long it still lasts, beside the button that asks for it.
pub fn left(cx: &App, until: i64) -> SharedString {
    let minutes = ((until - now(cx.clock()) + MINUTE - 1) / MINUTE).max(1);
    let (hours, rest) = (minutes / 60, minutes % 60);
    let given = [("hours", hours.into()), ("minutes", rest.into())];
    cx.text_with(
        match (hours, rest) {
            (0, _) => "ui.quiet.minutesLeft",
            (_, 0) => "ui.quiet.hoursLeft",
            _ => "ui.quiet.hoursMinutesLeft",
        },
        &given,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Language;

    #[test]
    fn a_time_the_clocks_skip_is_no_end() {
        let mut clock = Clock::new(Language::English);
        clock.place("Europe/Paris");
        let day: Date = "2027-03-28".parse().expect("a day");
        assert!(moment(&clock, day, Time::constant(2, 30, 0, 0)).is_none());
        assert!(moment(&clock, day, Time::constant(3, 30, 0, 0)).is_some());
        let back: Date = "2027-10-31".parse().expect("a day");
        assert!(moment(&clock, back, Time::constant(2, 30, 0, 0)).is_none());
    }
}
