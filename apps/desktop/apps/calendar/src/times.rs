//! The part of a form that says when: days, hours, the time zone, and how it repeats.

use crate::{
    choice::choice,
    model::{RULE_DAYS, Rule, instant, repeat_choices, repeat_text, rule_day},
    slot::Slot,
};
use gpui::{
    AnyElement, AppContext, Context, Div, Entity, EventEmitter, Focusable, Render, Role,
    SharedString, Subscription, Window, div, prelude::*, px,
};
use gpui_component::time_field::{HourCycle, TimeField, TimeFieldEvent, TimeFieldState};
use gpui_component::{
    Sizable,
    calendar::Date as Picked,
    checkbox::Checkbox,
    date_picker::{DatePicker, DatePickerEvent, DatePickerState},
    input::{Input, InputEvent, InputState},
    select::{SearchableVec, Select, SelectEvent, SelectState},
};
use jiff::{
    civil::{Date, Time, Weekday},
    tz::{self, TimeZone},
};
use ows_ui::{
    Named, Paints, When, Words,
    parts::{column, quiet, row, symbol},
};

/// How a series ends.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Ending {
    Never,
    On,
    After,
}

/// Said when anything of it changes.
pub struct TimesChanged;

pub type Zones = SelectState<SearchableVec<SharedString>>;

pub struct Times {
    slot: Slot,
    zone: String,
    rule: Option<Rule>,
    /// A to-do has no repetition here, and an occurrence that is changed alone has none of its own.
    pub repeats: bool,
    first: Entity<DatePickerState>,
    last: Entity<DatePickerState>,
    start: Entity<TimeFieldState>,
    end: Entity<TimeFieldState>,
    zones: Entity<Zones>,
    interval: Entity<InputState>,
    count: Entity<InputState>,
    until: Entity<DatePickerState>,
    _heard: Vec<Subscription>,
}
impl EventEmitter<TimesChanged> for Times {}

/// How a date stands in a field, in the person's language.
pub fn date_format(cx: &gpui::App) -> &'static str {
    match cx.language() {
        ows_ui::Language::English => "%b %-d, %Y",
        ows_ui::Language::Chinese => "%Y\u{5e74}%-m\u{6708}%-d\u{65e5}",
    }
}
/// A field for a date, in the person's week and language.
pub fn date_field<V>(
    date: Option<Date>,
    window: &mut Window,
    cx: &mut Context<V>,
) -> Entity<DatePickerState> {
    let (first_day, format) = (cx.clock().first_day, date_format(cx));
    cx.new(|cx| {
        let mut state = DatePickerState::new(window, cx)
            .first_day_of_week(first_day)
            .date_format(format);
        state.set_date(Picked::Single(date), window, cx);
        state
    })
}
/// A field for a time of the day, by the person's clock.
pub fn time_field<V>(
    time: Time,
    window: &mut Window,
    cx: &mut Context<V>,
) -> Entity<TimeFieldState> {
    let cycle = if cx.clock().twelve_hours {
        HourCycle::H12
    } else {
        HourCycle::H23
    };
    cx.new(|cx| {
        let mut state = TimeFieldState::new(window, cx).hour_cycle(cycle);
        state.set_time(time, window, cx);
        state
    })
}
/// The names of the time zones there are.
pub fn zone_names(own: &str) -> Vec<SharedString> {
    let known = tz::db().available().map(|zone| zone.as_str().to_owned());
    let mut names: Vec<String> = known
        .filter(|name| name == "UTC" || name.contains('/'))
        .collect();
    names.sort_unstable();
    names.dedup();
    if !names.iter().any(|name| name == own) {
        names.insert(0, own.to_owned());
    }
    names.into_iter().map(Into::into).collect()
}
pub fn zone_select<V: 'static>(
    own: &str,
    window: &mut Window,
    cx: &mut Context<V>,
) -> Entity<Zones> {
    let names = zone_names(own);
    let value = SharedString::from(own.to_owned());
    cx.new(|cx| {
        let mut state =
            SelectState::new(SearchableVec::new(names), None, window, cx).searchable(true);
        state.set_selected_value(&value, window, cx);
        state
    })
}

