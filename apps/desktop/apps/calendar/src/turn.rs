//! Which days are shown: the views, the way from one page to the next, the bar that says so, and its keys.

use crate::{
    Calendar,
    form::Kind,
    layout::{View, step},
    search::Asked,
};
use gpui::{Context, Div, FontWeight, KeyDownEvent, SharedString, Window, div, prelude::*, px};
use gpui_component::{
    Sizable, WindowExt,
    button::Button,
    menu::{DropdownMenu, PopupMenuItem},
};
use jiff::civil::Date;
use ows_ui::{
    Named, Paints, Route, When, Words, Workspace, open,
    parts::{icon_button, main_head, menu_item, row, symbol},
};

/// The key of each view, as the page has them.
fn key_of(view: View) -> &'static str {
    match view {
        View::Day => "d",
        View::Week => "w",
        View::Month => "m",
        View::Year => "y",
        View::Schedule => "a",
        View::FourDays => "x",
    }
}

impl Calendar {
    pub(crate) fn turn(
        &mut self,
        view: View,
        date: Date,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.close(window, cx);
        let moved = (self.view, self.date) != (view, date);
        self.view = view;
        self.date = date;
        self.small = date.first_of_month();
        self.marked = None;
        self.trouble = None;
        if moved {
            self.arrange(cx);
            self.read_days(cx);
        }
        window.focus(&self.focus, cx);
        cx.notify();
    }
    fn step(&mut self, by: i32, window: &mut Window, cx: &mut Context<Self>) {
        self.turn(self.view, step(self.view, self.date, by), window, cx);
    }
    fn today(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.turn(self.view, cx.clock().now().date(), window, cx);
    }

    fn title(&self, cx: &Context<Self>) -> String {
        let clock = cx.clock();
        let days = &self.drawn.days;
        match self.view {
            View::Day => clock.day_of(self.date),
            View::Month => clock.month_of(self.date, true),
            View::Year => self.date.year().to_string(),
            View::Week | View::FourDays | View::Schedule => {
                clock.dates(days[0], days[days.len() - 1])
            }
        }
    }

