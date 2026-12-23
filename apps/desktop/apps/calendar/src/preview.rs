//! A week as it is offered on a booking page: the hours that are given, and what is taken of them already.

use crate::{
    layout::{View, add_days, days_of, step},
    model::{instant, iso},
    periods::on_day,
};
use gpui::{
    AnyElement, Context, Div, Render, Role, ScrollHandle, SharedString, Window, div, point,
    prelude::*, px,
};
use gpui_component::{Sizable, button::Button, scroll::ScrollableElement};
use jiff::{Timestamp, civil::Date, tz::TimeZone};
use ows_api::calendar::{FreebusyQuery, FreebusyQueryInput};
use ows_ui::{
    Calls, Named, Paints, When, Words,
    parts::{column, icon_button, quiet, row},
};

const HOUR: f32 = 40.;
const AXIS: f32 = 58.;

pub struct Preview {
    day: Date,
    calendar: String,
    zone: String,
    week: Vec<Vec<(i64, i64)>>,
    own: Vec<(Date, Vec<(i64, i64)>)>,
    duration: i64,
    busy: Vec<(Timestamp, Timestamp)>,
    /// The busy times could not be read.
    unknown: bool,
    asked: String,
    scroll: ScrollHandle,
}
impl Preview {
    pub fn new(day: Date, calendar: String, zone: String, cx: &mut Context<Self>) -> Self {
        let scroll = ScrollHandle::new();
        scroll.set_offset(point(px(0.), px(-HOUR * 7.5)));
        let mut this = Self {
            day,
            calendar,
            zone,
            week: vec![vec![]; 7],
            own: vec![],
            duration: 60,
            busy: vec![],
            unknown: false,
            asked: String::new(),
            scroll,
        };
        this.read(cx);
        this
    }
    pub fn follow(
        &mut self,
        week: Vec<Vec<(i64, i64)>>,
        own: Vec<(Date, Vec<(i64, i64)>)>,
        duration: i64,
        zone: String,
        calendar: String,
        cx: &mut Context<Self>,
    ) {
        self.week = week;
        self.own = own;
        self.duration = duration;
        self.zone = zone;
        self.calendar = calendar;
        self.read(cx);
        cx.notify();
    }
    pub fn turn(&mut self, day: Date, cx: &mut Context<Self>) {
        self.day = day;
        self.read(cx);
        cx.notify();
    }
    fn tz(&self, cx: &gpui::App) -> TimeZone {
        TimeZone::get(&self.zone).unwrap_or_else(|_| cx.clock().zone.clone())
    }
    fn days(&self, cx: &gpui::App) -> Vec<Date> {
        days_of(View::Week, self.day, cx.clock().first_day, true)
    }
    fn read(&mut self, cx: &mut Context<Self>) {
        let (days, zone) = (self.days(cx), self.tz(cx));
        let start = |day: Date| iso(instant(day.at(0, 0, 0, 0), &zone));
        let (from, to) = (start(days[0]), start(add_days(days[6], 1)));
        let asked = format!("{} {from} {to}", self.calendar);
        if self.asked == asked {
            return;
        }
        self.asked = asked.clone();
        self.busy.clear();
        let input = FreebusyQueryInput {
            calendars: Some(vec![self.calendar.clone()]),
            from,
            to,
            time_zone: Some(self.zone.clone()),
            ..Default::default()
        };
        cx.call::<FreebusyQuery>(input, move |this, answer, _| {
            if this.asked != asked {
                return;
            }
            let known = answer
                .ok()
                .and_then(|answer| answer.calendars.into_iter().next());
            let known = known.filter(|one| one.error.is_none());
            this.unknown = known.is_none();
            let spans = known.and_then(|one| one.busy).unwrap_or_default();
            this.busy = spans
                .iter()
                .filter_map(|span| Some((span.start.parse().ok()?, span.end.parse().ok()?)))
                .collect();
        });
    }

