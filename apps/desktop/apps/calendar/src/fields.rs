//! The parts of an event's form that stand in the small one as in the full one.

use crate::{
    choice::{choice, tab},
    form::{Form, Kind, Meet, Said, USUAL_MEETING},
    model::color,
    times::line,
    words::offer,
};
use gpui::{Context, Div, Entity, SharedString, Window, div, prelude::*, px};
use gpui_component::{
    Disableable, Selectable, Sizable,
    button::{Button, ButtonVariants},
    checkbox::Checkbox,
    color_picker::ColorPicker,
    input::{Input, InputState},
    radio::{Radio, RadioGroup},
};
use ows_ui::{
    Named, Paints, Words,
    parts::{column, icon_button, quiet, row, symbol},
};

/// The colors that are offered first for an event.
const COLORS: [&str; 11] = [
    "#d50000", "#e67c73", "#f4511e", "#f6bf26", "#33b679", "#0b8043", "#039be5", "#3f51b5",
    "#7986cb", "#8e24aa", "#616161",
];
/// The reminders that are offered, in minutes before.
const LEADS: [i64; 8] = [0, 5, 10, 15, 30, 60, 1440, 10_080];

/// How a reminder is chosen: off, a usual one, or one that is written.
#[derive(Clone, PartialEq)]
pub enum Lead {
    Off,
    Usual(i64),
    Own,
}
pub fn lead_text(minutes: i64, cx: &gpui::App) -> SharedString {
    let given = [("minutes", minutes.to_string().into())];
    cx.text_with("calendar.reminder.lead", &given)
}
/// The choice of a reminder, and the field for one that is written.
pub fn reminder(
    now: Option<i64>,
    own: bool,
    field: &Entity<InputState>,
    choose: impl Fn(Lead, &mut Window, &mut gpui::App) + Clone + 'static,
    cx: &gpui::App,
) -> Div {
    let mut options = vec![(Lead::Off, cx.text("calendar.reminder.off"))];
    options.extend(LEADS.map(|lead| (Lead::Usual(lead), lead_text(lead, cx))));
    options.push((Lead::Own, cx.text("calendar.reminder.custom")));
    let chosen = match now {
        _ if own => Lead::Own,
        None => Lead::Off,
        Some(lead) if LEADS.contains(&lead) => Lead::Usual(lead),
        Some(_) => Lead::Own,
    };
    let written = (chosen == Lead::Own).then(|| {
        row()
            .gap(px(6.))
            .child(
                div()
                    .relative()
                    .w(px(72.))
                    .child(Input::new(field).small())
                    .named("reminder-minutes"),
            )
            .child(quiet(cx.text("calendar.reminder.minutes"), cx))
    });
    row()
        .flex_wrap()
        .gap(px(8.))
        .child(choice(
            "reminder",
            cx.text("calendar.myReminder"),
            options,
            &chosen,
            true,
            choose,
        ))
        .children(written)
}

impl Form {
    pub(crate) fn draw_title(&self, cx: &Context<Self>) -> Div {
        let paint = cx.paint();
        div()
            .relative()
            .w_full()
            .border_b_1()
            .border_color(paint.outline_variant)
            .text_size(px(20.))
            .child(Input::new(&self.title).appearance(false).large())
            .named("event-title")
    }

    /// What it is: an event, a to-do, and what keeps the time free.
    pub(crate) fn draw_kinds(&self, more: bool, cx: &mut Context<Self>) -> Div {
        let mut kinds = vec![(Kind::Event, "event", "calendar.createEvent")];
        if self.event.is_none() && !self.lists.is_empty() {
            kinds.push((Kind::Task, "task", "calendar.createTask"));
        }
        kinds.push((Kind::OutOfOffice, "out", "calendar.eventKind.outOfOffice"));
        kinds.push((Kind::FocusTime, "focus", "calendar.eventKind.focusTime"));
        let kinds: Vec<_> = kinds
            .into_iter()
            .map(|(kind, name, text)| {
                tab(name, cx.text(text), self.kind == kind, cx)
                    .on_click(cx.listener(move |this, _, _, cx| this.turn_kind(kind, cx)))
                    .named(format!("kind {name}"))
            })
            .collect();
        let others = [
            (
                "place",
                "calendar.workloc.title",
                (|| Said::WorkLocation) as fn() -> Said,
            ),
            ("schedule", "calendar.schedule.new", || Said::Schedule),
        ];
        let others: Vec<_> = others
            .into_iter()
            .filter(|_| more)
            .map(|(name, text, said)| {
                Button::new(name)
                    .ghost()
                    .small()
                    .label(cx.text(text))
                    .on_click(cx.listener(move |_, _, _, cx| cx.emit(said())))
                    .named(format!("kind {name}"))
            })
            .collect();
        row()
            .flex_wrap()
            .gap(px(4.))
            .children(kinds)
            .children(others)
    }

