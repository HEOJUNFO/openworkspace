//! Calendar: the days with what is on them, a list of calendars beside them, and the events in full. The page's app is
//! `modules/calendar/client/Calendar.tsx`; to-dos stand among the events with their planned hours and due dates.

mod blocks;
mod booking;
mod choice;
mod details;
mod dialogs;
mod drag;
mod editor;
mod facts;
mod fields;
mod files;
mod form;
mod guests;
mod helper;
mod hours;
mod insights;
mod known;
mod lanes;
mod layout;
mod links;
mod mail;
mod marks;
mod model;
mod month;
mod outside;
mod overview;
mod periods;
mod place;
mod preview;
mod questions;
mod save;
mod schedule;
mod schedule_form;
mod schedules;
mod search;
mod sharing;
mod side;
mod slot;
mod stage;
mod tasks;
mod times;
mod turn;
mod words;

use drag::{Drag, Ghost};
use gpui::{
    AnyElement, App, AppContext, Bounds, Context, Entity, FocusHandle, IntoElement, Pixels, Render,
    ScrollHandle, SharedString, Subscription, Task, Window, div, point, prelude::*, px,
};
use jiff::{Timestamp, civil::Date, tz::TimeZone};
use layout::{Laid, Placed, View, add_days};
use model::{Shown, due_of, plan_of};
use ows_api::{
    calendar::{
        CalendarList, CalendarListInput, EventList, EventListInput, FreebusyQuery,
        FreebusyQueryInput, WorklocationList, WorklocationListInput,
        calendar_list::Calendar as Shared,
        freebusy_query::{Calendar as Busy, WorkingLocation},
    },
    todos::{ItemList, ItemListInput, item_list::Item},
};
use ows_ui::{
    Calls, Entry, Loaded, Named, Paints, Route, When, Words, Workspace, page,
    parts::{column, failed, row, waiting},
    pick::{Chosen, People},
};
use serde::{Deserialize, Serialize};
use std::{
    cell::Cell,
    collections::{BTreeSet, HashMap},
    rc::Rc,
    time::Duration,
};

pub fn entry() -> Entry {
    ows_ui::texts::add(
        include_str!("../texts/en.json"),
        include_str!("../texts/zh-CN.json"),
    );
    Entry {
        id: "calendar",
        name: "calendar.name",
        icon: "calendar_month",
        module: "calendar",
        routes: &["calendar"],
        pinned: true,
        admins: false,
        page: page!(Calendar),
    }
}

/// What the person chose to see, kept on this computer.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
struct Kept {
    hidden: BTreeSet<String>,
    no_weekends: bool,
    no_done: bool,
    followed: bool,
}

/// What a block or a bar stands for.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Thing {
    /// An event, by its place among those read.
    Event(usize),
    /// The planned hours of a to-do.
    Plan(usize),
}
/// A to-do that is due on a shown day, and the minute where a time is said.
#[derive(Clone, Debug)]
struct DueMark {
    todo: usize,
    day: usize,
    minutes: Option<i32>,
}
/// When someone else is busy, on one day.
#[derive(Clone, Debug)]
struct BusyBlock {
    who: SharedString,
    day: usize,
    top: i32,
    bottom: i32,
}

/// Where everything stands. It is worked out when something changes, and drawn as often as the window is.
#[derive(Default)]
struct Drawn {
    days: Vec<Date>,
    things: Vec<Thing>,
    placed: Vec<Placed>,
    laid: Laid,
    due: Vec<DueMark>,
    busy: Vec<BusyBlock>,
    /// For the month: what is on each day.
    on: Vec<Vec<usize>>,
    /// For the list of what is coming up: the day and what is on it, in order.
    agenda: Vec<(usize, usize)>,
    /// For the small months: the days that have events.
    busy_days: BTreeSet<Date>,
}

/// Where the days were last drawn in the window, for the pointer to find a day and an hour.
#[derive(Default)]
struct Places {
    hours: Cell<Bounds<Pixels>>,
    long: Cell<Bounds<Pixels>>,
    month: Cell<Bounds<Pixels>>,
}

