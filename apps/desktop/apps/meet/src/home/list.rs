//! The list of meetings: when each is, who is in it, and what can be done with it at once.

use super::Home;
use crate::{
    join::{Room, join},
    page::{
        meetings::{MOST, address_of, end_of, hosts, is_on, start_of, title_of},
        parts::copy,
    },
};
use gpui::{
    AnyElement, Context, IntoElement, ParentElement, Role, SharedString, Styled, div, prelude::*,
    px,
};
use gpui_component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
    menu::DropdownMenu,
    scroll::ScrollableElement,
};
use jiff::{Timestamp, civil::Date, tz::TimeZone};
use ows_api::meet::meeting_get::Meeting;
use ows_ui::{
    Loaded, Named, Paints, Route, When, Words, open,
    parts::{
        chip, column, empty, failed, icon_button, menu_item, quiet, row, symbol, waiting_rows,
    },
    when::{Clock, offset},
};

/// The meetings of a day, by their time. One without a time comes last.
pub fn of_day(all: &[Meeting], day: Date, clock: &Clock) -> Vec<Meeting> {
    let on = all.iter().filter(|meeting| is_on(meeting, day, clock));
    let mut of: Vec<_> = on.cloned().collect();
    of.sort_by_key(|meeting| start_of(meeting).unwrap_or(i64::MAX));
    of
}

/// All meetings whose name, code or host has the words, the latest first.
pub fn found(all: &[Meeting], words: &str) -> Vec<Meeting> {
    let has = |text: Option<&str>| text.is_some_and(|text| text.to_lowercase().contains(words));
    let mut found: Vec<_> = all
        .iter()
        .filter(|meeting| {
            words.is_empty()
                || has(meeting.title.as_deref())
                || has(meeting.host.name.as_deref())
                || has(Some(&meeting.code))
        })
        .cloned()
        .collect();
    found.sort_by_key(|meeting| std::cmp::Reverse(start_of(meeting).unwrap_or(meeting.created_at)));
    found
}

/// A meeting's place in the calendar: its day there, with the event open.
pub fn event_of(meeting: &Meeting, clock: &Clock) -> Option<Route> {
    let event = meeting.calendar_event_id.clone()?;
    let day = clock.at(start_of(meeting)?).date().to_string();
    let route = Route::of(["calendar", "day", &day]).with("event", event);
    Some(match &meeting.occurrence {
        Some(next) if meeting.recurrence.is_some() => route.with("start", next.start.clone()),
        _ => route,
    })
}

/// The time in the meeting's own zone, where that is another than the reader's.
pub fn own_time(meeting: &Meeting, clock: &Clock) -> Option<String> {
    let start = Timestamp::from_millisecond(start_of(meeting)?).ok()?;
    let zone = TimeZone::get(&meeting.time_zone).ok()?;
    if zone.to_offset(start) == clock.zone.to_offset(start) {
        return None;
    }
    let time = clock.time_of(&start.to_zoned_datetime(zone.clone()));
    Some(format!("{time} {}", offset(&zone, start)))
}