    /// Whether meetings are declined meanwhile, and what their organizers are told.
    pub(crate) fn draw_decline(&self, cx: &mut Context<Self>) -> Option<Div> {
        self.kind.guards().then(|| {
            let check = Checkbox::new("decline")
                .checked(self.decline)
                .label(cx.text("calendar.eventKind.autoDecline"))
                .on_change(cx.listener(|this, on: &bool, _, cx| {
                    this.decline = *on;
                    cx.notify();
                }));
            let note = self.decline.then(|| {
                div()
                    .relative()
                    .child(Input::new(&self.decline_note).small())
                    .named("decline-note")
            });
            let body = column()
                .gap(px(8.))
                .child(div().relative().child(check).named("decline"))
                .children(note);
            line("event_busy", body, cx)
        })
    }

    pub(crate) fn draw_times(&self, cx: &mut Context<Self>) -> Div {
        let clocks = self.clocks.as_ref().map(|clocks| {
            let options = clocks.options.clone();
            let at = options.iter().position(|one| *one == clocks.chosen);
            let radios = options.iter().map(|option| {
                Radio::new(SharedString::from(option.clone()))
                    .label(cx.text(&format!("calendar.dst.{option}")))
            });
            column()
                .relative()
                .gap(px(6.))
                .p(px(10.))
                .rounded(px(8.))
                .bg(cx.paint().warning_container)
                .text_color(cx.paint().on_warning_container)
                .child(cx.text("calendar.dstChoice"))
                .child(
                    RadioGroup::vertical("clocks")
                        .children(radios)
                        .selected_index(at)
                        .on_change(cx.listener(move |this, at: &usize, _, cx| {
                            if let Some(clocks) = &mut this.clocks {
                                clocks.chosen = clocks.options[*at].clone();
                            }
                            cx.notify();
                        })),
                )
                .named("clocks")
        });
        let body = if self.times_open {
            column().child(self.times.clone()).into_any_element()
        } else {
            let (days, under) = self.times.read(cx).say(cx);
            column()
                .id("times")
                .role(gpui::Role::Button)
                .tab_index(0)
                .relative()
                .cursor_pointer()
                .px(px(6.))
                .py(px(3.))
                .ml(px(-6.))
                .rounded(px(6.))
                .hover(|line| line.bg(cx.paint().surface_container))
                .child(days)
                .child(quiet(under, cx))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.times_open = true;
                    cx.notify();
                }))
                .named("times")
                .into_any_element()
        };
        let limit = self.over_limit(cx).then(|| {
            let usual = i64::from(USUAL_MEETING.min(self.longest));
            let say = |id: &str, count: i64| cx.text_with(id, &[("count", count.into())]);
            column()
                .relative()
                .gap(px(4.))
                .p(px(10.))
                .rounded(px(8.))
                .bg(cx.paint().error_container)
                .text_color(cx.paint().on_error_container)
                .child(say("calendar.lanes.limit", i64::from(self.longest)))
                .child(
                    row().child(
                        Button::new("shorten")
                            .link()
                            .small()
                            .label(say("calendar.lanes.reset", usual))
                            .on_click(cx.listener(|this, _, window, cx| this.shorten(window, cx)))
                            .named("shorten"),
                    ),
                )
                .named("limit")
        });
        let body = column()
            .gap(px(8.))
            .child(body)
            .children(clocks)
            .children(limit);
        line("schedule", body, cx)
    }

    pub(crate) fn draw_guests(&self, cx: &mut Context<Self>) -> Div {
        let some = !self.guests.read(cx).chosen().is_empty();
        let free = some
            .then(|| self.lanes.update(cx, |lanes, cx| lanes.summary(cx)))
            .flatten();
        let find = (!self.full).then(|| {
            Button::new("find-time")
                .outline()
                .small()
                .selected(self.finding)
                .label(cx.text("calendar.findTime"))
                .on_click(cx.listener(|this, _, window, cx| {
                    this.find_time(!this.finding, window, cx);
                }))
                .named("find-time")
        });
        let body = column()
            .gap(px(8.))
            .child(div().relative().child(self.guests.clone()).named("guests"))
            .child(row().flex_wrap().gap(px(10.)).children(find).children(free));
        line("group", body, cx)
    }

    pub(crate) fn draw_meet(&self, cx: &mut Context<Self>) -> Option<Div> {
        let attached = matches!(self.meet, Meet::Attached(_));
        if !attached && !self.services.meet {
            return None;
        }
        let body = if self.has_meeting(cx) {
            let text = if attached {
                "calendar.meet.conferencing"
            } else {
                "calendar.meet.pending"
            };
            row()
                .gap(px(6.))
                .child(div().flex_1().child(cx.text(text)))
                .child(
                    icon_button("no-meet", "close", cx.text("calendar.meet.remove"))
                        .xsmall()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.meet = Meet::None;
                            cx.notify();
                        }))
                        .named("no-meet"),
                )
        } else {
            row().child(
                offer("add-meet", "videocam", cx.text("calendar.meet.add"))
                    .on_click(cx.listener(|this, _, window, cx| this.add_meeting(window, cx)))
                    .named("add-meet"),
            )
        };
        Some(line("videocam", body, cx))
    }

    pub(crate) fn draw_location(&self, cx: &Context<Self>) -> Div {
        let field = div()
            .relative()
            .child(Input::new(&self.location).small())
            .named("location");
        line("location_on", field, cx)
    }
    pub(crate) fn draw_words(&self, cx: &Context<Self>) -> Div {
        line("notes", self.words.clone(), cx)
    }

    /// The calendar it is in and its color, how it counts, who sees it, and when the person is reminded.
    pub(crate) fn draw_settings(&self, cx: &mut Context<Self>) -> Div {
        let this = cx.entity();
        let own = self.own_calendar();
        let calendars = self.calendars.iter();
        let calendars = calendars.map(|one| (one.id.clone(), one.name.clone().into()));
        let changed = this.clone();
        // An occurrence stays with its series, and what belongs to a project with that.
        let locked = self.event.as_ref().is_some_and(|(event, occurrence)| {
            (event.recurrence.is_some() && occurrence.is_some())
                || event.calendar.starts_with("project:")
        });
        let ground = color(
            self.color
                .as_deref()
                .or(own.map(|one| one.color.as_str()))
                .unwrap_or_default(),
        );
        let where_it_is = row()
            .flex_wrap()
            .gap(px(8.))
            .child(choice(
                "event-calendar",
                cx.text("calendar.calendar"),
                calendars.collect(),
                &self.calendar,
                !locked,
                move |calendar, _, cx| {
                    changed.update(cx, |this, cx| {
                        this.calendar = calendar;
                        cx.notify();
                    });
                },
            ))
            .child(div().size(px(14.)).rounded_full().bg(ground))
            .child(
                div()
                    .relative()
                    .child(
                        ColorPicker::new(&self.colors)
                            .small()
                            .icon(symbol("palette"))
                            .accessibility_label(cx.text("calendar.eventColor"))
                            .featured_colors(COLORS.iter().map(|hex| color(hex)).collect()),
                    )
                    .named("event-color"),
            )
            .children(self.color.is_some().then(|| {
                icon_button(
                    "calendar-color",
                    "undo",
                    cx.text("calendar.useCalendarColor"),
                )
                .xsmall()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.color = None;
                    cx.notify();
                }))
                .named("calendar-color")
            }));
        let counts = vec![
            (true, cx.text("calendar.busy")),
            (false, cx.text("calendar.free")),
        ];
        let sights = ["default", "public", "private"]
            .map(|sight| {
                let text = cx.text(&format!("calendar.visibility.{sight}"));
                (sight.to_owned(), text)
            })
            .to_vec();
        let (counted, seen, reminded) = (this.clone(), this.clone(), this);
        let how = row()
            .flex_wrap()
            .gap(px(8.))
            .child(choice(
                "show-as",
                cx.text("calendar.showAs"),
                counts,
                &self.is_busy(cx),
                true,
                move |busy, _, cx| {
                    counted.update(cx, |this, cx| {
                        this.busy = Some(busy);
                        cx.notify();
                    });
                },
            ))
            .child(choice(
                "visibility",
                cx.text("calendar.visibility"),
                sights,
                &self.visibility,
                true,
                move |sight, _, cx| {
                    seen.update(cx, |this, cx| {
                        this.visibility = sight;
                        cx.notify();
                    });
                },
            ));
        let reminders = match &self.event {
            Some((event, _)) => event.reminder_minutes.is_some() || event.invited != Some(true),
            None => own.is_none_or(|one| one.reminders_available != Some(false)),
        };
        let remind = reminders.then(|| {
            let field = reminder(
                self.reminder,
                self.own_reminder,
                &self.minutes,
                move |lead, window, cx| {
                    reminded.update(cx, |this, cx| {
                        this.own_reminder = lead == Lead::Own;
                        this.reminder = match lead {
                            Lead::Off => None,
                            Lead::Usual(minutes) => Some(minutes),
                            Lead::Own => {
                                let minutes = this.reminder.unwrap_or(15);
                                this.minutes.update(cx, |field, cx| {
                                    field.set_value(minutes.to_string(), window, cx);
                                });
                                Some(minutes)
                            }
                        };
                        cx.notify();
                    });
                },
                cx,
            );
            line("notifications", field, cx)
        });
        column()
            .gap(px(10.))
            .child(line("event", where_it_is, cx))
            .child(line("lock", how, cx))
            .children(remind)
    }
    /// The same in one line, for the small form.
    pub(crate) fn draw_settings_line(&self, cx: &mut Context<Self>) -> Div {
        let own = self.own_calendar();
        let name = own.map(|one| one.name.clone()).unwrap_or_default();
        let ground = color(
            self.color
                .as_deref()
                .or(own.map(|one| one.color.as_str()))
                .unwrap_or_default(),
        );
        let mut said = vec![
            cx.text(if self.is_busy(cx) {
                "calendar.busy"
            } else {
                "calendar.free"
            })
            .to_string(),
            cx.text(&format!("calendar.visibility.{}", self.visibility))
                .to_string(),
        ];
        if let Some(minutes) = self.reminder {
            said.push(lead_text(minutes, cx).to_string());
        }
        let body = column()
            .id("options")
            .role(gpui::Role::Button)
            .tab_index(0)
            .relative()
            .cursor_pointer()
            .px(px(6.))
            .py(px(3.))
            .ml(px(-6.))
            .rounded(px(6.))
            .hover(|line| line.bg(cx.paint().surface_container))
            .child(
                row()
                    .gap(px(8.))
                    .child(name)
                    .child(div().size(px(12.)).rounded_full().bg(ground)),
            )
            .child(quiet(said.join(" · "), cx))
            .on_click(cx.listener(|this, _, _, cx| {
                this.settings_open = true;
                cx.notify();
            }))
            .named("options");
        line("event", body, cx)
    }

    /// Which list a to-do goes to.
    pub(crate) fn draw_list(&self, cx: &mut Context<Self>) -> Div {
        let lists = self.lists.iter().map(|one| {
            // The first list has a name the server gave it, which is said in the person's language.
            let name = if one.primary && one.title == "My tasks" {
                cx.text("calendar.tasks.myTasks")
            } else {
                one.title.clone().into()
            };
            (one.id.clone(), name)
        });
        let this = cx.entity();
        let lists = choice(
            "task-list",
            cx.text("calendar.tasks.list"),
            lists.collect(),
            &self.list,
            true,
            move |list, _, cx| {
                this.update(cx, |this, cx| {
                    this.list = list;
                    cx.notify();
                });
            },
        );
        line("checklist", row().child(lists), cx)
    }

    pub(crate) fn draw_problem(&self, cx: &Context<Self>) -> Option<Div> {
        let problem = self.problem.clone()?;
        let paint = cx.paint();
        Some(
            div()
                .relative()
                .px(px(12.))
                .py(px(8.))
                .rounded(px(8.))
                .bg(paint.error_container)
                .text_color(paint.on_error_container)
                .child(problem)
                .named("form-problem"),
        )
    }
    pub(crate) fn draw_save(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        Button::new("save")
            .primary()
            .loading(self.saving)
            .disabled(self.saving || self.over_limit(cx) || self.calendar.is_empty())
            .label(cx.text("calendar.save"))
            .on_click(cx.listener(|this, _, window, cx| this.save(window, cx)))
            .named("save")
    }
}
