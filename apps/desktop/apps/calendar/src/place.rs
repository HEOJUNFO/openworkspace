//! Where the person works from: on one day, or on the same days of every week.

use crate::{
    choice::{choice, tab},
    dialogs::problem_text,
    times::day_chip,
};
use gpui::{
    AppContext, Context, Entity, EventEmitter, Render, SharedString, Subscription, Window, div,
    prelude::*, px,
};
use gpui_component::{
    Disableable, Sizable, WindowExt,
    button::{Button, ButtonVariants},
    date_picker::{DatePickerEvent, DatePickerState},
    input::{Input, InputState},
};
use jiff::civil::Date;
use ows_api::calendar::{
    BuildingList, BuildingListInput, WorklocationClear, WorklocationClearInput, WorklocationSet,
    WorklocationSetInput, building_list::Building, freebusy_query::WorkingLocation,
};
use ows_client::CallError;
use ows_ui::{
    Calls, Named, Words,
    parts::{Ask, column, field, row, toast},
    pick::date_field,
};

pub struct PlaceChanged;

pub struct WorkPlace {
    weekly: bool,
    date: Date,
    dates: Entity<DatePickerState>,
    /// Monday is 1 and Sunday 7, as the server counts.
    weekdays: Vec<i64>,
    kind: String,
    building: Option<String>,
    buildings: Vec<Building>,
    label: Entity<InputState>,
    problem: Option<SharedString>,
    sending: bool,
    _heard: Subscription,
}
impl EventEmitter<PlaceChanged> for WorkPlace {}

impl WorkPlace {
    pub fn ask(
        date: Date,
        known: Option<&WorkingLocation>,
        window: &mut Window,
        cx: &mut gpui::App,
    ) -> Entity<Self> {
        let view = cx.new(|cx| Self::new(date, known, window, cx));
        let (body, saved) = (view.clone(), view.clone());
        Ask::new(cx.text("calendar.workloc.title"), cx.text("calendar.save")).open(
            move |_, _| body.clone().into_any_element(),
            move |window, cx| {
                saved.update(cx, |this, cx| this.save(window, cx));
                false
            },
            window,
            cx,
        );
        view
    }
    fn new(
        date: Date,
        known: Option<&WorkingLocation>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let hint = cx.text("calendar.workloc.customPlaceholder");
        let own = known.and_then(|one| one.label.clone()).unwrap_or_default();
        let label = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(hint)
                .default_value(own)
        });
        let dates = date_field(Some(date), window, cx);
        let heard = cx.subscribe(&dates, |this: &mut Self, _, event: &DatePickerEvent, cx| {
            let DatePickerEvent::Change(value) = event;
            if let Some(date) = value.start().map(|start| start.date()) {
                this.date = date;
                cx.notify();
            }
        });
        cx.call::<BuildingList>(BuildingListInput {}, |this, answer, _| {
            this.buildings = answer.map(|answer| answer.buildings).unwrap_or_default();
            let first = this.buildings.first().map(|one| one.id.clone());
            this.building = this.building.take().or(first);
        });
        Self {
            weekly: false,
            date,
            dates,
            weekdays: vec![1, 2, 3, 4, 5],
            kind: known.map_or_else(|| "office".into(), |one| one.kind.clone()),
            building: known.and_then(|one| one.building_id.clone()),
            buildings: vec![],
            label,
            problem: None,
            sending: false,
            _heard: heard,
        }
    }
    /// The one day, or the days of the week.
    fn when(&self) -> (Option<String>, Option<Vec<i64>>) {
        if self.weekly {
            (None, Some(self.weekdays.clone()))
        } else {
            (Some(self.date.to_string()), None)
        }
    }
    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let label = self.label.read(cx).value().trim().to_owned();
        let missing = (self.weekly && self.weekdays.is_empty())
            || (self.kind == "building" && self.building.is_none())
            || (self.kind == "custom" && label.is_empty());
        if missing || self.sending {
            return;
        }
        self.sending = true;
        let (date, weekdays) = self.when();
        let input = WorklocationSetInput {
            building_id: self.building.clone().filter(|_| self.kind == "building"),
            date,
            weekdays,
            label: Some(label).filter(|_| self.kind == "custom"),
            kind: self.kind.clone(),
        };
        cx.call_in::<WorklocationSet>(window, input, |this, answer, window, cx| {
            this.done(answer.err(), "calendar.workloc.saved", window, cx);
        });
    }
    fn clear(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.sending = true;
        let (date, weekdays) = self.when();
        let input = WorklocationClearInput { date, weekdays };
        cx.call_in::<WorklocationClear>(window, input, |this, answer, window, cx| {
            this.done(answer.err(), "calendar.workloc.cleared", window, cx);
        });
    }
    fn done(
        &mut self,
        error: Option<CallError>,
        said: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.sending = false;
        match error {
            None => {
                window.close_dialog(cx);
                toast(cx.text(said), window, cx);
                cx.emit(PlaceChanged);
            }
            Some(error) => self.problem = Some(cx.problem(&error)),
        }
    }
}

