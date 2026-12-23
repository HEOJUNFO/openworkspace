//! The list on the left: what can be made, a small month, whom the person meets with, and the calendars to show.

use crate::{
    Calendar,
    form::Kind,
    layout::{View, step},
    model::{color, ink_on, may_manage},
    overview::Small,
};
use gpui::{Context, Div, Role, SharedString, Stateful, div, prelude::*, px};
use gpui_component::{
    Sizable,
    button::{Button, ButtonVariants},
    menu::DropdownMenu,
    scroll::ScrollableElement,
};
use ows_api::calendar::calendar_list::Calendar as Shared;
use ows_ui::{
    Named, Paints, When, Words, Workspace,
    parts::{column, menu_item, row, side, side_button, side_head, side_row, symbol},
};
use std::rc::Rc;

impl Calendar {
    pub(crate) fn draw_side(&mut self, cx: &mut Context<Self>) -> Div {
        let body = column()
            .size_full()
            .overflow_y_scrollbar()
            .pb(px(16.))
            .child(self.draw_small_month(cx))
            .child(self.draw_met(cx))
            .children(self.draw_schedules_line(cx))
            .child(self.draw_insights_line(cx))
            .child(self.draw_calendars("calendar.myCalendars", true, cx))
            .child(self.draw_calendars("calendar.otherCalendars", false, cx));
        side(cx)
            .child(side_head(cx.text("calendar.name"), self.draw_create(cx)))
            .child(div().flex_1().min_h_0().child(body))
    }

    fn draw_create(&self, cx: &mut Context<Self>) -> Div {
        let this = cx.entity();
        let (places, schedules) = (self.locations_on, self.may_schedule(cx));
        let todos = Workspace::of(cx).has("todos");
        div().relative().named("create").child(
            Button::new("create")
                .primary()
                .small()
                .icon(symbol("add").size(px(18.)))
                .label(cx.text("calendar.create"))
                .dropdown_menu(move |menu, _, cx| {
                    let item = |name, icon, text: &str, kind: Kind| {
                        let this = this.clone();
                        menu_item(name, icon, cx.text(text)).on_click(move |_, window, cx| {
                            this.update(cx, |this, cx| this.create(kind, window, cx));
                        })
                    };
                    let mut menu = menu.item(item(
                        "create-event",
                        "event",
                        "calendar.createEvent",
                        Kind::Event,
                    ));
                    if todos {
                        menu = menu.item(item(
                            "create-task",
                            "task_alt",
                            "calendar.createTask",
                            Kind::Task,
                        ));
                    }
                    menu = menu
                        .item(item(
                            "create-out",
                            "do_not_disturb_on",
                            "calendar.eventKind.outOfOffice",
                            Kind::OutOfOffice,
                        ))
                        .item(item(
                            "create-focus",
                            "headphones",
                            "calendar.eventKind.focusTime",
                            Kind::FocusTime,
                        ));
                    if places {
                        let this = this.clone();
                        let text = cx.text("calendar.workloc.title");
                        menu = menu.item(menu_item("create-place", "location_on", text).on_click(
                            move |_, window, cx| {
                                this.update(cx, |this, cx| this.ask_place(this.date, window, cx));
                            },
                        ));
                    }
                    if schedules {
                        let this = this.clone();
                        let text = cx.text("calendar.schedule.new");
                        menu = menu.item(
                            menu_item("create-schedule", "event_available", text).on_click(
                                move |_, window, cx| {
                                    this.update(cx, |this, cx| {
                                        this.open_schedules(true, window, cx)
                                    });
                                },
                            ),
                        );
                    }
                    menu
                }),
        )
    }