pub struct Calendar {
    view: View,
    date: Date,
    /// The month of the small calendar, by its first day.
    small: Date,
    focus: FocusHandle,
    calendars: Loaded<Vec<Shared>>,
    events: Loaded<Vec<Shown>>,
    /// Which days were asked for last: an answer for others comes too late.
    asked: String,
    todos: Vec<Item>,
    locations_on: bool,
    locations: HashMap<Date, WorkingLocation>,
    met: Entity<People>,
    /// When others are busy, by the person or the calendar.
    busy: Vec<Busy>,
    kept: Kept,
    /// The one calendar a link asked for.
    only: Option<String>,
    /// The occurrence a link leads to.
    marked: Option<String>,
    drawn: Drawn,
    places: Rc<Places>,
    hours: ScrollHandle,
    drag: Option<Drag>,
    /// The last press ended a drag: its click opens nothing.
    dragged: bool,
    /// The place of what is being made, while its form is open, and its title so far.
    ghost: Option<Ghost>,
    ghost_title: Option<SharedString>,
    float: Option<stage::Float>,
    full: Option<stage::Full>,
    /// A link that waits for the calendars.
    link: Option<Route>,
    /// Something a link asked for that is not there.
    trouble: Option<SharedString>,
    /// The parts of the list that are folded.
    closed: BTreeSet<&'static str>,
    _heard: Vec<Subscription>,
    _minute: Task<()>,
}