    fn draw_day(&self, day: Date, zone: &TimeZone, cx: &Context<Self>) -> Div {
        let paint = cx.paint();
        let clock = cx.clock();
        let offered = on_day(day, &self.week, &self.own);
        let offered = offered.into_iter().filter(|(start, end)| end > start);
        let bands: Vec<_> = offered
            .enumerate()
            .map(|(at, (start, end))| {
                let time = |minutes: i64| {
                    let minutes = minutes % 1440;
                    let time =
                        jiff::civil::Time::new((minutes / 60) as i8, (minutes % 60) as i8, 0, 0);
                    clock.time_as(time.unwrap_or(jiff::civil::Time::midnight()))
                };
                let label = format!("{} \u{2013} {}", time(start), time(end));
                let count = if self.duration > 0 {
                    (end - start) / self.duration
                } else {
                    0
                };
                // One line for each time that can be booked, while they can be told apart.
                let step = self.duration as f32 * HOUR / 60.;
                let lines = (1..=count).filter(|_| step >= 6.).map(|line| {
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .top(px(step * line as f32))
                        .h(px(1.))
                        .bg(paint.surface)
                });
                div()
                    .id(at)
                    .role(Role::Image)
                    .aria_label(SharedString::from(label))
                    .absolute()
                    .left(px(2.))
                    .right(px(2.))
                    .top(px(start as f32 * HOUR / 60.))
                    .h(px((end - start) as f32 * HOUR / 60.))
                    .rounded(px(5.))
                    .overflow_hidden()
                    .bg(paint.primary_container)
                    .children(lines.collect::<Vec<_>>())
                    .named(format!("band {day} {at}"))
            })
            .collect();
        let start = instant(day.at(0, 0, 0, 0), zone);
        let minutes = |at: Timestamp| {
            let local = zone.to_datetime(at);
            crate::layout::minutes_from(day, local).clamp(0, 1440)
        };
        let end = instant(add_days(day, 1).at(0, 0, 0, 0), zone);
        let busy: Vec<_> = self
            .busy
            .iter()
            .filter(|(from, to)| *from < end && *to > start)
            .map(|(from, to)| (minutes(*from), minutes(*to)))
            .filter(|(top, bottom)| bottom > top)
            .map(|(top, bottom)| {
                div()
                    .absolute()
                    .left(px(8.))
                    .right(px(2.))
                    .top(px(top as f32 * HOUR / 60.))
                    .h(px((bottom - top) as f32 * HOUR / 60.))
                    .px(px(4.))
                    .rounded(px(4.))
                    .overflow_hidden()
                    .text_size(px(11.))
                    .bg(paint.surface_container_high)
                    .text_color(paint.on_surface_variant)
                    .child(cx.text("calendar.busy"))
            })
            .collect();
        div()
            .relative()
            .flex_1()
            .min_w_0()
            .h_full()
            .border_l_1()
            .border_color(paint.outline_variant)
            .children(bands)
            .children(busy)
    }
}
impl Render for Preview {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let clock = cx.clock();
        let (days, zone) = (self.days(cx), self.tz(cx));
        let today = zone.to_datetime(Timestamp::now()).date();
        let turned = |by: i32| {
            cx.listener(move |this: &mut Self, _: &gpui::ClickEvent, _, cx| {
                this.turn(step(View::Week, this.day, by), cx);
            })
        };
        let head = row()
            .flex_none()
            .gap(px(6.))
            .p(px(12.))
            .child(
                Button::new("preview-today")
                    .outline()
                    .small()
                    .label(cx.text("calendar.today"))
                    .on_click(cx.listener(move |this, _, _, cx| this.turn(today, cx)))
                    .named("preview-today"),
            )
            .child(
                icon_button(
                    "preview-before",
                    "chevron_left",
                    cx.text("calendar.previous.week"),
                )
                .on_click(turned(-1))
                .named("preview-before"),
            )
            .child(
                icon_button(
                    "preview-after",
                    "chevron_right",
                    cx.text("calendar.next.week"),
                )
                .on_click(turned(1))
                .named("preview-after"),
            )
            .child(div().truncate().child(clock.dates(days[0], days[6])));
        let names: Vec<_> = days
            .iter()
            .map(|day| {
                let on = *day == today;
                column()
                    .flex_1()
                    .min_w_0()
                    .items_center()
                    .text_size(px(12.))
                    .when(on, |name| name.text_color(paint.primary))
                    .child(clock.weekday(day.weekday(), false))
                    .child(day.day().to_string())
            })
            .collect();
        let hours: Vec<_> = (1..24)
            .map(|hour| {
                div()
                    .absolute()
                    .right(px(6.))
                    .top(px(hour as f32 * HOUR - 8.))
                    .text_size(px(10.))
                    .text_color(paint.on_surface_variant)
                    .child(clock.hour(hour))
            })
            .collect();
        let lines: Vec<_> = (1..24)
            .map(|hour| {
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .top(px(hour as f32 * HOUR))
                    .h(px(1.))
                    .bg(paint.outline_variant)
            })
            .collect();
        let columns: Vec<_> = days
            .iter()
            .map(|day| self.draw_day(*day, &zone, cx))
            .collect();
        let grid: AnyElement = row()
            .items_stretch()
            .h(px(HOUR * 24.))
            .child(div().relative().w(px(AXIS)).flex_none().children(hours))
            .child(
                row()
                    .relative()
                    .flex_1()
                    .items_stretch()
                    .children(lines)
                    .children(columns),
            )
            .into_any_element();
        let trouble = self
            .unknown
            .then(|| quiet(cx.text("calendar.schedule.busyError"), cx));
        column()
            .relative()
            .size_full()
            .child(head)
            .child(
                row()
                    .flex_none()
                    .pb(px(6.))
                    .border_b_1()
                    .border_color(paint.outline_variant)
                    .child(div().w(px(AXIS)).flex_none())
                    .children(names),
            )
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(
                        div()
                            .id("preview-hours")
                            .size_full()
                            .overflow_y_scroll()
                            .track_scroll(&self.scroll)
                            .child(grid),
                    )
                    .vertical_scrollbar(&self.scroll),
            )
            .child(
                column()
                    .flex_none()
                    .p(px(12.))
                    .child(quiet(self.zone.clone(), cx))
                    .child(quiet(cx.text("calendar.schedule.previewHint"), cx))
                    .children(trouble),
            )
            .named("preview")
    }
}
