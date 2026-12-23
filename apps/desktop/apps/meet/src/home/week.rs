//! The week over the list: its days, the ones that have meetings marked, and the weeks beside it.

use super::{Home, list};
use gpui::{Context, Div, FontWeight, ParentElement, Role, Styled, div, prelude::*, px};
use gpui_component::button::Button;
use jiff::{ToSpan, civil::Date, civil::Weekday};
use ows_ui::{
    Named, Paints, Route, When, Words, Workspace, open,
    parts::{icon_button, row},
};

/// The first day of the week a day is in.
fn week_of(day: Date, first: Weekday) -> Date {
    let since = first.until(day.weekday());
    day.checked_sub(i64::from(since).days()).unwrap_or(day)
}
fn later(day: Date, days: i64) -> Date {
    day.checked_add(days.days()).unwrap_or(day)
}

impl Home {
    pub(super) fn draw_week(&self, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let today = cx.clock().now().date();
        let first = week_of(self.day, cx.clock().first_day);
        let all = self.meetings.read(cx).list().to_vec();
        let days: Vec<_> = (0..7)
            .map(|at| {
                let day = later(first, at);
                let open = day == self.day;
                let some = !list::of_day(&all, day, cx.clock()).is_empty();
                let ink = if open {
                    paint.on_primary
                } else if day == today {
                    paint.primary
                } else {
                    paint.on_surface
                };
                gpui::div()
                    .id(gpui::SharedString::from(day.to_string()))
                    .role(Role::Button)
                    .aria_label(gpui::SharedString::from(cx.clock().day_of(day)))
                    .relative()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .items_center()
                    .gap(px(4.))
                    .py(px(6.))
                    .rounded(px(8.))
                    .cursor_pointer()
                    .hover(|row| row.bg(paint.surface_container))
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(paint.on_surface_variant)
                            .child(cx.clock().weekday(day.weekday(), false)),
                    )
                    .child(
                        row()
                            .justify_center()
                            .size(px(30.))
                            .rounded_full()
                            .when(open, |day| day.bg(paint.primary))
                            .text_color(ink)
                            .font_weight(if open || day == today {
                                FontWeight::BOLD
                            } else {
                                FontWeight::NORMAL
                            })
                            .child(day.day().to_string()),
                    )
                    .child(
                        div()
                            .size(px(5.))
                            .rounded_full()
                            .when(some, |dot| dot.bg(paint.primary)),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| this.look_at_day(day, cx)))
                    .named(format!("day {day}"))
            })
            .collect();
        let calendar = Workspace::of(cx).has("calendar").then(|| {
            icon_button(
                "calendar",
                "calendar_month",
                cx.text("meet.home.openCalendar"),
            )
            .on_click(|_, window, cx| open(Route::of(["calendar"]), window, cx))
            .named("calendar")
        });
        row()
            .flex_none()
            .gap(px(4.))
            .px(px(12.))
            .py(px(8.))
            .border_b_1()
            .border_color(paint.outline_variant)
            .child(
                icon_button(
                    "week-before",
                    "chevron_left",
                    cx.text("meet.home.previousWeek"),
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.look_at_day(later(this.day, -7), cx);
                }))
                .named("week-before"),
            )
            .children(days)
            .child(
                icon_button("week-after", "chevron_right", cx.text("meet.home.nextWeek"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.look_at_day(later(this.day, 7), cx);
                    }))
                    .named("week-after"),
            )
            .child(
                Button::new("today")
                    .outline()
                    .label(cx.text("ui.today"))
                    .on_click(cx.listener(move |this, _, _, cx| this.look_at_day(today, cx)))
                    .named("today"),
            )
            .children(calendar)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    #[test]
    fn a_week_begins_where_the_person_has_it() {
        let thursday = date(2026, 12, 24);
        assert_eq!(week_of(thursday, Weekday::Sunday), date(2026, 12, 20));
        assert_eq!(week_of(thursday, Weekday::Monday), date(2026, 12, 21));
        assert_eq!(
            week_of(date(2026, 12, 20), Weekday::Sunday),
            date(2026, 12, 20)
        );
    }
}