    fn draw_small_month(&self, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let small = Small {
            name: "small",
            cell: 26.,
            ink: paint.on_chrome_container,
            hover: paint.chrome_hover,
            chosen: Some((self.date, paint.chrome_selected, paint.on_chrome_selected)),
            press: Rc::new(|this, day, window, cx| {
                let view = if this.view == View::Year {
                    View::Day
                } else {
                    this.view
                };
                this.turn(view, day, window, cx);
            }),
        };
        let turned = |by: i32| {
            cx.listener(move |this: &mut Self, _: &gpui::ClickEvent, _, cx| {
                this.small = step(View::Month, this.small, by);
                cx.notify();
            })
        };
        let (before, after) = (turned(-1), turned(1));
        column()
            .px(px(12.))
            .pb(px(8.))
            .child(
                row()
                    .justify_between()
                    .pl(px(6.))
                    .child(
                        div()
                            .text_size(px(13.))
                            .child(cx.clock().month_of(self.small, true)),
                    )
                    .child(
                        row()
                            .child(
                                side_button(
                                    "small-before",
                                    "chevron_left",
                                    cx.text("calendar.previous.month"),
                                    cx,
                                )
                                .xsmall()
                                .on_click(before)
                                .named("small-before"),
                            )
                            .child(
                                side_button(
                                    "small-after",
                                    "chevron_right",
                                    cx.text("calendar.next.month"),
                                    cx,
                                )
                                .xsmall()
                                .on_click(after)
                                .named("small-after"),
                            ),
                    ),
            )
            .child(self.draw_small(self.small, &small, cx))
    }

    /// Whom the person wants to meet with. Their busy times stand among the hours.
    fn draw_met(&self, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let met = self.met.read(cx).chosen().to_vec();
        let lines: Vec<_> = met
            .iter()
            .filter_map(|one| {
                let known = self
                    .busy
                    .iter()
                    .find(|busy| busy.person.as_ref() == Some(&one.id))?;
                let day = self.date.to_string();
                let places = known.working_locations.as_deref().unwrap_or_default();
                let place = places.iter().find(|at| at.date == day).or(places.first());
                let said = match place {
                    _ if known.error.is_some() => cx.text("calendar.notShared"),
                    Some(at) => crate::model::place_text(at, cx),
                    None => return None,
                };
                Some(
                    div()
                        .text_size(px(12.))
                        .opacity(0.85)
                        .truncate()
                        .child(cx.text_with(
                            "calendar.metPlace",
                            &[
                                ("name", one.name.as_str().into()),
                                ("place", said.as_ref().into()),
                            ],
                        )),
                )
            })
            .collect();
        column()
            .px(px(12.))
            .pt(px(8.))
            .gap(px(6.))
            .child(
                div()
                    .px(px(4.))
                    .text_size(px(12.))
                    .opacity(0.8)
                    .child(cx.text("calendar.meetWith")),
            )
            .child(
                div()
                    .relative()
                    .rounded(px(8.))
                    .bg(paint.surface)
                    .text_color(paint.on_surface)
                    .child(self.met.clone())
                    .named("meet-with"),
            )
            .children(lines)
    }

    fn draw_schedules_line(&self, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        self.may_schedule(cx).then(|| {
            side_row("schedules", false, cx)
                .mt(px(12.))
                .child(symbol("event_available").size(px(18.)))
                .child(
                    div()
                        .flex_1()
                        .truncate()
                        .child(cx.text("calendar.schedule.pages")),
                )
                .on_click(cx.listener(|this, _, window, cx| this.open_schedules(false, window, cx)))
                .named("schedules")
        })
    }

    fn draw_insights_line(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        side_row("insights", false, cx)
            .child(symbol("bar_chart").size(px(18.)))
            .child(
                div()
                    .flex_1()
                    .truncate()
                    .child(cx.text("calendar.insights.title")),
            )
            .on_click(cx.listener(|this, _, window, cx| this.ask_insights(window, cx)))
            .named("insights")
    }

