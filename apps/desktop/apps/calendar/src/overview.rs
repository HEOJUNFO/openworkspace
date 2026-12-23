//! The views from further away: a year of small months, and what is coming up as a list.

use crate::{
    Calendar, Thing,
    layout::{View, month_days},
    model::{color, title_of},
};
use gpui::{
    AnyElement, Context, Div, FontWeight, Hsla, MouseButton, Role, SharedString, Stateful, div,
    prelude::*, px, uniform_list,
};
use gpui_component::scroll::ScrollableElement;
use jiff::civil::Date;
use ows_ui::{
    Named, Paints, When, Words,
    parts::{column, empty, row, symbol},
};
use std::{ops::Range, rc::Rc};

/// What a press on a day does.
type Press = Rc<dyn Fn(&mut Calendar, Date, &mut gpui::Window, &mut Context<Calendar>)>;

/// How a small month is drawn: where it stands decides its colors and what a day's press does.
pub(crate) struct Small {
    /// Tells the days of one small month from those of another.
    pub name: &'static str,
    pub cell: f32,
    pub ink: Hsla,
    pub hover: Hsla,
    /// The day the calendar is on, and its colors.
    pub chosen: Option<(Date, Hsla, Hsla)>,
    pub press: Press,
}

impl Calendar {
    /// The weeks of a month as a small table of dates, with a dot under those that have events.
    pub(crate) fn draw_small(&self, month: Date, small: &Small, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let clock = cx.clock();
        let today = clock.now().date();
        let days = month_days(month, clock.first_day);
        let heads: Vec<_> = days[..7]
            .iter()
            .map(|day| {
                row()
                    .flex_1()
                    .justify_center()
                    .h(px(small.cell - 4.))
                    .text_size(px(10.))
                    .text_color(small.ink.opacity(0.75))
                    .child(clock.weekday(day.weekday(), true))
            })
            .collect();
        let weeks: Vec<_> = days
            .chunks(7)
            .map(|week| {
                let cells: Vec<_> = week
                    .iter()
                    .map(|day| self.draw_small_day(*day, month, today, small, cx))
                    .collect();
                row().children(cells)
            })
            .collect();
        column()
            .w_full()
            .text_color(small.ink)
            .child(row().children(heads))
            .children(weeks)
            .text_size(px(11.))
            .border_color(paint.outline_variant)
    }

    fn draw_small_day(
        &self,
        day: Date,
        month: Date,
        today: Date,
        small: &Small,
        cx: &mut Context<Self>,
    ) -> Div {
        let paint = cx.paint();
        let outside = day.month() != month.month();
        let busy = !outside && self.drawn.busy_days.contains(&day);
        let press = small.press.clone();
        let hover = small.hover;
        let name = format!("{} {day}", small.name);
        let dot = if day == today {
            paint.on_primary
        } else {
            paint.primary
        };
        let label = cx.clock().day_of(day);
        row().flex_1().justify_center().child(
            row()
                .id(SharedString::from(name.clone()))
                .role(Role::Button)
                .aria_label(SharedString::from(label))
                .relative()
                .justify_center()
                .size(px(small.cell))
                .rounded_full()
                .cursor_pointer()
                .map(|cell| {
                    if day == today {
                        cell.bg(paint.primary).text_color(paint.on_primary)
                    } else if let Some((_, ground, ink)) =
                        small.chosen.filter(|(chosen, ..)| *chosen == day)
                    {
                        cell.bg(ground).text_color(ink)
                    } else {
                        cell.hover(move |cell| cell.bg(hover))
                    }
                })
                .when(outside, |cell| cell.opacity(0.55))
                .child(day.day().to_string())
                .when(busy, |cell| {
                    cell.child(
                        div()
                            .absolute()
                            .bottom(px(2.))
                            .left(px(small.cell / 2. - 2.))
                            .size(px(4.))
                            .rounded_full()
                            .bg(dot),
                    )
                })
                .on_click(cx.listener(move |this, _, window, cx| press(this, day, window, cx)))
                // A date outside its month stands in the next one too.
                .when(!outside, |cell| cell.named(name)),
        )
    }