impl Times {
    pub fn new(
        slot: Slot,
        zone: &str,
        rule: Option<&str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let rule = rule.and_then(Rule::parse);
        let number = |value: u32, window: &mut Window, cx: &mut Context<Self>| {
            cx.new(|cx| InputState::new(window, cx).default_value(value.to_string()))
        };
        let first = date_field(Some(slot.first), window, cx);
        let last = date_field(Some(slot.last), window, cx);
        let start = time_field(slot.start, window, cx);
        let end = time_field(slot.end, window, cx);
        let interval = number(rule.as_ref().map_or(1, |rule| rule.interval), window, cx);
        let count = number(
            rule.as_ref().and_then(|rule| rule.count).unwrap_or(10),
            window,
            cx,
        );
        let until = date_field(rule.as_ref().and_then(Rule::last), window, cx);
        let zones = zone_select(zone, window, cx);
        let heard = vec![
            cx.subscribe_in(&first, window, |this, _, event, window, cx| {
                let DatePickerEvent::Change(value) = event;
                if let Some(date) = value.start().map(|at| at.date())
                    && date != this.slot.first
                {
                    this.begin_on(date, window, cx);
                }
            }),
            cx.subscribe_in(&last, window, |this, _, event, window, cx| {
                let DatePickerEvent::Change(value) = event;
                if let Some(date) = value.start().map(|at| at.date())
                    && date != this.slot.last
                {
                    this.slot.last = date.max(this.slot.first);
                    this.show(window, cx);
                }
            }),
            cx.subscribe_in(&start, window, |this, _, event, window, cx| {
                let TimeFieldEvent::Change(time) = event;
                this.slot = this.slot.begun(this.slot.first, *time);
                this.show(window, cx);
            }),
            cx.subscribe_in(&end, window, |this, _, event, window, cx| {
                let TimeFieldEvent::Change(time) = event;
                this.slot.end = *time;
                this.show(window, cx);
            }),
            cx.subscribe_in(&zones, window, |this, _, event, _, cx| {
                let SelectEvent::Confirm(zone) = event;
                if let Some(zone) = zone {
                    this.zone = zone.to_string();
                    cx.emit(TimesChanged);
                }
            }),
            cx.subscribe_in(&interval, window, |this, field, event, _, cx| {
                if matches!(event, InputEvent::Change)
                    && let Some(rule) = &mut this.rule
                    && let Ok(interval @ 1..) = field.read(cx).value().trim().parse()
                {
                    rule.interval = interval;
                    cx.emit(TimesChanged);
                }
            }),
            cx.subscribe_in(&count, window, |this, field, event, _, cx| {
                if matches!(event, InputEvent::Change)
                    && let Some(rule) = &mut this.rule
                    && rule.count.is_some()
                    && let Ok(count @ 1..) = field.read(cx).value().trim().parse()
                {
                    rule.count = Some(count);
                    cx.emit(TimesChanged);
                }
            }),
            cx.subscribe_in(&until, window, |this, _, event, _, cx| {
                let DatePickerEvent::Change(value) = event;
                if let Some(date) = value.start().map(|at| at.date()) {
                    this.end_on(date);
                    cx.emit(TimesChanged);
                }
            }),
        ];
        Self {
            slot,
            zone: zone.to_owned(),
            rule,
            repeats: true,
            first,
            last,
            start,
            end,
            zones,
            interval,
            count,
            until,
            _heard: heard,
        }
    }

    pub fn slot(&self) -> Slot {
        self.slot
    }
    pub fn zone(&self) -> &str {
        &self.zone
    }
    pub fn time_zone(&self, cx: &gpui::App) -> TimeZone {
        TimeZone::get(&self.zone).unwrap_or_else(|_| cx.clock().zone.clone())
    }
    pub fn rule(&self) -> Option<String> {
        self.rule.as_ref().map(Rule::write)
    }

    /// Takes a time that was chosen elsewhere, such as in the view of who is free.
    pub fn choose(&mut self, slot: Slot, window: &mut Window, cx: &mut Context<Self>) {
        self.slot = slot;
        self.show(window, cx);
    }
    /// The fields say what the slot is.
    fn show(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        for (field, date) in [(&self.first, self.slot.first), (&self.last, self.slot.last)] {
            let date = Picked::Single(Some(date));
            if field.read(cx).date() != date {
                field.update(cx, |field, cx| field.set_date(date, window, cx));
            }
        }
        for (field, time) in [(&self.start, self.slot.start), (&self.end, self.slot.end)] {
            if field.read(cx).time() != time {
                field.update(cx, |field, cx| field.set_time(time, window, cx));
            }
        }
        cx.emit(TimesChanged);
        cx.notify();
    }

