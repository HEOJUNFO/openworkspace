//! One booking page as it is made: what is offered, when, and what is asked of who books.

use crate::{
    choice::choice,
    marks::alike,
    periods::{Period, PeriodChanged, WORKDAY, on_day, sound},
    preview::Preview,
    questions::Asked,
    times::{Zones, date_field, zone_select},
    words::Words as Description,
};
use gpui::{
    AppContext, Context, Entity, EventEmitter, ScrollHandle, SharedString, Subscription, Window,
};
use gpui_component::{
    date_picker::{DatePickerEvent, DatePickerState},
    input::{InputEvent, InputState},
    select::SelectEvent,
};
use jiff::civil::Date;
use ows_api::calendar::{
    AppointmentCreate, AppointmentCreateInput, AppointmentUpdate, AppointmentUpdateInput,
    appointment_create::{Adjustment, Period as Period2, Settings, Window as Window2},
    appointment_get::Appointment,
    calendar_list::Calendar as Shared,
};
use ows_ui::{Words, Workspace, parts::confirm};
use std::collections::BTreeSet;

pub const DURATIONS: [i64; 6] = [15, 30, 45, 60, 90, 120];
/// The server takes no longer description.
const LONGEST: usize = 8000;

pub enum ScheduleSaid {
    Closed,
    /// Saved in this calendar.
    Saved(String),
}

pub struct Schedule {
    pub(crate) schedule: Option<Appointment>,
    pub(crate) calendars: Vec<Shared>,
    pub(crate) calendar: String,
    pub(crate) title: Entity<InputState>,
    pub(crate) duration: i64,
    /// The length is written, not chosen.
    pub(crate) own_duration: bool,
    pub(crate) duration_field: Entity<InputState>,
    /// From Monday to Sunday.
    pub(crate) week: Vec<Vec<Entity<Period>>>,
    pub(crate) own_days: Vec<(Date, Vec<Entity<Period>>)>,
    /// The day whose hours are copied, and those that take them.
    pub(crate) copying: Option<(usize, BTreeSet<usize>)>,
    pub(crate) another_day: Entity<DatePickerState>,
    pub(crate) zone: Entity<Zones>,
    pub(crate) zone_name: String,
    pub(crate) advance: Entity<InputState>,
    pub(crate) lead: Entity<InputState>,
    pub(crate) buffer: Entity<InputState>,
    pub(crate) limit: Entity<InputState>,
    pub(crate) host: Entity<InputState>,
    pub(crate) meet: bool,
    pub(crate) description: Entity<Description>,
    pub(crate) questions: Vec<Asked>,
    pub(crate) invite: bool,
    pub(crate) reminders: Vec<i64>,
    pub(crate) preview: Entity<Preview>,
    pub(crate) problem: Option<SharedString>,
    pub(crate) sending: bool,
    pub(crate) scroll: ScrollHandle,
    /// Sent again after a break, a new page is still made once.
    key: String,
    before: Option<Settings>,
    _heard: Vec<Subscription>,
}
impl EventEmitter<ScheduleSaid> for Schedule {}

