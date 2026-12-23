//! The project's month: what lasts several days as one bar over them, and what does not fit behind a number.

use gpui::{
    AnyElement, App, Context, Entity, FontWeight, IntoElement, MouseButton, MouseDownEvent, Render,
    SharedString, Window, div, prelude::*, px, relative,
};
use gpui_component::{
    Sizable,
    button::{Button, ButtonVariants},
};
use jiff::{ToSpan, civil::Date, tz::TimeZone};
use ows_ui::{
    Calls, Named, Paints, Route, When, Words, open,
    parts::{Pressed, column, icon_button, row, symbol},
};

use crate::{
    axis::{State, between, day_of, days_of, state},
    gantt::{list_day, show},
    goal::{Goal, Record, zone},
    rooms,
    sources::{self, Item, Kind, start_of},
};

/// How many lines a day has room for.
const LANES: usize = 4;
const LANE: f32 = 22.;

/// One bar in a week: the column it begins in, how many it covers and the line it has.
#[derive(Clone, Debug, PartialEq)]
pub struct Bar {
    pub item: usize,
    pub first: i32,
    pub days: i32,
    pub lane: usize,
    /// It goes on before or after the week.
    pub before: bool,
    pub after: bool,
}
/// Puts what a week holds into lines, the longest first, so that no two share a day of a line.
pub fn lanes(items: &[Item], monday: Date, zone: &TimeZone) -> Vec<Bar> {
    let mut found = items
        .iter()
        .enumerate()
        .filter_map(|(at, item)| {
            let (first, last) = days_of(item, zone)?;
            let (first, last) = (between(monday, first), between(monday, last));
            (last >= 0 && first < 7).then(|| Bar {
                item: at,
                first: first.max(0),
                days: last.min(6) - first.max(0) + 1,
                lane: 0,
                before: first < 0,
                after: last > 6,
            })
        })
        .collect::<Vec<_>>();
    found.sort_by_key(|bar| (bar.first, -bar.days, items[bar.item].start));
    let mut taken: Vec<[bool; 7]> = vec![];
    for bar in &mut found {
        let days = bar.first as usize..(bar.first + bar.days) as usize;
        let free = |lane: &[bool; 7]| !lane[days.clone()].iter().any(|day| *day);
        bar.lane = taken.iter().position(free).unwrap_or(taken.len());
        if bar.lane == taken.len() {
            taken.push([false; 7]);
        }
        taken[bar.lane][days].fill(true);
    }
    found
}

pub struct Month {
    goal: Entity<Goal>,
    /// The first day of the month that is shown.
    shown: Date,
    items: Vec<Item>,
    /// What was read for a month outside of the days the project brings along.
    read: Option<(Date, Vec<Item>)>,
}
impl Month {
    pub fn new(goal: Entity<Goal>, cx: &mut Context<Self>) -> Self {
        let today = cx.clock().now().date();
        Self {
            goal,
            shown: today.first_of_month(),
            items: vec![],
            read: None,
        }
    }
    pub fn show(&mut self, items: Vec<Item>, cx: &mut Context<Self>) {
        self.items = items;
        cx.notify();
    }
    /// The first day of the grid, on the day a week begins with here.
    fn begins(&self, cx: &App) -> Date {
        let first = cx.clock().first_day;
        let back = (self.shown.weekday().to_sunday_zero_offset() - first.to_sunday_zero_offset())
            .rem_euclid(7);
        self.shown.saturating_sub(i64::from(back).days())
    }
    pub fn turn(&mut self, to: Date, cx: &mut Context<Self>) {
        self.shown = to.first_of_month();
        cx.notify();
        let Some(goal) = self.goal.read(cx).ready() else {
            return;
        };
        let (place, today) = (zone(cx), cx.clock().now().date());
        let first = self.begins(cx);
        let during = (
            start_of(first, &place),
            start_of(first.saturating_add(42.days()), &place),
        );
        let known = sources::window(today, &place, 0);
        if during.0 >= known.0 && during.1 <= known.1 {
            return;
        }
        let shown = self.shown;
        cx.work(
            move |api| {
                let rows =
                    sources::rows(&api, &goal, &[Kind::Calendar, Kind::Event], &place, during);
                sources::dated(&rows)
            },
            move |this, items, _| {
                if this.shown == shown {
                    this.read = Some((shown, items));
                }
            },
        );
    }
    fn all(&self) -> Vec<Item> {
        let mut all = self.items.clone();
        let read = self.read.iter().filter(|(month, _)| *month == self.shown);
        for item in read.flat_map(|(_, items)| items) {
            if all.iter().all(|known| known.key() != item.key()) {
                all.push(item.clone());
            }
        }
        all.sort_by_key(|item| item.start);
        all
    }