    fn begin_on(&mut self, date: Date, window: &mut Window, cx: &mut Context<Self>) {
        // What repeats on the weekday it began with goes on to the new one.
        let before = repeat_choices(self.slot.first, true);
        let rule = self.rule();
        let same = before.iter().position(|(_, known)| *known == rule);
        if let Some(at) = same {
            self.rule = repeat_choices(date, true)[at]
                .1
                .as_deref()
                .and_then(Rule::parse);
        }
        self.slot = self.slot.begun(date, self.slot.start);
        self.show(window, cx);
    }

    fn end_on(&mut self, date: Date) {
        let zone = TimeZone::get(&self.zone).unwrap_or(TimeZone::UTC);
        let until = if self.slot.all_day {
            date.strftime("%Y%m%d").to_string()
        } else {
            let last = instant(date.at(23, 59, 59, 0), &zone);
            last.strftime("%Y%m%dT%H%M%SZ").to_string()
        };
        if let Some(rule) = &mut self.rule {
            (rule.count, rule.until) = (None, Some(until));
        }
    }

    fn repeat(&mut self, rule: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        self.rule = rule.as_deref().and_then(Rule::parse);
        self.interval
            .update(cx, |field, cx| field.set_value("1", window, cx));
        cx.emit(TimesChanged);
        cx.notify();
    }

    fn ending(&self) -> Ending {
        match &self.rule {
            Some(rule) if rule.count.is_some() => Ending::After,
            Some(rule) if rule.until.is_some() => Ending::On,
            _ => Ending::Never,
        }
    }
    fn end_by(&mut self, ending: Ending, window: &mut Window, cx: &mut Context<Self>) {
        match ending {
            Ending::Never => {
                if let Some(rule) = &mut self.rule {
                    (rule.count, rule.until) = (None, None);
                }
            }
            Ending::After => {
                let count = self.count.read(cx).value().trim().parse().unwrap_or(10);
                if let Some(rule) = &mut self.rule {
                    (rule.count, rule.until) = (Some(count), None);
                }
            }
            Ending::On => {
                let date = crate::layout::step(crate::layout::View::Month, self.slot.first, 3);
                self.end_on(date);
                self.until.update(cx, |field, cx| {
                    field.set_date(Picked::Single(Some(date)), window, cx);
                });
            }
        }
        cx.emit(TimesChanged);
        cx.notify();
    }

    /// Its days and hours in one line, and the zone and the repetition under them.
    pub fn say(&self, cx: &gpui::App) -> (SharedString, SharedString) {
        let clock = cx.clock();
        let slot = self.slot;
        let days = if slot.first == slot.last {
            clock.day_of(slot.first)
        } else {
            clock.dates(slot.first, slot.last)
        };
        let hours = if slot.all_day {
            cx.text("calendar.allDay").to_string()
        } else {
            clock.times(slot.start, slot.end)
        };
        let join = |parts: [&str; 2]| {
            cx.text_with(
                "calendar.metPlace",
                &[("name", parts[0].into()), ("place", parts[1].into())],
            )
        };
        let under = match self.rule() {
            Some(rule) if self.repeats => join([&self.zone, &repeat_text(&rule, slot.first, cx)]),
            _ => self.zone.clone().into(),
        };
        (join([&days, &hours]), under)
    }

    fn draw_repeat(&self, cx: &mut Context<Self>) -> Div {
        let day = cx.clock().weekday(self.slot.first.weekday(), false);
        let known = repeat_choices(self.slot.first, !self.slot.all_day);
        let now = self.rule();
        let mut options: Vec<_> = known
            .iter()
            .map(|(id, rule)| {
                let text = cx.text_with(
                    &format!("calendar.repeat.{id}"),
                    &[("day", day.as_str().into())],
                );
                (rule.clone(), text)
            })
            .collect();
        if let Some(rule) = &now
            && !known.iter().any(|(_, known)| *known == now)
        {
            options.push((now.clone(), repeat_text(rule, self.slot.first, cx)));
        }
        let this = cx.entity();
        let menu = choice(
            "repeat",
            cx.text("calendar.repeat"),
            options,
            &now,
            true,
            move |rule, window, cx| this.update(cx, |this, cx| this.repeat(rule, window, cx)),
        );
        column()
            .gap(px(8.))
            .child(row().child(menu))
            .children(self.rule.as_ref().map(|rule| self.draw_rule(rule, cx)))
    }

