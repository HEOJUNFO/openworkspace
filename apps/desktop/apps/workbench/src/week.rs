//! The seven days ahead: when something is on, and what comes next.

use crate::{
    data::Row,
    overview::Overview,
    rows::{aside, card, copy, head, line, note},
};
use gpui::{App, Context, Div, FontWeight, Role, SharedString, Stateful, div, prelude::*, px};
use gpui_component::{
    Sizable,
    button::{Button, ButtonVariants},
    menu::DropdownMenu,
};
use ows_ui::{
    Loaded, Named, Paints, When, Words, open_link,
    parts::{column, icon_button, menu_item, quiet, row, symbol, waiting_rows},
    people::person,
};

/// When something is: its day, or its hours with the day.
pub fn when(start: i64, end: Option<i64>, cx: &App) -> String {
    match end {
        Some(end) => cx.clock().span(start, end),
        None => cx.clock().date(start),
    }
}

/// So many minutes, in hours where there are any.
fn length(minutes: i64, cx: &App) -> String {
    let (hours, rest) = (minutes / 60, minutes % 60);
    let mut said = vec![];
    if hours > 0 {
        said.push(cx.text_with("workbench.hours", &[("count", hours.into())]));
    }
    if rest > 0 || hours == 0 {
        said.push(cx.text_with("workbench.minutes", &[("count", rest.into())]));
    }
    said.join(" ")
}