    fn draw_bar(&self, bar: &Bar, item: &Item, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let (ground, ink) = match state(item) {
            State::Done => (paint.success_container, paint.on_success_container),
            State::Late => (paint.error_container, paint.on_error_container),
            State::Event => (paint.tertiary_container, paint.on_surface),
            State::Planned => (paint.primary_container, paint.on_primary_container),
        };
        let icon = match (item.kind, item.meets) {
            _ if item.done() => "check",
            (Kind::Task, _) => "checklist",
            (_, true) => "videocam",
            _ => "calendar_month",
        };
        let time = item
            .start
            .filter(|_| !item.all_day && item.kind != Kind::Task);
        let time = time.map(|at| cx.clock().time(at));
        let (goal, shown) = (self.goal.clone(), item.clone());
        div()
            .absolute()
            .top(px(26. + bar.lane as f32 * LANE))
            .left(relative(bar.first as f32 / 7.))
            .w(relative(bar.days as f32 / 7.))
            .h(px(LANE))
            .px(px(3.))
            .py(px(1.))
            .child(
                row()
                    .id(SharedString::from(format!(
                        "bar {} {}",
                        bar.first,
                        item.key()
                    )))
                    .relative()
                    .size_full()
                    .gap(px(4.))
                    .px(px(6.))
                    .overflow_hidden()
                    .bg(ground)
                    .text_color(ink)
                    .text_size(px(12.))
                    .when(!bar.before, |bar| bar.rounded_l(px(5.)))
                    .when(!bar.after, |bar| bar.rounded_r(px(5.)))
                    .pressed(paint.focus_ring)
                    // A click on a bar is not one on the day below it.
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(move |_, window, cx| show(&goal, &shown, window, cx))
                    .child(symbol(icon).size(px(13.)))
                    .children(time.map(|time| div().flex_none().child(time)))
                    .child(div().min_w_0().truncate().child(item.title.clone()))
                    .named(format!("in the month {}", item.title)),
            )
            .into_any_element()
    }
    fn draw_week(
        &self,
        monday: Date,
        items: &[Item],
        edits: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let paint = cx.paint();
        let place = zone(cx);
        let today = cx.clock().now().date();
        let bars = lanes(items, monday, &place);
        let deadline = self.goal.read(cx).ready().and_then(|goal| goal.deadline());
        let deadline = deadline.map(|at| day_of(at, &place));
        // The last line says how many more there are where not all fit.
        let over = |day: i32| {
            let of_day = bars
                .iter()
                .filter(|bar| bar.first <= day && day < bar.first + bar.days);
            let all = of_day.collect::<Vec<_>>();
            let hidden = all.iter().filter(|bar| bar.lane + 1 >= LANES).count();
            let deep = all.iter().any(|bar| bar.lane >= LANES);
            if deep { hidden } else { 0 }
        };
        let hides = (0..7).map(over).collect::<Vec<_>>();
        let cells = (0..7).map(|at| {
            let day = monday.saturating_add(i64::from(at).days());
            let within = day.month() == self.shown.month();
            let number = row()
                .justify_center()
                .h(px(22.))
                .min_w(px(22.))
                .px(px(4.))
                .rounded_full()
                .text_size(px(12.))
                .when(day == today, |day| {
                    day.bg(paint.primary).text_color(paint.on_primary)
                })
                .child(day.day().to_string());
            let due = (deadline == Some(day)).then(|| {
                div()
                    .text_size(px(11.))
                    .text_color(paint.error)
                    .truncate()
                    .child(cx.text("projects.plan.deadline"))
            });
            let cell = column()
                .id(("month day", (day.day() as usize) + at as usize * 100))
                .flex_1()
                .min_w_0()
                .h_full()
                .px(px(4.))
                .py(px(2.))
                .border_r_1()
                .border_color(paint.outline_variant)
                .when(!within, |cell| {
                    cell.bg(paint.surface_container).opacity(0.7)
                })
                .child(row().gap(px(4.)).child(number).children(due));
            if !edits {
                return cell.into_any_element();
            }
            let goal = self.goal.clone();
            cell.on_mouse_down(
                MouseButton::Left,
                move |event: &MouseDownEvent, window, cx| {
                    // As in the calendar, one click is not yet an event.
                    if event.click_count == 2 {
                        rooms::schedule(&goal, None, Some(day), window, cx);
                    }
                },
            )
            .named(format!("month day {day}"))
            .into_any_element()
        });
        let cells = cells.collect::<Vec<_>>();
        let shown = bars.iter().filter(|bar| {
            let days = bar.first..bar.first + bar.days;
            bar.lane + 1 < LANES
                || bar.lane < LANES && days.clone().all(|day| hides[day as usize] == 0)
        });
        let shown = shown
            .map(|bar| self.draw_bar(bar, &items[bar.item], cx))
            .collect::<Vec<_>>();
        let more = (0..7).filter(|day| hides[*day as usize] > 0).map(|at| {
            let day = monday.saturating_add(i64::from(at).days());
            let all = bars
                .iter()
                .filter(|bar| bar.first <= at && at < bar.first + bar.days);
            let all = all.map(|bar| items[bar.item].clone()).collect::<Vec<_>>();
            let goal = self.goal.clone();
            let label = cx.text_with(
                "projects.plan.more",
                &[("count", hides[at as usize].into())],
            );
            div()
                .absolute()
                .top(px(26. + (LANES - 1) as f32 * LANE))
                .left(relative(at as f32 / 7.))
                .w(relative(1. / 7.))
                .px(px(3.))
                .child(
                    Button::new(("more of", at as usize))
                        .ghost()
                        .xsmall()
                        .label(label)
                        .on_click(move |_, window, cx| {
                            list_day(&goal, day, all.clone(), window, cx);
                        })
                        .named(format!("more of {day}")),
                )
        });
        let more = more.collect::<Vec<_>>();
        div()
            .relative()
            .h(px(30. + LANES as f32 * LANE))
            .border_b_1()
            .border_color(paint.outline_variant)
            .child(row().size_full().items_start().children(cells))
            .children(shown)
            .children(more)
            .into_any_element()
    }
}
impl Render for Month {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let first = self.begins(cx);
        let items = self.all();
        let record = self.goal.read(cx).ready();
        let edits = record
            .as_ref()
            .is_some_and(|goal| goal.editable() && goal.schedule_id.is_some());
        // Five weeks are enough for most months.
        let last = self.shown.last_of_month();
        let weeks = between(first, last) / 7 + 1;
        let weeks = (0..weeks)
            .map(|week| {
                let monday = first.saturating_add(i64::from(week * 7).days());
                self.draw_week(monday, &items, edits, cx)
            })
            .collect::<Vec<_>>();
        let heads = (0..7).map(|at| {
            let day = first.saturating_add(i64::from(at).days());
            div()
                .flex_1()
                .px(px(6.))
                .py(px(4.))
                .text_size(px(12.))
                .text_color(paint.on_surface_variant)
                .child(cx.clock().weekday(day.weekday(), false))
        });
        let heads = heads.collect::<Vec<_>>();
        let month = cx.clock().month_of(self.shown, true);
        let turn = |id: &'static str, icon: &str, label: &str, to: Date, cx: &mut Context<Self>| {
            icon_button(id, icon, cx.text(label))
                .on_click(cx.listener(move |this, _, _, cx| this.turn(to, cx)))
                .named(id)
        };
        let before = self.shown.saturating_sub(1.month());
        let after = self.shown.saturating_add(1.month());
        let calendar = record.and_then(|goal| goal.schedule_id.clone()).map(|id| {
            Button::new("in-calendar")
                .ghost()
                .small()
                .icon(symbol("open_in_new").size(px(16.)))
                .label(cx.text("projects.calendar.open"))
                .on_click(move |_, window, cx| {
                    let to = Route::of(["calendar"]).with("projectCalendar", &id);
                    open(to, window, cx);
                })
                .named("in-calendar")
        });
        column()
            .gap(px(10.))
            .child(
                row()
                    .gap(px(6.))
                    .child(
                        Button::new("month-today")
                            .outline()
                            .small()
                            .label(cx.text("projects.month.today"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                let today = cx.clock().now().date();
                                this.turn(today, cx);
                            }))
                            .named("month-today"),
                    )
                    .child(turn(
                        "month-before",
                        "chevron_left",
                        "projects.calendar.before",
                        before,
                        cx,
                    ))
                    .child(turn(
                        "month-after",
                        "chevron_right",
                        "projects.calendar.after",
                        after,
                        cx,
                    ))
                    .child(div().font_weight(FontWeight::MEDIUM).child(month))
                    .child(div().flex_1())
                    .children(calendar),
            )
            .child(
                column()
                    .relative()
                    .rounded(px(10.))
                    .border_1()
                    .border_color(paint.outline_variant)
                    .overflow_hidden()
                    .child(
                        row()
                            .border_b_1()
                            .border_color(paint.outline_variant)
                            .children(heads),
                    )
                    .children(weeks)
                    .named("month"),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sources::ms;
    use jiff::civil::{Weekday, date};

    fn item(start: &str, end: &str) -> Item {
        Item {
            kind: Kind::Event,
            start: ms(&format!("2026-03-{start}T09:00:00Z")),
            end: ms(&format!("2026-03-{end}T10:00:00Z")),
            ..Item::default()
        }
    }

    #[test]
    fn what_shares_a_day_has_lines_of_its_own() {
        let monday = date(2026, 3, 2);
        assert_eq!(monday.weekday(), Weekday::Monday);
        let items = [
            item("03", "03"),
            item("01", "04"),
            item("05", "12"),
            item("20", "21"),
        ];
        let bars = lanes(&items, monday, &TimeZone::UTC);
        let shown = bars
            .iter()
            .map(|bar| (bar.item, bar.first, bar.days, bar.lane));
        assert_eq!(
            shown.collect::<Vec<_>>(),
            [(1, 0, 3, 0), (0, 1, 1, 1), (2, 3, 4, 0)]
        );
        assert!(bars[0].before && !bars[0].after);
        assert!(!bars[2].before && bars[2].after);
    }
}