impl Calendar {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let today = cx.clock().now().date();
        let hint = cx.text("calendar.searchPeople");
        let mine = Workspace::of(cx).me.user.id.clone();
        let met = cx.new(|cx| People::new(hint, window, cx).without([mine]));
        let heard = vec![
            // A guest is not told of a change to an event on another person's calendar, but is notified of it.
            cx.follow(
                &[
                    "calendar.",
                    "projects.project.",
                    "authorization.access.",
                    "notifications.notification.created",
                ],
                Self::read,
            ),
            cx.follow(&["todos."], Self::read_todos),
            cx.subscribe(&met, |this, _, _: &Chosen, cx| this.read_busy(cx)),
        ];
        let kept = Workspace::of(cx)
            .store
            .choice(&Self::choice(cx))
            .unwrap_or_default();
        let hours = ScrollHandle::new();
        hours.set_offset(point(px(0.), px(-hours::HOUR * 6.5)));
        let mut this = Self {
            view: View::Week,
            date: today,
            small: today.first_of_month(),
            focus: cx.focus_handle(),
            calendars: Loaded::Waiting,
            events: Loaded::Waiting,
            asked: String::new(),
            todos: vec![],
            locations_on: false,
            locations: HashMap::new(),
            met,
            busy: vec![],
            kept,
            only: None,
            marked: None,
            drawn: Drawn::default(),
            places: Rc::default(),
            hours,
            drag: None,
            dragged: false,
            ghost: None,
            ghost_title: None,
            float: None,
            full: None,
            link: None,
            trouble: None,
            closed: BTreeSet::new(),
            _heard: heard,
            _minute: Self::every_minute(cx),
        };
        this.arrange(cx);
        this.read(cx);
        // Its keys work from the start.
        window.focus(&this.focus, cx);
        this
    }

    /// The line of the current time moves on.
    fn every_minute(cx: &mut Context<Self>) -> Task<()> {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_secs(60))
                    .await;
                if this.update(cx, |_, cx| cx.notify()).is_err() {
                    break;
                }
            }
        })
    }

    fn choice(cx: &App) -> String {
        format!("calendar {}", Workspace::of(cx).account())
    }
    fn keep(&mut self, cx: &mut Context<Self>) {
        let name = Self::choice(cx);
        Workspace::of(cx).store.choose(&name, &self.kept);
        self.arrange(cx);
        cx.notify();
    }

    fn zone(cx: &App) -> TimeZone {
        cx.clock().zone.clone()
    }
    fn zone_name(cx: &App) -> String {
        cx.clock().zone.iana_name().unwrap_or("UTC").to_owned()
    }
    fn days(&self, cx: &App) -> Vec<Date> {
        layout::days_of(
            self.view,
            self.date,
            cx.clock().first_day,
            !self.kept.no_weekends,
        )
    }
    /// The instants the shown days begin and end at.
    fn range(&self, cx: &App) -> (String, String) {
        let zone = Self::zone(cx);
        let days = self.days(cx);
        let start = |day: Date| model::iso(model::instant(day.at(0, 0, 0, 0), &zone));
        (
            start(days[0]),
            start(add_days(*days.last().unwrap_or(&days[0]), 1)),
        )
    }

    fn read(&mut self, cx: &mut Context<Self>) {
        cx.read::<CalendarList>("", CalendarListInput {}, |this, answer, cx| {
            this.calendars.take(answer);
            this.read_busy(cx);
            this.arrange(cx);
        });
        self.read_days(cx);
    }

    /// Reads what is on the days that are shown.
    fn read_days(&mut self, cx: &mut Context<Self>) {
        let (from, to) = self.range(cx);
        let zone = Self::zone_name(cx);
        let asked = format!("{from} {to} {zone}");
        if self.asked != asked {
            self.events = Loaded::Waiting;
            self.asked = asked.clone();
        }
        let input = EventListInput {
            from: Some(from),
            to: Some(to),
            time_zone: Some(zone),
            ..Default::default()
        };
        cx.read::<EventList>(&asked.clone(), input, move |this, answer, cx| {
            if this.asked != asked {
                return;
            }
            this.events.take(answer.map(|answer| {
                answer
                    .occurrences
                    .unwrap_or_default()
                    .into_iter()
                    .filter_map(Shown::of)
                    .collect()
            }));
            this.arrange(cx);
        });
        self.read_todos(cx);
        self.read_places(cx);
        self.read_busy(cx);
    }

    fn read_todos(&mut self, cx: &mut Context<Self>) {
        if !Workspace::of(cx).has("todos") {
            return;
        }
        let (from, to) = self.range(cx);
        let asked = self.asked.clone();
        let input = ItemListInput {
            from: Some(from),
            to: Some(to),
            time_zone: Some(Self::zone_name(cx)),
            ..Default::default()
        };
        cx.read::<ItemList>(
            &format!("calendar {asked}"),
            input,
            move |this, answer, cx| {
                if this.asked == asked
                    && let Ok(answer) = answer
                {
                    this.todos = answer.items;
                    this.arrange(cx);
                }
            },
        );
    }

    fn read_places(&mut self, cx: &mut Context<Self>) {
        let days = self.days(cx);
        let last = match self.view {
            View::Year => days[0],
            _ => days[days.len() - 1],
        };
        let input = WorklocationListInput {
            from: days[0].to_string(),
            to: last.to_string(),
            people: None,
        };
        let me = Workspace::of(cx).me.user.id.clone();
        cx.call::<WorklocationList>(input, move |this, answer, _| {
            let Ok(answer) = answer else { return };
            this.locations_on = answer.enabled;
            this.locations = answer
                .people
                .into_iter()
                .filter(|one| one.person == me)
                .flat_map(|one| one.locations)
                .filter_map(|at| Some((at.date.parse().ok()?, at)))
                .collect();
        });
    }

    /// Reads when those the person meets with are busy, and the calendars that show only that.
    fn read_busy(&mut self, cx: &mut Context<Self>) {
        let people = self.met.read(cx).ids();
        let calendars: Vec<_> = self
            .calendars
            .ready()
            .into_iter()
            .flatten()
            .filter(|one| one.access == "freeBusy" && !self.kept.hidden.contains(&one.id))
            .map(|one| one.id.clone())
            .collect();
        if !self.view.has_hours() || (people.is_empty() && calendars.is_empty()) {
            self.busy.clear();
            self.arrange(cx);
            return;
        }
        let (from, to) = self.range(cx);
        let asked = self.asked.clone();
        let zone = Self::zone_name(cx);
        // People and calendars are asked for apart: a refusal of one leaves the other.
        self.busy.clear();
        for (people, calendars) in [(people, vec![]), (vec![], calendars)] {
            if people.is_empty() && calendars.is_empty() {
                continue;
            }
            let some = |ids: Vec<String>| (!ids.is_empty()).then_some(ids);
            let input = FreebusyQueryInput {
                people: some(people),
                calendars: some(calendars),
                from: from.clone(),
                to: to.clone(),
                time_zone: Some(zone.clone()),
                exclude_event_id: None,
            };
            let asked = asked.clone();
            cx.call::<FreebusyQuery>(input, move |this, answer, cx| {
                if let Ok(answer) = answer
                    && this.asked == asked
                {
                    let same = |one: &Busy, other: &Busy| {
                        one.person == other.person && one.calendar == other.calendar
                    };
                    this.busy
                        .retain(|one| !answer.calendars.iter().any(|other| same(one, other)));
                    this.busy.extend(answer.calendars);
                    this.arrange(cx);
                }
            });
        }
    }

    fn calendar(&self, id: &str) -> Option<&Shared> {
        self.calendars.ready()?.iter().find(|one| one.id == id)
    }
    fn all(&self) -> &[Shown] {
        self.events.ready().map_or(&[], Vec::as_slice)
    }
    fn is_shown(&self, one: &Shown) -> bool {
        match &self.only {
            Some(only) => one.it.calendar == *only,
            None => one.it.invited == Some(true) || !self.kept.hidden.contains(&one.it.calendar),
        }
    }
    /// The person's own to-dos are on their calendar, what they follow where they asked for it, and a space's board
    /// is not.
    fn is_shown_todo(&self, item: &Item, cx: &App) -> bool {
        if (self.kept.no_done && item.state == "done") || self.kept.hidden.contains(&item.list) {
            return false;
        }
        if let Some(only) = &self.only {
            return item.list == *only;
        }
        let me = &Workspace::of(cx).me.user.id;
        if item.owner.id == *me {
            true
        } else if item.following == Some(true) {
            self.kept.followed
        } else if item.list.starts_with("space:") {
            false
        } else {
            self.kept.followed || !item.related.iter().any(|one| one.id == *me)
        }
    }

    /// Works out where everything stands.
    fn arrange(&mut self, cx: &App) {
        let zone = Self::zone(cx);
        let days = self.days(cx);
        let (mut things, mut placed, mut due) = (vec![], vec![], vec![]);
        for (at, one) in self.all().iter().enumerate() {
            if self.is_shown(one) {
                things.push(Thing::Event(at));
                placed.push(one.placed.clone());
            }
        }
        for (at, item) in self.todos.iter().enumerate() {
            if !self.is_shown_todo(item, cx) {
                continue;
            }
            if let Some(plan) = plan_of(item) {
                things.push(Thing::Plan(at));
                placed.push(plan);
            }
            if item.state != "pending"
                && let Some((date, minutes)) = due_of(item, &zone)
                && let Some(day) = days.iter().position(|day| *day == date)
            {
                due.push(DueMark {
                    todo: at,
                    day,
                    minutes,
                });
            }
        }
        // What is due at a time comes last, as its labels are numbered after everything that is placed.
        due.sort_by_key(|mark| mark.minutes.is_some());
        let labels: Vec<_> = due
            .iter()
            .filter_map(|mark| {
                let (top, bottom) = hours::label_of(mark.minutes?);
                Some((mark.day, top, bottom))
            })
            .collect();
        let laid = if self.view.has_hours() {
            layout::lay_out(&placed, &labels, &days, &zone)
        } else {
            Laid::default()
        };
        let listed = matches!(self.view, View::Month | View::Schedule);
        let on: Vec<Vec<usize>> = days
            .iter()
            .filter(|_| listed)
            .map(|day| layout::on_date(&placed, *day, &zone))
            .collect();
        let agenda = on
            .iter()
            .enumerate()
            .flat_map(|(day, on)| on.iter().map(move |at| (day, *at)))
            .collect();
        self.drawn = Drawn {
            busy: self.busy_blocks(&days, &zone, cx),
            busy_days: self.busy_days(&placed, &zone),
            on,
            agenda,
            days,
            things,
            placed,
            laid,
            due,
        };
    }

    /// The days of the shown year that have something on them.
    fn busy_days(&self, placed: &[Placed], zone: &TimeZone) -> BTreeSet<Date> {
        if self.view != View::Year {
            return BTreeSet::new();
        }
        placed
            .iter()
            .flat_map(|one| {
                let (first, last) = one.dates(zone);
                (0..=layout::days_between(first, last)).map(move |day| add_days(first, day))
            })
            .collect()
    }

    fn busy_blocks(&self, days: &[Date], zone: &TimeZone, cx: &App) -> Vec<BusyBlock> {
        let met = self.met.read(cx).chosen();
        let mut blocks = vec![];
        for one in &self.busy {
            let who = match &one.person {
                Some(person) => met
                    .iter()
                    .find(|known| known.id == *person)
                    .map(|known| known.name.clone()),
                None => self.calendar(&one.calendar).map(|known| known.name.clone()),
            };
            let Some(who) = who.map(SharedString::from) else {
                continue;
            };
            for span in one.busy.iter().flatten() {
                let at = |text: &str| text.parse::<Timestamp>().ok();
                let (Some(start), Some(end)) = (at(&span.start), at(&span.end)) else {
                    continue;
                };
                for (from, to) in layout::wall_times(start, end, zone) {
                    for (day, date) in days.iter().enumerate() {
                        let top = layout::minutes_from(*date, from).max(0);
                        let bottom = layout::minutes_from(*date, to).min(layout::DAY);
                        if top < bottom {
                            blocks.push(BusyBlock {
                                who: who.clone(),
                                day,
                                top,
                                bottom,
                            });
                        }
                    }
                }
            }
        }
        blocks
    }
}