    /// A rule in parts: every so many, on which days, and until when.
    fn draw_rule(&self, rule: &Rule, cx: &mut Context<Self>) -> Div {
        let count = i64::from(rule.interval);
        let units = ["MINUTELY", "HOURLY", "DAILY", "WEEKLY", "MONTHLY", "YEARLY"];
        let units: Vec<_> = units
            .iter()
            .skip(if self.slot.all_day { 2 } else { 0 })
            .map(|unit| {
                let given = [("unit", (*unit).into()), ("count", count.into())];
                (
                    (*unit).to_owned(),
                    cx.text_with("calendar.repeatUnit", &given),
                )
            })
            .collect();
        let this = cx.entity();
        let every = row()
            .gap(px(8.))
            .child(quiet(cx.text("calendar.repeatInterval"), cx))
            .child(
                div()
                    .relative()
                    .w(px(56.))
                    .child(Input::new(&self.interval).small())
                    .named("interval"),
            )
            .child(choice(
                "unit",
                cx.text("calendar.repeatInterval"),
                units,
                &rule.every,
                true,
                move |every, _, cx| {
                    this.update(cx, |this, cx| {
                        let first = this.slot.first.weekday();
                        if let Some(rule) = &mut this.rule {
                            rule.days = if every == "WEEKLY" {
                                vec![rule_day(first).to_owned()]
                            } else {
                                vec![]
                            };
                            rule.every = every;
                        }
                        cx.emit(TimesChanged);
                        cx.notify();
                    });
                },
            ));
        let endings = [
            (Ending::Never, "calendar.project.noEnd"),
            (Ending::On, "calendar.project.byDate"),
            (Ending::After, "calendar.project.byCount"),
        ];
        let endings = endings.map(|(ending, id)| (ending, cx.text(id))).to_vec();
        let (this, ending) = (cx.entity(), self.ending());
        let end = row()
            .gap(px(8.))
            .child(quiet(cx.text("calendar.project.end"), cx))
            .child(choice(
                "ending",
                cx.text("calendar.project.end"),
                endings,
                &ending,
                true,
                move |ending, window, cx| {
                    this.update(cx, |this, cx| this.end_by(ending, window, cx));
                },
            ))
            .children((ending == Ending::On).then(|| {
                div()
                    .relative()
                    .w(px(150.))
                    .child(DatePicker::new(&self.until).small().cleanable(false))
                    .named("until")
            }))
            .children((ending == Ending::After).then(|| {
                div()
                    .relative()
                    .w(px(64.))
                    .child(Input::new(&self.count).small())
                    .named("count")
            }));
        column()
            .gap(px(8.))
            .child(every)
            .children((rule.every == "WEEKLY").then(|| self.draw_rule_days(rule, cx)))
            .child(end)
    }

    fn draw_rule_days(&self, rule: &Rule, cx: &mut Context<Self>) -> Div {
        let clock = cx.clock();
        let first = clock.first_day.to_monday_zero_offset();
        let days: Vec<_> = (0..7)
            .filter_map(|at| Weekday::from_monday_zero_offset((first + at) % 7).ok())
            .map(|day| {
                let name = RULE_DAYS[day.to_monday_zero_offset() as usize];
                let on = rule.days.iter().any(|known| known == name);
                let (text, label) = (clock.weekday(day, true), clock.weekday(day, false));
                day_chip(name, text, label, on, cx).on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(rule) = &mut this.rule {
                        if let Some(at) = rule.days.iter().position(|known| known == name) {
                            // A week without a day would not repeat at all.
                            if rule.days.len() > 1 {
                                rule.days.remove(at);
                            }
                        } else {
                            rule.days.push(name.to_owned());
                            let place =
                                |day: &String| RULE_DAYS.iter().position(|known| known == day);
                            rule.days.sort_by_key(place);
                        }
                    }
                    cx.emit(TimesChanged);
                    cx.notify();
                }))
            })
            .collect();
        row().gap(px(6.)).children(days)
    }
}