impl Render for WorkPlace {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let modes = [
            ("this-day", "calendar.workloc.thisDay", false),
            ("weekly", "calendar.workloc.weeklyRepeat", true),
        ]
        .map(|(name, text, weekly)| {
            tab(name, cx.text(text), self.weekly == weekly, cx)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.weekly = weekly;
                    cx.notify();
                }))
                .named(name)
        });
        let when = if self.weekly {
            let days = (1..=7).map(|day| {
                let on = self.weekdays.contains(&day);
                let text = cx.text(&format!("calendar.workloc.day.{day}"));
                day_chip(
                    format!("weekday {day}"),
                    text.to_string(),
                    text.to_string(),
                    on,
                    cx,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    if on {
                        this.weekdays.retain(|one| *one != day);
                    } else {
                        this.weekdays.push(day);
                        this.weekdays.sort_unstable();
                    }
                    cx.notify();
                }))
            });
            let days: Vec<_> = days.collect();
            field(
                cx.text("calendar.workloc.weekdays"),
                row().flex_wrap().gap(px(6.)).children(days),
                cx,
            )
        } else {
            field(
                cx.text("calendar.workloc.date"),
                div()
                    .relative()
                    .w(px(180.))
                    .child(gpui_component::date_picker::DatePicker::new(&self.dates))
                    .named("place-date"),
                cx,
            )
        };
        let this = cx.entity();
        let kinds = ["office", "home", "building", "custom"]
            .into_iter()
            .filter(|kind| *kind != "building" || !self.buildings.is_empty())
            .map(|kind| {
                let text = cx.text(&format!("calendar.workloc.kind.{kind}"));
                (kind.to_owned(), text)
            })
            .collect();
        let kind = choice(
            "place-kind",
            cx.text("calendar.workloc.location"),
            kinds,
            &self.kind,
            true,
            move |kind, _, cx| {
                this.update(cx, |this, cx| {
                    this.kind = kind;
                    cx.notify();
                });
            },
        );
        let building = (self.kind == "building").then(|| {
            let this = cx.entity();
            let options = self.buildings.iter();
            let options = options
                .map(|one| (Some(one.id.clone()), one.name.clone().into()))
                .collect();
            let choice = choice(
                "building",
                cx.text("calendar.admin.building"),
                options,
                &self.building,
                true,
                move |id, _, cx| {
                    this.update(cx, |this, cx| {
                        this.building = id;
                        cx.notify();
                    });
                },
            );
            field(cx.text("calendar.admin.building"), choice, cx)
        });
        let label = (self.kind == "custom").then(|| {
            let input = div()
                .relative()
                .child(Input::new(&self.label))
                .named("place-label");
            field(cx.text("calendar.workloc.customLabel"), input, cx)
        });
        column()
            .gap(px(14.))
            .child(row().gap(px(4.)).children(modes))
            .child(when)
            .child(field(cx.text("calendar.workloc.location"), kind, cx))
            .children(building)
            .children(label)
            .children(problem_text(self.problem.as_ref(), cx))
            .child(
                row().child(
                    Button::new("clear-place")
                        .link()
                        .small()
                        .disabled(self.sending)
                        .label(cx.text("calendar.workloc.clear"))
                        .on_click(cx.listener(|this, _, window, cx| this.clear(window, cx)))
                        .named("clear-place"),
                ),
            )
    }
}