    pub(crate) fn draw_year(&self, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let small = Small {
            name: "year",
            cell: 26.,
            ink: paint.on_surface,
            hover: paint.surface_container,
            chosen: None,
            press: Rc::new(|this, day, window, cx| this.turn(View::Day, day, window, cx)),
        };
        let months: Vec<_> = (1..=12)
            .map(|month| {
                let first = Date::constant(self.date.year(), month, 1);
                column()
                    .w(px(224.))
                    .gap(px(4.))
                    .child(
                        div()
                            .px(px(8.))
                            .font_weight(FontWeight::MEDIUM)
                            .child(cx.clock().month_of(first, false)),
                    )
                    .child(self.draw_small(first, &small, cx))
            })
            .collect();
        div()
            .size_full()
            .overflow_y_scrollbar()
            .child(
                row()
                    .flex_wrap()
                    .items_start()
                    .justify_center()
                    .gap_x(px(28.))
                    .gap_y(px(22.))
                    .p(px(20.))
                    .children(months),
            )
            .into_any_element()
    }

    pub(crate) fn draw_schedule(&self, cx: &mut Context<Self>) -> AnyElement {
        if self.drawn.agenda.is_empty() {
            return empty(
                "event_available",
                cx.text("calendar.scheduleEmpty"),
                None,
                cx,
            )
            .named("empty")
            .into_any_element();
        }
        uniform_list(
            "agenda",
            self.drawn.agenda.len(),
            cx.processor(|this, range: Range<usize>, _, cx| {
                range
                    .map(|at| this.draw_agenda_row(at, cx))
                    .collect::<Vec<_>>()
            }),
        )
        .size_full()
        .into_any_element()
    }

    fn draw_agenda_row(&self, at: usize, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let clock = cx.clock();
        let (day, thing) = self.drawn.agenda[at];
        let date = self.drawn.days[day];
        let first = at == 0 || self.drawn.agenda[at - 1].0 != day;
        let today = date == clock.now().date();
        let head = first.then(|| {
            row()
                .id(SharedString::from(format!("agenda {date}")))
                .role(Role::Button)
                .aria_label(SharedString::from(clock.day_of(date)))
                .relative()
                .gap(px(10.))
                .cursor_pointer()
                .child(
                    row()
                        .justify_center()
                        .size(px(32.))
                        .rounded_full()
                        .text_size(px(17.))
                        .map(|number| {
                            if today {
                                number.bg(paint.primary).text_color(paint.on_primary)
                            } else {
                                number.hover(|number| number.bg(paint.surface_container))
                            }
                        })
                        .child(date.day().to_string()),
                )
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(paint.on_surface_variant)
                        .child(format!(
                            "{} \u{b7} {}",
                            clock.month_of(date, false),
                            clock.weekday(date.weekday(), false)
                        )),
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.turn(View::Day, date, window, cx);
                }))
                .named(format!("agenda {date}"))
        });
        let entry = match self.drawn.things[thing] {
            Thing::Event(of) => self.draw_agenda_event(of, cx).into_any_element(),
            Thing::Plan(of) => self.draw_plan(of, None, cx).into_any_element(),
        };
        row()
            .w_full()
            .h(px(40.))
            .px(px(16.))
            .when(first && at > 0, |row| {
                row.border_t_1().border_color(paint.outline_variant)
            })
            .child(div().w(px(190.)).flex_none().children(head))
            .child(div().flex_1().min_w_0().h(px(32.)).child(entry))
    }

    fn draw_agenda_event(&self, of: usize, cx: &mut Context<Self>) -> Stateful<Div> {
        let paint = cx.paint();
        let one = &self.all()[of];
        let clock = cx.clock();
        let when = if one.placed.is_long() {
            cx.text("calendar.allDay")
        } else {
            let time = |at: jiff::Timestamp| clock.at(at.as_millisecond()).time();
            clock
                .times(time(one.placed.start), time(one.placed.end))
                .into()
        };
        let place = one.it.location.clone();
        let title = title_of(&one.it, cx);
        self.pressable(of, cx)
            .size_full()
            .gap(px(12.))
            .px(px(12.))
            .rounded(px(8.))
            .hover(|row| row.bg(paint.surface_container))
            .child(
                div()
                    .size(px(10.))
                    .flex_none()
                    .rounded_full()
                    .bg(color(&one.it.color)),
            )
            .child(
                div()
                    .w(px(150.))
                    .flex_none()
                    .truncate()
                    .text_size(px(12.))
                    .text_color(paint.on_surface_variant)
                    .child(when),
            )
            .when(one.it.meeting == Some(true), |row| {
                row.child(symbol("videocam").size(px(16.)).flex_none())
            })
            .child(div().min_w_0().truncate().child(title))
            .children(place.map(|place| {
                div()
                    .min_w_0()
                    .truncate()
                    .text_size(px(12.))
                    .text_color(paint.on_surface_variant)
                    .child(place)
            }))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
    }
}