/// A day of the week that is on or off.
pub fn day_chip(
    name: impl Into<SharedString>,
    text: String,
    label: String,
    on: bool,
    cx: &gpui::App,
) -> gpui::Stateful<Div> {
    let paint = cx.paint();
    let name = name.into();
    row()
        .id(name.clone())
        .role(Role::CheckBox)
        .aria_label(SharedString::from(label))
        .tab_index(0)
        .relative()
        .justify_center()
        .h(px(28.))
        .min_w(px(28.))
        .px(px(4.))
        .rounded_full()
        .cursor_pointer()
        .text_size(px(12.))
        .border_1()
        .map(|chip| {
            if on {
                chip.bg(paint.primary)
                    .border_color(paint.primary)
                    .text_color(paint.on_primary)
            } else {
                chip.border_color(paint.outline)
                    .hover(|chip| chip.bg(paint.surface_container))
            }
        })
        .child(text)
        .named(format!("day-chip {name}"))
}

/// A part of a form with the icon that says what it is.
pub fn line(icon: &str, body: impl IntoElement, cx: &gpui::App) -> Div {
    row()
        .items_start()
        .gap(px(12.))
        .child(
            row().h(px(28.)).flex_none().child(
                symbol(icon)
                    .size(px(20.))
                    .text_color(cx.paint().on_surface_variant),
            ),
        )
        .child(div().flex_1().min_w_0().child(body))
}

impl Render for Times {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let all_day = self.slot.all_day;
        let date = |name: &'static str, id: &str, state: &Entity<DatePickerState>| {
            div()
                .relative()
                .w(px(138.))
                .child(
                    DatePicker::new(state)
                        .small()
                        .cleanable(false)
                        .accessibility_label(cx.text(id)),
                )
                .named(name)
        };
        let time = |name: &'static str, state: &Entity<TimeFieldState>| {
            div()
                .relative()
                .child(TimeField::new(state).small())
                .named(name)
        };
        let wrong = self.slot.range().is_none();
        let first = row()
            .gap(px(6.))
            .child(date("first", "calendar.startDate", &self.first))
            .children((!all_day).then(|| time("start", &self.start)));
        let last = row()
            .gap(px(6.))
            .children((!all_day).then(|| time("end", &self.end)))
            .child(date("last", "calendar.endDate", &self.last));
        let whole = Checkbox::new("all-day")
            .checked(all_day)
            .label(cx.text("calendar.allDay"))
            .on_change(cx.listener(|this, on: &bool, window, cx| {
                this.slot.all_day = *on;
                let too_often = |rule: &Rule| matches!(rule.every.as_str(), "MINUTELY" | "HOURLY");
                if *on && this.rule.as_ref().is_some_and(too_often) {
                    this.rule = None;
                }
                if !*on && this.slot.range().is_none() {
                    this.slot = Slot::of(this.slot.first, (9 * 60, 10 * 60));
                }
                this.show(window, cx);
            }));
        let zones: Option<AnyElement> = (!all_day).then(|| {
            div()
                .relative()
                .w(px(210.))
                .child(
                    Select::new(&self.zones)
                        .small()
                        .accessibility_label(cx.text("calendar.timeZone")),
                )
                .named("time-zone")
                .into_any_element()
        });
        column()
            .gap(px(8.))
            .child(
                row()
                    .flex_wrap()
                    .gap(px(6.))
                    .child(first)
                    .child(quiet("\u{2013}", cx))
                    .child(last),
            )
            .children(wrong.then(|| {
                div()
                    .relative()
                    .text_size(px(12.))
                    .text_color(paint.error)
                    .child(cx.text("calendar.endsBefore"))
                    .named("ends-before")
            }))
            .child(
                row()
                    .gap(px(14.))
                    .child(div().relative().child(whole).named("all-day"))
                    .children(zones),
            )
            .children(self.repeats.then(|| self.draw_repeat(cx)))
    }
}
impl Focusable for Times {
    fn focus_handle(&self, cx: &gpui::App) -> gpui::FocusHandle {
        self.first.focus_handle(cx)
    }
}