impl Schedule {
    pub fn new(
        schedule: Option<Appointment>,
        calendars: Vec<Shared>,
        calendar: String,
        day: Date,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let old = schedule.as_ref();
        let mut input = |text: String, hint: &str| {
            let hint = if hint.is_empty() {
                "".into()
            } else {
                cx.text(hint)
            };
            cx.new(|cx| {
                InputState::new(window, cx)
                    .placeholder(hint)
                    .default_value(text)
            })
        };
        let title = old.map(|one| one.title.clone()).unwrap_or_default();
        let title = input(title, "calendar.addTitle");
        let number = |of: fn(&Appointment) -> i64, usual: i64| old.map_or(usual, of).to_string();
        let advance = input(number(|one| one.advance_days, 60), "");
        let lead = input(number(|one| one.minimum_lead_minutes, 240), "");
        let buffer = input(number(|one| one.buffer_minutes, 0), "");
        let limit = old.and_then(|one| one.daily_limit);
        let limit = input(
            limit.map(|limit| limit.to_string()).unwrap_or_default(),
            "calendar.schedule.noLimit",
        );
        let host = old
            .and_then(|one| one.host_name.clone())
            .unwrap_or_default();
        let host = input(host, "calendar.schedule.hostName");
        let duration = old.map_or(60, |one| one.duration_minutes);
        let duration_field = input(duration.to_string(), "");
        title.update(cx, |title, cx| title.focus(window, cx));
        let zone_name = old.map_or_else(
            || crate::Calendar::zone_name(cx),
            |one| one.time_zone.clone(),
        );
        let zone = zone_select(&zone_name, window, cx);
        let another_day = date_field(None, window, cx);
        let lines: Vec<_> = old
            .and_then(|one| one.description_lines.as_ref())
            .into_iter()
            .flatten()
            .map(alike)
            .collect();
        let text = old.and_then(|one| one.description.clone());
        let text = text.unwrap_or_default();
        let description = cx.new(|cx| Description::new(&lines, &text, window, cx));
        let preview = cx.new(|cx| Preview::new(day, calendar.clone(), zone_name.clone(), cx));
        let heard = vec![
            cx.subscribe(
                &duration_field,
                |this: &mut Self, field, event: &InputEvent, cx| {
                    if matches!(event, InputEvent::Change)
                        && let Ok(minutes @ 1..=1440) = field.read(cx).value().trim().parse()
                    {
                        this.duration = minutes;
                        this.show_hours(cx);
                    }
                },
            ),
            cx.subscribe(&zone, |this, _, event: &SelectEvent<_>, cx| {
                let SelectEvent::Confirm(value) = event;
                if let Some(value) = value {
                    let value: &SharedString = value;
                    this.zone_name = value.to_string();
                    this.show_hours(cx);
                }
            }),
            cx.subscribe_in(
                &another_day,
                window,
                |this, field, event: &DatePickerEvent, window, cx| {
                    let DatePickerEvent::Change(value) = event;
                    if let Some(day) = value.start().map(|start| start.date()) {
                        this.add_day(day, window, cx);
                        field.update(cx, |field, cx| {
                            let none = gpui_component::calendar::Date::Single(None);
                            field.set_date(none, window, cx);
                        });
                    }
                },
            ),
        ];
        let has_meet = Workspace::of(cx).has("meet");
        let meet = old.map_or(has_meet, |one| one.conferencing.as_deref() != Some("none"));
        let mut this = Self {
            calendars,
            calendar,
            title,
            duration,
            own_duration: !DURATIONS.contains(&duration),
            duration_field,
            week: vec![vec![]; 7],
            own_days: vec![],
            copying: None,
            another_day,
            zone,
            zone_name,
            advance,
            lead,
            buffer,
            limit,
            host,
            meet,
            description,
            questions: old
                .and_then(|one| one.questions.as_ref())
                .into_iter()
                .flatten()
                .map(alike)
                .collect(),
            invite: old.and_then(|one| one.include_invitation) == Some(true),
            reminders: old.map_or_else(
                || vec![1440],
                |one| one.reminder_minutes.clone().unwrap_or_default(),
            ),
            preview,
            problem: None,
            sending: false,
            scroll: ScrollHandle::new(),
            key: format!("schedule-{}", jiff::Timestamp::now().as_nanosecond()),
            before: None,
            schedule: schedule.clone(),
            _heard: heard,
        };
        match &schedule {
            Some(old) => {
                for one in &old.windows {
                    let at = usize::try_from(one.weekday - 1).unwrap_or(0).min(6);
                    let period = this.period((one.start_minute, one.end_minute), window, cx);
                    this.week[at].push(period);
                }
                for one in old.adjustments.iter().flatten() {
                    let Ok(day) = one.date.parse() else {
                        continue;
                    };
                    let periods = one.periods.iter();
                    let periods = periods
                        .map(|one| this.period((one.start_minute, one.end_minute), window, cx))
                        .collect();
                    this.own_days.push((day, periods));
                }
            }
            None => {
                for at in 0..5 {
                    let period = this.period(WORKDAY, window, cx);
                    this.week[at].push(period);
                }
            }
        }
        this.show_hours(cx);
        this.before = Some(this.settings(cx));
        this
    }

