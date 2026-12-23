//! A month: its weeks as rows, with as much of each day as fits, and the rest behind "more".

use crate::{
    Calendar, Thing,
    drag::Ghost,
    hours::noted,
    layout::{View, is_weekend},
    model::{color, place_text, title_of},
};
use gpui::{
    AnyElement, Context, Div, FontWeight, MouseButton, MouseDownEvent, Role, SharedString,
    Stateful, div, prelude::*, px, relative,
};
use jiff::civil::Date;
use ows_ui::{
    Named, Paints, When, Words,
    parts::{column, row, symbol},
};

/// The height of an entry of a day, with the space under it.
const LINE: f32 = 22.;
/// The height of a day's date.
const HEAD: f32 = 28.;

impl Calendar {
    /// How many days stand side by side in a week.
    pub(crate) fn month_columns(&self) -> usize {
        if self.kept.no_weekends { 5 } else { 7 }
    }

    pub(crate) fn draw_month(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let across = self.month_columns();
        let weeks = self.drawn.days.len().div_ceil(across).max(1);
        let tall = f32::from(self.places.month.get().size.height) / weeks as f32;
        // As many entries as the last drawing had room for. The first time that is not known yet.
        let room = if tall > 0. {
            (((tall - HEAD) / LINE).floor() as usize).max(2)
        } else {
            3
        };
        let ghost = self.shown_ghost(cx);
        let heads: Vec<_> = self.drawn.days[..across.min(self.drawn.days.len())]
            .iter()
            .map(|day| {
                row()
                    .flex_1()
                    .justify_center()
                    .py(px(6.))
                    .text_size(px(11.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(paint.on_surface_variant)
                    .child(cx.clock().weekday(day.weekday(), false))
            })
            .collect();
        let rows: Vec<_> = (0..weeks)
            .map(|week| {
                let cells: Vec<_> = (0..across)
                    .map(|column| self.draw_cell(week * across + column, room, cx))
                    .collect();
                row()
                    .relative()
                    .items_stretch()
                    .flex_1()
                    .min_h_0()
                    .border_t_1()
                    .border_color(paint.outline_variant)
                    .children(cells)
                    .children(self.draw_month_ghost(ghost.as_ref(), week, cx))
            })
            .collect();
        let places = self.places.clone();
        column()
            .size_full()
            .child(row().flex_none().children(heads))
            .child(
                column()
                    .id("month")
                    .role(Role::Grid)
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(noted(move |bounds| places.month.set(bounds)))
                    .children(rows)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, event: &MouseDownEvent, _, cx| {
                            this.press_days(event.position, cx);
                        }),
                    ),
            )
            .into_any_element()
    }

    fn draw_month_ghost(
        &self,
        ghost: Option<&Ghost>,
        week: usize,
        cx: &Context<Self>,
    ) -> Option<Div> {
        let Some(Ghost::Days { first, last }) = ghost else {
            return None;
        };
        let across = self.month_columns();
        let days = self.drawn.days.get(week * across..(week + 1) * across)?;
        let from = days.iter().position(|day| day >= first)?;
        let to = days.iter().rposition(|day| day <= last)?;
        let paint = cx.paint();
        (from <= to).then(|| {
            row()
                .absolute()
                .left(relative(from as f32 / across as f32))
                .w(relative((to - from + 1) as f32 / across as f32))
                .top(px(HEAD))
                .h(px(LINE - 2.))
                .px(px(8.))
                .rounded(px(6.))
                .bg(paint.primary)
                .text_color(paint.on_primary)
                .text_size(px(12.))
                .child(div().truncate().child(self.ghost_title(cx)))
                .named("ghost")
        })
    }