impl Home {
    fn draw_row(&self, meeting: &Meeting, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let clock = cx.clock().clone();
        let id = meeting.id.clone();
        let title = title_of(meeting, cx);
        let chosen = self.open.as_ref().is_some_and(|(open, ..)| *open == id);
        let runs = meeting.call.is_some();
        let (start, end) = (start_of(meeting), end_of(meeting));
        let time: SharedString = match start {
            Some(start) => clock.time(start).into(),
            None if runs => cx.text("meet.home.now"),
            None => cx.text("meet.home.anytime"),
        };
        let until: Option<SharedString> = match (start, end) {
            (Some(start), _) if self.all => Some(clock.date(start).into()),
            (Some(_), Some(end)) => Some(clock.time(end).into()),
            _ if self.all => Some(clock.date(meeting.created_at).into()),
            _ => None,
        };
        let host = meeting.host.name.clone().unwrap_or_default();
        let room = Room::Meeting(meeting.code.clone());
        let joins = Button::new("join")
            .small()
            .label(cx.text("meet.home.join"))
            .disabled(!Self::calls_on(cx))
            .on_click(move |_, window, cx| {
                cx.stop_propagation();
                join(&room, window, cx);
            });
        let joins = if runs {
            joins.primary()
        } else {
            joins.outline()
        };
        row()
            .id(SharedString::from(id.clone()))
            .role(Role::Button)
            .aria_label(title.clone())
            .relative()
            .gap(px(14.))
            .px(px(12.))
            .py(px(10.))
            .rounded(px(8.))
            .cursor_pointer()
            .map(|row| {
                if chosen {
                    row.bg(paint.primary_container)
                } else {
                    row.hover(|row| row.bg(paint.surface_container))
                }
            })
            .child(
                column()
                    .w(px(76.))
                    .flex_none()
                    .child(time)
                    .children(until.map(|until| quiet(until, cx))),
            )
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .gap(px(3.))
                    .child(
                        row()
                            .gap(px(8.))
                            .child(div().min_w_0().truncate().child(title.clone()))
                            .children(meeting.recurrence.is_some().then(|| {
                                symbol("repeat")
                                    .size(px(14.))
                                    .text_color(paint.on_surface_variant)
                            }))
                            .children(runs.then(|| {
                                chip(
                                    cx.text("meet.home.inProgress"),
                                    paint.error_container,
                                    paint.on_error_container,
                                )
                            })),
                    )
                    .child(
                        row()
                            .gap(px(10.))
                            .child(quiet(host, cx).truncate())
                            .child(quiet(meeting.code.clone(), cx).flex_none())
                            .children(
                                own_time(meeting, &clock).map(|own| quiet(own, cx).flex_none()),
                            ),
                    ),
            )
            .child(self.draw_menu(meeting, title.clone(), cx))
            .child(joins.named(format!("join {title}")))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.look_at(id.clone(), window, cx);
                this.focus(window, cx);
            }))
            .named(format!("meeting {title}"))
            .into_any_element()
    }

    fn draw_menu(
        &self,
        meeting: &Meeting,
        title: SharedString,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let (address, code) = (address_of(meeting, cx), meeting.code.clone());
        let event = event_of(meeting, cx.clock());
        let label = if hosts(meeting) {
            "meet.home.manageSchedule"
        } else {
            "meet.home.viewInvitation"
        };
        div()
            .id("menu")
            .relative()
            // A click on the menu is not one on the meeting.
            .on_click(|_, _, cx| cx.stop_propagation())
            .named(format!("menu {title}"))
            .child(
                icon_button("more", "more_vert", cx.text("meet.home.options")).dropdown_menu(
                    move |menu, _, cx| {
                        let (address, code, event) = (address.clone(), code.clone(), event.clone());
                        let menu = menu
                            .item(
                                menu_item("copy-link", "link", cx.text("meet.home.copyLink"))
                                    .on_click(move |_, window, cx| {
                                        copy(address.clone(), window, cx);
                                    }),
                            )
                            .item(
                                menu_item(
                                    "copy-code",
                                    "content_copy",
                                    cx.text("meet.home.copyCode"),
                                )
                                .on_click(move |_, window, cx| copy(code.clone(), window, cx)),
                            );
                        match event {
                            Some(event) => menu
                                .item(menu_item("event", "event", cx.text(label)).on_click(
                                    move |_, window, cx| open(event.clone(), window, cx),
                                )),
                            None => menu,
                        }
                    },
                ),
            )
    }

    pub(super) fn draw_list(&self, cx: &mut Context<Self>) -> AnyElement {
        match &self.meetings.read(cx).all {
            Loaded::Waiting => return waiting_rows(6).into_any_element(),
            Loaded::Failed(error) => {
                let (error, meetings) = (error.clone(), self.meetings.clone());
                let again = move |_: &_, _: &mut _, cx: &mut gpui::App| {
                    meetings.update(cx, |meetings, cx| meetings.read(cx));
                };
                return failed(&error, again, cx).into_any_element();
            }
            Loaded::Ready(_) => {}
        }
        let meetings = self.listed(cx);
        if meetings.is_empty() {
            let title = if self.all {
                "meet.home.nothingFound"
            } else if self.day == cx.clock().now().date() {
                "meet.home.nothingToday"
            } else {
                "meet.home.nothingThen"
            };
            let lead = (!self.all).then(|| cx.text("meet.home.nothingTodayText"));
            return empty("videocam", cx.text(title), lead, cx)
                .relative()
                .named("empty")
                .into_any_element();
        }
        let whole = self.all && self.meetings.read(cx).list().len() >= MOST;
        let rows: Vec<_> = meetings
            .iter()
            .map(|meeting| self.draw_row(meeting, cx))
            .collect();
        let rows = column()
            .id("meetings")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .p(px(8.))
            .children(rows)
            .children(whole.then(|| {
                let count = [("count", MOST.into())];
                quiet(cx.text_with("meet.home.newestOnly", &count), cx).p(px(12.))
            }));
        div()
            .relative()
            .size_full()
            .child(rows)
            .vertical_scrollbar(&self.scroll)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ows_ui::Language;

    fn meeting(title: &str, start: i64) -> Meeting {
        Meeting {
            title: Some(title.into()),
            code: "abc-defg-hij".into(),
            start: Some(start),
            time_zone: "UTC".into(),
            ..Default::default()
        }
    }

    #[test]
    fn meetings_are_found_by_name_and_code_with_the_latest_first() {
        let all = [meeting("Budget", 1), meeting("Design", 2)];
        let names = |words: &str| -> Vec<_> {
            let found = found(&all, words).into_iter();
            found.filter_map(|meeting| meeting.title).collect()
        };
        assert_eq!(names(""), ["Design", "Budget"]);
        assert_eq!(names("bud"), ["Budget"]);
        assert_eq!(names("defg"), ["Design", "Budget"]);
        assert!(names("nothing").is_empty());
    }

    #[test]
    fn a_meeting_says_its_own_time_where_that_is_another() {
        let clock = |zone| Clock {
            zone,
            ..Clock::new(Language::Chinese)
        };
        let noon = meeting("Noon", 1_798_113_600_000);
        assert_eq!(own_time(&noon, &clock(TimeZone::UTC)), None);
        let away = clock(TimeZone::fixed(jiff::tz::offset(8)));
        assert_eq!(own_time(&noon, &away).as_deref(), Some("12:00 GMT"));
    }
}