    fn draw_calendars(&self, title: &'static str, mine: bool, cx: &mut Context<Self>) -> Div {
        let me = Workspace::of(cx).me.user.id.clone();
        let closed = self.closed.contains(title);
        let calendars: Vec<_> = self
            .calendars
            .ready()
            .into_iter()
            .flatten()
            .filter(|one| (one.owner.id == me) == mine)
            .cloned()
            .collect();
        let rows: Vec<_> = calendars
            .iter()
            .filter(|_| !closed)
            .map(|one| self.draw_calendar(one, cx))
            .collect();
        let actions = (!mine).then(|| {
            row()
                .child(
                    side_button(
                        "discover",
                        "travel_explore",
                        cx.text("calendar.team.browseTitle"),
                        cx,
                    )
                    .xsmall()
                    .on_click(cx.listener(|this, _, window, cx| this.ask_discover(window, cx)))
                    .named("discover"),
                )
                .child(
                    side_button(
                        "new-calendar",
                        "add",
                        cx.text("calendar.createCalendar"),
                        cx,
                    )
                    .xsmall()
                    .on_click(cx.listener(|this, _, window, cx| this.ask_calendar(window, cx)))
                    .named("new-calendar"),
                )
        });
        let arrow = if closed {
            "chevron_right"
        } else {
            "keyboard_arrow_down"
        };
        column()
            .pt(px(12.))
            .child(
                row()
                    .justify_between()
                    .px(px(8.))
                    .child(
                        row()
                            .id(title)
                            .role(Role::Button)
                            .relative()
                            .flex_1()
                            .gap(px(4.))
                            .px(px(4.))
                            .py(px(4.))
                            .rounded(px(6.))
                            .cursor_pointer()
                            .text_size(px(12.))
                            .hover(|head| head.bg(cx.paint().chrome_hover))
                            .child(symbol(arrow).size(px(16.)))
                            .child(cx.text(title))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if !this.closed.remove(title) {
                                    this.closed.insert(title);
                                }
                                cx.notify();
                            }))
                            .named(title),
                    )
                    .children(actions),
            )
            .children(rows)
    }

    fn draw_calendar(&self, one: &Shared, cx: &mut Context<Self>) -> Stateful<Div> {
        let hidden = self.kept.hidden.contains(&one.id);
        let ground = color(&one.color);
        let id = one.id.clone();
        let label: SharedString = if one.access == "freeBusy" {
            cx.text_with(
                "calendar.metPlace",
                &[
                    ("name", one.name.as_str().into()),
                    ("place", cx.text("calendar.level.freeBusy").as_ref().into()),
                ],
            )
        } else {
            one.name.clone().into()
        };
        let options = may_manage(one).then(|| {
            let of = one.id.clone();
            let label = cx.text_with(
                "calendar.settingsFor",
                &[("name", one.name.as_str().into())],
            );
            side_button(
                SharedString::from(format!("options {}", one.id)),
                "more_vert",
                label,
                cx,
            )
            .xsmall()
            .on_click(cx.listener(move |this, _, window, cx| {
                cx.stop_propagation();
                this.ask_settings(&of, window, cx);
            }))
            .named(format!("options {}", one.name))
        });
        side_row(
            SharedString::from(format!("calendar {}", one.id)),
            false,
            cx,
        )
        .role(Role::CheckBox)
        .aria_label(label.clone())
        .child(
            row()
                .justify_center()
                .size(px(16.))
                .flex_none()
                .rounded(px(4.))
                .border_2()
                .border_color(ground)
                .when(!hidden, |tick| {
                    tick.bg(ground)
                        .child(symbol("check").size(px(13.)).text_color(ink_on(ground)))
                }),
        )
        .child(div().flex_1().min_w_0().truncate().child(label))
        .children(options)
        .on_click(cx.listener(move |this, _, _, cx| {
            if !this.kept.hidden.remove(&id) {
                this.kept.hidden.insert(id.clone());
            }
            this.keep(cx);
            this.read_busy(cx);
        }))
        .named(format!("calendar {}", one.name))
    }
}