    pub(crate) fn period(
        &mut self,
        value: (i64, i64),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<Period> {
        let period = cx.new(|cx| Period::new(value, window, cx));
        cx.subscribe(&period, |this, _, _: &PeriodChanged, cx| {
            this.show_hours(cx)
        })
        .detach();
        period
    }
    fn hours(&self, cx: &gpui::App) -> (Vec<Vec<(i64, i64)>>, Vec<(Date, Vec<(i64, i64)>)>) {
        let values = |periods: &Vec<Entity<Period>>| {
            let periods = periods.iter();
            periods.map(|one| one.read(cx).value()).collect::<Vec<_>>()
        };
        let own = self.own_days.iter();
        (
            self.week.iter().map(values).collect(),
            own.map(|(day, periods)| (*day, values(periods))).collect(),
        )
    }
    /// The week beside the form shows what is offered now.
    pub(crate) fn show_hours(&mut self, cx: &mut Context<Self>) {
        let (week, own) = self.hours(cx);
        let (zone, calendar) = (self.zone_name.clone(), self.calendar.clone());
        let duration = self.duration;
        self.preview.update(cx, |preview, cx| {
            preview.follow(week, own, duration, zone, calendar, cx);
        });
        cx.notify();
    }

    /// A day with hours of its own, which begin as those of its weekday.
    fn add_day(&mut self, day: Date, window: &mut Window, cx: &mut Context<Self>) {
        if self.own_days.iter().any(|(one, _)| *one == day) {
            return;
        }
        let (week, own) = self.hours(cx);
        let periods = on_day(day, &week, &own);
        let periods = periods.into_iter();
        let periods = periods.map(|one| self.period(one, window, cx)).collect();
        self.own_days.push((day, periods));
        self.own_days.sort_by_key(|(day, _)| *day);
        self.preview.update(cx, |preview, cx| preview.turn(day, cx));
        self.show_hours(cx);
    }
    pub(crate) fn copy_hours(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some((from, to)) = self.copying.take() else {
            return;
        };
        let (week, _) = self.hours(cx);
        for day in to {
            let periods = week[from].iter();
            self.week[day] = periods.map(|one| self.period(*one, window, cx)).collect();
        }
        self.show_hours(cx);
    }

    fn settings(&self, cx: &gpui::App) -> Settings {
        let text = |input: &Entity<InputState>| input.read(cx).value().trim().to_owned();
        let number = |input: &Entity<InputState>| text(input).parse::<i64>().unwrap_or(-1);
        let (week, own) = self.hours(cx);
        let mut windows = vec![];
        for (at, periods) in week.into_iter().enumerate() {
            let mut periods = periods;
            periods.sort_unstable();
            windows.extend(
                periods
                    .into_iter()
                    .map(|(start_minute, end_minute)| Window2 {
                        start_minute,
                        end_minute,
                        weekday: at as i64 + 1,
                    }),
            );
        }
        let own = own.into_iter().map(|(day, periods)| Adjustment {
            date: day.to_string(),
            periods: periods
                .into_iter()
                .map(|(start_minute, end_minute)| Period2 {
                    start_minute,
                    end_minute,
                })
                .collect(),
        });
        let description = self.description.read(cx);
        let lines: Vec<_> = description.lines(cx).iter().map(alike).collect();
        let plain = description.plain(cx);
        let host = text(&self.host);
        Settings {
            title: text(&self.title),
            host_name: Some(host).filter(|host| !host.is_empty()),
            description_lines: Some(lines).filter(|_| !plain.is_empty()),
            description: Some(plain),
            time_zone: self.zone_name.clone(),
            conferencing: Some(if self.meet { "meet" } else { "none" }.into()),
            questions: some(self.questions.iter().map(alike).collect()),
            reminder_minutes: some(self.reminders.clone()),
            adjustments: some(own.collect()),
            include_invitation: Some(self.invite),
            duration_minutes: self.duration,
            minimum_lead_minutes: number(&self.lead),
            advance_days: number(&self.advance),
            buffer_minutes: number(&self.buffer),
            daily_limit: text(&self.limit).parse().ok(),
            windows,
        }
    }
    pub fn is_dirty(&self, cx: &gpui::App) -> bool {
        let now = serde_json::to_value(self.settings(cx)).ok();
        now != self
            .before
            .as_ref()
            .and_then(|before| serde_json::to_value(before).ok())
    }

    pub(crate) fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.sending {
            return;
        }
        let settings = self.settings(cx);
        let (week, own) = self.hours(cx);
        let own = own.iter().map(|(_, periods)| periods);
        let wrong = if settings.title.is_empty() {
            self.title.update(cx, |title, cx| title.focus(window, cx));
            Some("calendar.schedule.needsTitle")
        } else if !week.iter().chain(own).all(|periods| sound(periods)) {
            Some("calendar.schedule.invalid")
        } else if settings
            .description
            .as_ref()
            .is_some_and(|text| text.chars().count() > LONGEST)
        {
            Some("calendar.schedule.longDescription")
        } else {
            let numbers = [
                settings.advance_days,
                settings.minimum_lead_minutes,
                settings.buffer_minutes,
            ];
            numbers
                .iter()
                .any(|number| *number < 0)
                .then_some("calendar.schedule.needsNumbers")
        };
        if let Some(wrong) = wrong {
            self.problem = Some(cx.text(wrong));
            return cx.notify();
        }
        self.problem = None;
        self.sending = true;
        let (calendar, key) = (self.calendar.clone(), self.key.clone());
        let old = self
            .schedule
            .as_ref()
            .map(|old| (old.id.clone(), old.version));
        crate::calls::work_in(
            cx,
            window,
            move |api| match old {
                Some((id, expected_version)) => {
                    api.call::<AppointmentUpdate>(&AppointmentUpdateInput {
                        calendar,
                        expected_version,
                        id,
                        settings,
                    })
                }
                None => {
                    let input = AppointmentCreateInput { calendar, settings };
                    api.call_once::<AppointmentCreate>(&input, &key)
                }
            },
            |this, answer, _, cx| {
                this.sending = false;
                match answer {
                    Ok(saved) => cx.emit(ScheduleSaid::Saved(saved.calendar)),
                    Err(error) => this.problem = Some(cx.problem(&error)),
                }
            },
        );
        cx.notify();
    }
    pub(crate) fn leave(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.is_dirty(cx) {
            return cx.emit(ScheduleSaid::Closed);
        }
        let this = cx.entity();
        confirm(
            cx.text("calendar.schedule.discardQuestion"),
            cx.text("calendar.discardLead"),
            cx.text("calendar.schedule.discard"),
            true,
            move |_, cx| this.update(cx, |_, cx| cx.emit(ScheduleSaid::Closed)),
            window,
            cx,
        );
    }

    pub(crate) fn calendar_choice(&self, cx: &mut Context<Self>) -> gpui::AnyElement {
        let options = self.calendars.iter();
        let options = options
            .map(|one| (one.id.clone(), one.name.clone().into()))
            .collect();
        let this = cx.entity();
        choice(
            "schedule-calendar",
            cx.text("calendar.calendar"),
            options,
            &self.calendar,
            self.schedule.is_none(),
            move |calendar, _, cx| {
                this.update(cx, |this, cx| {
                    this.calendar = calendar;
                    this.show_hours(cx);
                });
            },
        )
    }
}

fn some<T>(all: Vec<T>) -> Option<Vec<T>> {
    Some(all).filter(|all| !all.is_empty())
}