    pub(crate) fn draw_head(&self, cx: &mut Context<Self>) -> Div {
        let view = self.view.name();
        main_head(cx)
            .child(
                Button::new("today")
                    .outline()
                    .small()
                    .label(cx.text("calendar.today"))
                    .on_click(cx.listener(|this, _, window, cx| this.today(window, cx)))
                    .named("today"),
            )
            .child(
                icon_button(
                    "before",
                    "chevron_left",
                    cx.text(&format!("calendar.previous.{view}")),
                )
                .on_click(cx.listener(|this, _, window, cx| this.step(-1, window, cx)))
                .named("before"),
            )
            .child(
                icon_button(
                    "after",
                    "chevron_right",
                    cx.text(&format!("calendar.next.{view}")),
                )
                .on_click(cx.listener(|this, _, window, cx| this.step(1, window, cx)))
                .named("after"),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .relative()
                    .text_size(px(18.))
                    .font_weight(FontWeight::MEDIUM)
                    .child(self.title(cx))
                    .named("title"),
            )
            .children(self.draw_only(cx))
            .child(
                icon_button("search", "search", cx.text("calendar.search.open"))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.search(Asked::default(), window, cx);
                    }))
                    .named("search"),
            )
            .child(self.draw_settings_menu(cx))
            .child(self.draw_view_menu(cx))
            .children(Workspace::of(cx).has("todos").then(|| {
                icon_button("to-tasks", "task_alt", cx.text("calendar.tasks.title"))
                    .on_click(|_, window, cx| open(Route::of(["tasks"]), window, cx))
                    .named("to-tasks")
            }))
    }

    /// Only one calendar is shown, as a link asked: which, and the way back to all.
    fn draw_only(&self, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        let paint = cx.paint();
        let only = self.only.as_ref()?;
        let name = self
            .calendar(only)
            .map_or_else(|| only.clone(), |one| one.name.clone());
        Some(
            row()
                .relative()
                .gap(px(4.))
                .h(px(28.))
                .pl(px(10.))
                .pr(px(2.))
                .rounded_full()
                .bg(paint.primary_container)
                .text_color(paint.on_primary_container)
                .text_size(px(12.))
                .child(div().max_w(px(200.)).truncate().child(name))
                .child(
                    icon_button("all", "close", cx.text("calendar.project.all"))
                        .xsmall()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.only = None;
                            this.arrange(cx);
                            cx.notify();
                        }))
                        .named("all"),
                ),
        )
    }

    fn draw_settings_menu(&self, cx: &mut Context<Self>) -> Div {
        let this = cx.entity();
        let places = self.locations_on;
        div().relative().named("settings").child(
            icon_button("settings", "settings", cx.text("calendar.menu")).dropdown_menu(
                move |menu, _, cx| {
                    let menu = if places {
                        let this = this.clone();
                        let text = cx.text("calendar.workloc.title");
                        menu.item(menu_item("settings-place", "location_on", text).on_click(
                            move |_, window, cx| {
                                this.update(cx, |this, cx| this.ask_place(this.date, window, cx));
                            },
                        ))
                    } else {
                        menu
                    };
                    let (mails, outside) = (this.clone(), this.clone());
                    menu.item(
                        menu_item("settings-mail", "mail", cx.text("calendar.mail.title"))
                            .on_click(move |_, window, cx| {
                                mails.update(cx, |this, cx| this.ask_mail(window, cx));
                            }),
                    )
                    .item(
                        menu_item("settings-outside", "sync", cx.text("calendar.coex.title"))
                            .on_click(move |_, window, cx| {
                                outside.update(cx, |this, cx| this.ask_outside(None, window, cx));
                            }),
                    )
                },
            ),
        )
    }

    fn draw_view_menu(&self, cx: &mut Context<Self>) -> Div {
        let this = cx.entity();
        let (view, kept) = (self.view, self.kept.clone());
        let todos = Workspace::of(cx).has("todos");
        let label = cx.text(&format!("calendar.view.{}", view.name()));
        div().relative().named("views").child(
            Button::new("views")
                .outline()
                .small()
                .label(label)
                .dropdown_caret(true)
                .dropdown_menu(move |menu, _, cx| {
                    let mut menu = menu;
                    for one in View::ALL {
                        let this = this.clone();
                        let text = cx.text(&format!("calendar.view.{}", one.name()));
                        let read = text.clone();
                        menu = menu.item(
                            PopupMenuItem::element(move |_, cx| {
                                row()
                                    .relative()
                                    .w(px(190.))
                                    .justify_between()
                                    .child(text.clone())
                                    .child(
                                        div()
                                            .text_size(px(11.))
                                            .text_color(cx.paint().on_surface_variant)
                                            .child(key_of(one).to_uppercase()),
                                    )
                                    .named(format!("view {}", one.name()))
                            })
                            .accessibility_label(read)
                            .checked(one == view)
                            .on_click(move |_, window, cx| {
                                this.update(cx, |this, cx| this.turn(one, this.date, window, cx));
                            }),
                        );
                    }
                    menu = menu.separator();
                    let switch = |name: &'static str, id: &str, on: bool, change: fn(&mut Self)| {
                        let this = this.clone();
                        let text = cx.text(id);
                        let read = text.clone();
                        PopupMenuItem::element(move |_, _| {
                            div().relative().child(text.clone()).named(name)
                        })
                        .accessibility_label(read)
                        .checked(on)
                        .on_click(move |_, _, cx| {
                            this.update(cx, |this, cx| {
                                change(this);
                                this.keep(cx);
                            });
                        })
                    };
                    menu = menu.item(switch(
                        "weekends",
                        "calendar.showWeekends",
                        !kept.no_weekends,
                        |this| this.kept.no_weekends = !this.kept.no_weekends,
                    ));
                    if todos {
                        menu = menu
                            .item(switch(
                                "done",
                                "calendar.tasks.showCompleted",
                                !kept.no_done,
                                |this| this.kept.no_done = !this.kept.no_done,
                            ))
                            .item(switch(
                                "followed",
                                "calendar.tasks.showFollowed",
                                kept.followed,
                                |this| this.kept.followed = !this.kept.followed,
                            ));
                    }
                    menu
                }),
        )
    }

    /// The page's keys, while nothing is written.
    pub(crate) fn key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = &event.keystroke;
        if key.key == "escape" {
            if self.back(window, cx) {
                cx.stop_propagation();
            }
            return;
        }
        let held = key.modifiers;
        if held.control
            || held.alt
            || held.platform
            || self.float.is_some()
            || self.full.is_some()
            || window.has_focused_input(cx)
            || window.has_active_dialog(cx)
        {
            return;
        }
        let views = View::ALL.into_iter().find(|view| key_of(*view) == key.key);
        if let Some(view) = views {
            return self.turn(view, self.date, window, cx);
        }
        match key.key.as_str() {
            "/" => self.search(Asked::default(), window, cx),
            "t" => self.today(window, cx),
            "j" | "n" => self.step(1, window, cx),
            "k" | "p" => self.step(-1, window, cx),
            "c" => self.create(Kind::Event, window, cx),
            _ => return,
        }
        cx.stop_propagation();
    }

    pub(crate) fn draw_trouble(&self, cx: &Context<Self>) -> Option<Div> {
        let text: SharedString = self.trouble.clone()?;
        let paint = cx.paint();
        Some(
            row()
                .flex_none()
                .relative()
                .gap(px(8.))
                .px(px(16.))
                .py(px(8.))
                .bg(paint.warning_container)
                .text_color(paint.on_warning_container)
                .child(symbol("info").flex_none().size(px(18.)))
                .child(div().flex_1().min_w_0().child(text))
                .named("trouble"),
        )
    }
}