    fn draw_cell(&self, at: usize, room: usize, cx: &mut Context<Self>) -> Stateful<Div> {
        let paint = cx.paint();
        let clock = cx.clock();
        let Some(day) = self.drawn.days.get(at).copied() else {
            return div().id(("cell", at)).flex_1();
        };
        let today = day == clock.now().date();
        let outside = day.month() != self.date.month();
        let number = if day.day() == 1 {
            clock.date_of(day)
        } else {
            day.day().to_string()
        };
        let said = clock.day_of(day);
        let place = self.locations.get(&day).map(|at| {
            let icon = if at.kind == "home" {
                "home"
            } else {
                "apartment"
            };
            row()
                .id(SharedString::from(format!("place {day}")))
                .role(Role::Button)
                .relative()
                .min_w_0()
                .gap(px(3.))
                .px(px(4.))
                .rounded(px(5.))
                .cursor_pointer()
                .text_size(px(11.))
                .text_color(paint.on_surface_variant)
                .hover(|badge| badge.bg(paint.surface_container))
                .child(symbol(icon).size(px(13.)).flex_none())
                .child(div().min_w_0().truncate().child(place_text(at, cx)))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.ask_place(day, window, cx);
                }))
                .named(format!("place {day}"))
        });
        let date = row()
            .id(SharedString::from(format!("date {day}")))
            .role(Role::Button)
            .aria_label(SharedString::from(said))
            .relative()
            .flex_none()
            .justify_center()
            .h(px(22.))
            .min_w(px(22.))
            .px(px(5.))
            .rounded_full()
            .cursor_pointer()
            .text_size(px(12.))
            .map(|date| {
                if today {
                    date.bg(paint.primary).text_color(paint.on_primary)
                } else if outside {
                    date.text_color(paint.on_surface_variant)
                        .hover(|date| date.bg(paint.surface_container))
                } else {
                    date.hover(|date| date.bg(paint.surface_container))
                }
            })
            .child(number)
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(move |this, _, window, cx| {
                this.turn(View::Day, day, window, cx);
            }))
            .named(format!("date {day}"));
        column()
            .id(("cell", at))
            .relative()
            .flex_1()
            .min_w_0()
            .overflow_hidden()
            .when(!at.is_multiple_of(self.month_columns()), |cell| {
                cell.border_l_1().border_color(paint.outline_variant)
            })
            .when(is_weekend(day), |cell| {
                cell.bg(paint.surface_container.opacity(0.35))
            })
            .child(
                row()
                    .flex_none()
                    .h(px(HEAD))
                    .px(px(4.))
                    .gap(px(4.))
                    .child(date)
                    .children(place),
            )
            .children(self.draw_entries(at, day, room, cx))
            .named(format!("cell {day}"))
    }

    /// The events of a day, then what is due, then what is planned: as many as fit.
    fn draw_entries(
        &self,
        at: usize,
        day: Date,
        room: usize,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let paint = cx.paint();
        let on = &self.drawn.on[at];
        let is_event = |at: &&usize| matches!(self.drawn.things[**at], Thing::Event(_));
        let dues: Vec<_> = self
            .drawn
            .due
            .iter()
            .filter(|mark| mark.day == at)
            .collect();
        let all = on.len() + dues.len();
        let limit = if all > room { room - 1 } else { room };
        let line = |entry: AnyElement| {
            div()
                .flex_none()
                .h(px(LINE))
                .px(px(3.))
                .pb(px(2.))
                .child(entry)
                .into_any_element()
        };
        let events = on.iter().filter(is_event);
        let plans = on.iter().filter(|at| !is_event(at));
        let mut entries: Vec<AnyElement> = vec![];
        for at in events {
            if entries.len() == limit {
                break;
            }
            let Thing::Event(of) = self.drawn.things[*at] else {
                continue;
            };
            let entry = if self.drawn.placed[*at].is_long() {
                self.draw_bar(of, cx).into_any_element()
            } else {
                self.draw_line(of, cx).into_any_element()
            };
            entries.push(line(entry));
        }
        for mark in dues {
            if entries.len() == limit {
                break;
            }
            entries.push(line(self.draw_due(mark.todo, cx).into_any_element()));
        }
        for at in plans {
            if entries.len() == limit {
                break;
            }
            if let Thing::Plan(of) = self.drawn.things[*at] {
                entries.push(line(self.draw_plan(of, None, cx).into_any_element()));
            }
        }
        if all > entries.len() {
            let more = cx.text_with("calendar.more", &[("count", (all - entries.len()).into())]);
            entries.push(
                row()
                    .id("more")
                    .role(Role::Button)
                    .relative()
                    .flex_none()
                    .h(px(LINE - 2.))
                    .mx(px(3.))
                    .px(px(6.))
                    .rounded(px(5.))
                    .cursor_pointer()
                    .text_size(px(12.))
                    .font_weight(FontWeight::MEDIUM)
                    .hover(|more| more.bg(paint.surface_container))
                    .child(more)
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.turn(View::Day, day, window, cx);
                    }))
                    .named(format!("more {day}"))
                    .into_any_element(),
            );
        }
        entries
    }

    /// An event with a time in a month: a dot of its color, its time and its title.
    fn draw_line(&self, at: usize, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let paint = cx.paint();
        let one = &self.all()[at];
        let ground = color(&one.it.color);
        let title = title_of(&one.it, cx);
        let time = cx.clock().time(one.placed.start.as_millisecond());
        self.pressable(at, cx)
            .size_full()
            .gap(px(5.))
            .px(px(5.))
            .rounded(px(5.))
            .text_size(px(12.))
            .hover(|line| line.bg(paint.surface_container))
            .child(if one.it.meeting == Some(true) {
                symbol("videocam")
                    .size(px(13.))
                    .flex_none()
                    .text_color(ground)
                    .into_any_element()
            } else {
                div()
                    .size(px(8.))
                    .flex_none()
                    .rounded_full()
                    .bg(ground)
                    .into_any_element()
            })
            .child(
                div()
                    .flex_none()
                    .text_size(px(11.))
                    .text_color(paint.on_surface_variant)
                    .child(time),
            )
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .when(one.it.response.as_deref() == Some("declined"), |title| {
                        title.line_through()
                    })
                    .child(title),
            )
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
    }
}