impl Calendar {
    fn draw_view(&mut self, cx: &mut Context<Self>) -> AnyElement {
        match &self.events {
            Loaded::Failed(error) => {
                let again = cx.listener(|this, _, _, cx| {
                    this.events = Loaded::Waiting;
                    this.read(cx);
                    cx.notify();
                });
                return failed(error, again, cx).into_any_element();
            }
            Loaded::Waiting if matches!(self.view, View::Schedule) => {
                return waiting(cx).into_any_element();
            }
            Loaded::Waiting | Loaded::Ready(_) => {}
        }
        match self.view {
            View::Month => self.draw_month(cx),
            View::Year => self.draw_year(cx),
            View::Schedule => self.draw_schedule(cx),
            View::Day | View::Week | View::FourDays => self.draw_hours(cx),
        }
    }
}

impl Render for Calendar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.go_on(window, cx);
        let paint = cx.paint();
        let main = match &self.full {
            Some(full) => div().size_full().child(full.view.clone()),
            None => column()
                .size_full()
                .child(self.draw_head(cx))
                .children(self.draw_trouble(cx))
                .child(div().flex_1().min_h_0().child(self.draw_view(cx))),
        };
        row()
            .id("calendar")
            .key_context("Calendar")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key))
            // A press begins anew: what was dragged before no longer keeps a click from opening something.
            .capture_any_mouse_down(cx.listener(|this, _, _, _| this.dragged = false))
            .relative()
            .items_stretch()
            .size_full()
            .child(self.draw_side(cx))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .bg(paint.surface)
                    .child(main),
            )
            .children(self.draw_drag(cx))
            .children(self.draw_float(window, cx))
            .named("calendar")
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_text_is_there_in_both_languages() {
        ows_ui::texts::check(
            include_str!("../texts/en.json"),
            include_str!("../texts/zh-CN.json"),
            &[
                include_str!("blocks.rs"),
                include_str!("booking.rs"),
                include_str!("details.rs"),
                include_str!("dialogs.rs"),
                include_str!("drag.rs"),
                include_str!("editor.rs"),
                include_str!("facts.rs"),
                include_str!("fields.rs"),
                include_str!("files.rs"),
                include_str!("form.rs"),
                include_str!("guests.rs"),
                include_str!("helper.rs"),
                include_str!("hours.rs"),
                include_str!("insights.rs"),
                include_str!("lanes.rs"),
                include_str!("lib.rs"),
                include_str!("links.rs"),
                include_str!("mail.rs"),
                include_str!("model.rs"),
                include_str!("month.rs"),
                include_str!("outside.rs"),
                include_str!("overview.rs"),
                include_str!("place.rs"),
                include_str!("preview.rs"),
                include_str!("questions.rs"),
                include_str!("save.rs"),
                include_str!("schedule.rs"),
                include_str!("schedule_form.rs"),
                include_str!("schedules.rs"),
                include_str!("search.rs"),
                include_str!("sharing.rs"),
                include_str!("side.rs"),
                include_str!("stage.rs"),
                include_str!("tasks.rs"),
                include_str!("times.rs"),
                include_str!("turn.rs"),
                include_str!("words.rs"),
            ],
            &["calendar."],
        );
    }
}