impl Overview {
    pub(crate) fn draw_week(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let paint = cx.paint();
        let agenda = self.data.agenda.ready();
        let rows = agenda.map_or(&[][..], |(rows, _)| rows);
        let day_of = |row: &Row| {
            let at = row.at.unwrap_or_default().max(self.range.now);
            cx.clock().at(at).date()
        };
        let chosen = self.day.filter(|day| self.ahead().contains(day));
        let days = self.ahead().map(|day| {
            let on = chosen == Some(day);
            let busy = rows.iter().any(|row| day_of(row) == day);
            let is_today = day == self.range.today;
            column()
                .id(SharedString::from(format!("ahead {day}")))
                .role(Role::Button)
                .aria_label(cx.clock().day_of(day))
                .aria_selected(on)
                .relative()
                .tab_index(0)
                .flex_1()
                .items_center()
                .py(px(6.))
                .gap(px(2.))
                .rounded(px(8.))
                .cursor_pointer()
                .hover(|one| one.bg(paint.surface_container))
                .focus_visible(|one| one.border_1().border_color(paint.focus_ring))
                .when(on, |one| {
                    one.bg(paint.secondary_container)
                        .text_color(paint.on_secondary_container)
                })
                .child(
                    div()
                        .text_size(px(11.))
                        .child(cx.clock().weekday(day.weekday(), true)),
                )
                .child(
                    div()
                        .text_size(px(15.))
                        .font_weight(FontWeight::MEDIUM)
                        .when(is_today && !on, |day| day.text_color(paint.primary))
                        .child(day.day().to_string()),
                )
                .child(
                    div()
                        .size(px(5.))
                        .rounded_full()
                        .when(busy, |dot| dot.bg(paint.primary)),
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.day = (!on).then_some(day);
                    this.agenda_limit = 12;
                    cx.notify();
                }))
                .named(format!("ahead {day}"))
        });
        let shown: Vec<_> = rows
            .iter()
            .filter(|row| chosen.is_none_or(|day| day_of(row) == day))
            .collect();
        let left = shown.len() > self.agenda_limit;
        let first = shown.first().map(|row| self.draw_next(row, cx));
        let rest: Vec<_> = shown
            .iter()
            .take(self.agenda_limit)
            .enumerate()
            .skip(1)
            .map(|(at, row)| {
                let start = row.at.unwrap_or_default();
                let when = match row.end {
                    Some(_) => cx.clock().long(start),
                    None => cx.clock().date(start),
                };
                line(("event", at), &row.link, cx)
                    .min_h(px(36.))
                    .child(aside(when, false, cx).w(px(112.)))
                    .child(copy(self.title_of(row, cx), None, cx))
                    .named(format!("next {}", row.title))
            })
            .collect();
        card("week", cx)
            .child(
                head(cx.text("workbench.title.calendar"), None, cx)
                    .child(
                        div().relative().named("new-event").child(
                            Button::new("new-event")
                                .ghost()
                                .small()
                                .icon(symbol("add"))
                                .accessibility_label(cx.text("workbench.schedule"))
                                .tooltip(cx.text("workbench.schedule"))
                                .dropdown_menu(|menu, _, cx| {
                                    let item = |name, icon, label: &str, to: &'static str| {
                                        menu_item(name, icon, cx.text(label)).on_click(
                                            move |_, window, cx| open_link(to, window, cx),
                                        )
                                    };
                                    menu.item(item(
                                        "schedule-event",
                                        "calendar_month",
                                        "workbench.schedule",
                                        "#/calendar?create=event",
                                    ))
                                    .item(item(
                                        "schedule-meeting",
                                        "videocam",
                                        "workbench.meet",
                                        "#/calendar?create=meeting",
                                    ))
                                }),
                        ),
                    )
                    .child(
                        icon_button(
                            "to-calendar",
                            "chevron_right",
                            cx.text("workbench.open.calendar"),
                        )
                        .on_click(|_, window, cx| open_link("#/calendar", window, cx))
                        .named("to-calendar"),
                    ),
            )
            .map(|card| match &self.data.agenda {
                Loaded::Waiting => card.child(waiting_rows(3)),
                Loaded::Failed(_) => card.child(note(cx.text("workbench.unavailable"), cx)),
                Loaded::Ready(_) => card
                    .child(row().w_full().gap(px(2.)).children(days))
                    .children(shown.is_empty().then(|| {
                        let said = if chosen.is_some() {
                            "workbench.noDay"
                        } else {
                            "workbench.empty.calendar"
                        };
                        row()
                            .gap(px(8.))
                            .child(symbol("schedule").size(px(18.)))
                            .child(note(cx.text(said), cx))
                            .relative()
                            .named("free")
                    }))
                    .children(first)
                    .children(rest)
                    .children(left.then(|| {
                        Button::new("agenda-more")
                            .ghost()
                            .small()
                            .label(cx.text("workbench.loadMore"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.agenda_limit += 12;
                                cx.notify();
                            }))
                            .named("agenda-more")
                    }))
                    .children(chosen.map(|_| {
                        Button::new("show-week")
                            .ghost()
                            .small()
                            .label(cx.text("workbench.showWeek"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.day = None;
                                cx.notify();
                            }))
                            .named("show-week")
                    })),
            })
    }

    pub(crate) fn title_of(&self, row: &Row, cx: &App) -> SharedString {
        if row.title.is_empty() {
            cx.text("workbench.untitled")
        } else {
            row.title.clone().into()
        }
    }

    /// The first of what comes, with who is there and the way into its meeting.
    fn draw_next(&self, next: &Row, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        // The guests were asked for the very first alone.
        let agenda = self.data.agenda.ready();
        let guests = agenda
            .filter(|(rows, _)| rows.first() == Some(next))
            .map_or(&[][..], |(_, guests)| guests);
        let faces: Vec<_> = guests
            .iter()
            .take(3)
            .map(|guest| {
                let name = guest.name.clone().unwrap_or_default();
                person(&guest.id, name, guest.picture.clone(), 24., cx)
            })
            .collect();
        let who = (!guests.is_empty())
            .then(|| cx.text_with("workbench.guests", &[("count", guests.len().into())]));
        let to = next.link.clone();
        let title = self.title_of(next, cx);
        column()
            .w_full()
            .p(px(12.))
            .gap(px(8.))
            .rounded(px(8.))
            .bg(paint.surface_container)
            .child(
                column()
                    .id("next")
                    .role(Role::Link)
                    .relative()
                    .tab_index(0)
                    .gap(px(4.))
                    .cursor_pointer()
                    .focus_visible(|one| one.border_1().border_color(paint.focus_ring))
                    .on_click(move |_, window, cx| open_link(&to, window, cx))
                    .child(
                        row()
                            .gap(px(6.))
                            .text_size(px(12.))
                            .text_color(paint.on_surface_variant)
                            .child(symbol("schedule").size(px(15.)))
                            .child(when(next.at.unwrap_or_default(), next.end, cx)),
                    )
                    .child(div().font_weight(FontWeight::SEMIBOLD).child(title))
                    .named(format!("next {}", next.title)),
            )
            .child(
                row()
                    .gap(px(6.))
                    .children(faces)
                    .child(
                        quiet(who.unwrap_or_else(|| next.detail.clone().into()), cx)
                            .flex_1()
                            .min_w_0()
                            .truncate(),
                    )
                    .child(match next.meeting.clone() {
                        Some(meeting) => Button::new("join")
                            .primary()
                            .small()
                            .icon(symbol("videocam"))
                            .label(cx.text("workbench.join"))
                            .on_click(move |_, window, cx| open_link(&meeting, window, cx))
                            .named("join")
                            .into_any_element(),
                        None => {
                            crate::rows::link("details", cx.text("workbench.details"), &next.link)
                                .named("details")
                                .into_any_element()
                        }
                    }),
            )
    }

    /// How the hours of the period divide between meetings and one's own work.
    pub(crate) fn draw_time(&self, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        let paint = cx.paint();
        let daily = self.data.insights.ready()?;
        let meetings: i64 = daily.iter().map(|day| day.meeting_minutes).sum();
        let focus: i64 = daily.iter().map(|day| day.focus_minutes).sum();
        if meetings + focus == 0 {
            return None;
        }
        let share = meetings as f32 / (meetings + focus) as f32;
        let one = |label: &str, minutes: i64, color: gpui::Hsla| {
            row()
                .gap(px(7.))
                .child(div().size(px(7.)).rounded_full().bg(color))
                .child(div().flex_1().child(cx.text(label)))
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(length(minutes, cx)),
                )
        };
        let (busy, own) = (
            paint.primary,
            crate::rows::tone(crate::activity::Kind::Calendar, cx),
        );
        let range = &self.range;
        Some(
            card("time", cx)
                .child(head(cx.text("workbench.periodTime"), None, cx))
                .child(quiet(cx.clock().dates(range.first(), range.last()), cx).text_size(px(12.)))
                .child(one("workbench.meetingTime", meetings, busy))
                .child(one("workbench.focusTime", focus, own))
                .child(
                    row()
                        .w_full()
                        .h(px(8.))
                        .rounded_full()
                        .overflow_hidden()
                        .bg(own)
                        .child(div().h_full().w(gpui::relative(share)).bg(busy)),
                ),
        )
    }
}
