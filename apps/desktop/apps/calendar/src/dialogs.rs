//! Dialogs that show a view, and the small ones of the calendar: a new calendar, calendars to subscribe to.

use crate::{choice::choice, model::color};
use gpui::{
    AppContext, Context, Entity, EventEmitter, Render, SharedString, Subscription, Window, div,
    prelude::*, px,
};
use gpui_component::{
    Sizable, WindowExt,
    button::{Button, ButtonVariants},
    input::{Input, InputEvent, InputState},
    scroll::ScrollableElement,
};
use ows_api::calendar::{
    CalendarCreate, CalendarCreateInput, CalendarDiscover, CalendarDiscoverInput,
    CalendarSubscribe, CalendarSubscribeInput, CalendarUnsubscribe, CalendarUnsubscribeInput,
    calendar_list::Calendar as Shared,
};
use ows_ui::{
    Calls, Loaded, Named, Paints, Words,
    parts::{Ask, chip, column, empty, failed, field, quiet, row, toast, waiting_rows},
};
use std::time::Duration;

/// Shows a view that does by itself what it offers: there is nothing to save at the end.
pub fn show<V: Render>(
    title: SharedString,
    width: f32,
    view: Entity<V>,
    window: &mut Window,
    cx: &mut gpui::App,
) {
    let done = cx.text("calendar.done");
    window.open_dialog(cx, move |dialog, _, _| {
        dialog
            .w(px(width))
            .title(title.clone())
            .child(view.clone())
            .footer(
                row().w_full().justify_end().child(
                    Button::new("done")
                        .primary()
                        .label(done.clone())
                        .on_click(|_, window, cx| window.close_dialog(cx))
                        .named("done"),
                ),
            )
    });
}

/// What a dialog says when something it did has to be seen among the calendars.
pub struct CalendarsChanged;

pub struct NewCalendar {
    name: Entity<InputState>,
    description: Entity<InputState>,
    team: bool,
    organization: String,
    problem: Option<SharedString>,
    sending: bool,
}
impl EventEmitter<CalendarsChanged> for NewCalendar {}
impl NewCalendar {
    pub fn ask(window: &mut Window, cx: &mut gpui::App) -> Entity<Self> {
        let view = cx.new(|cx| {
            let hint = cx.text("calendar.calendarName");
            let name = cx.new(|cx| InputState::new(window, cx).placeholder(hint));
            let hint = cx.text("calendar.addDescription");
            let description = cx.new(|cx| InputState::new(window, cx).placeholder(hint));
            name.update(cx, |name, cx| name.focus(window, cx));
            Self {
                name,
                description,
                team: false,
                organization: "freeBusy".into(),
                problem: None,
                sending: false,
            }
        });
        let (body, made) = (view.clone(), view.clone());
        Ask::new(
            cx.text("calendar.createCalendar"),
            cx.text("calendar.createCalendarButton"),
        )
        .open(
            move |_, _| body.clone().into_any_element(),
            move |window, cx| {
                made.update(cx, |this, cx| this.make(window, cx));
                false
            },
            window,
            cx,
        );
        view
    }
    fn make(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.name.read(cx).value().trim().to_owned();
        if name.is_empty() || self.sending {
            return self.name.update(cx, |name, cx| name.focus(window, cx));
        }
        self.sending = true;
        let description = self.description.read(cx).value().trim().to_owned();
        let input = CalendarCreateInput {
            name,
            description: Some(description).filter(|text| !text.is_empty()),
            kind: Some(if self.team { "team" } else { "personal" }.into()),
            organization: Some(self.organization.clone()),
            ..Default::default()
        };
        cx.call_in::<CalendarCreate>(window, input, |this, answer, window, cx| {
            this.sending = false;
            match answer {
                Ok(_) => {
                    window.close_dialog(cx);
                    toast(cx.text("calendar.calendarCreated"), window, cx);
                    cx.emit(CalendarsChanged);
                }
                Err(error) => this.problem = Some(cx.problem(&error)),
            }
        });
    }
}

/// What the whole organization sees of a calendar.
pub fn organization_choice<V: 'static>(
    chosen: &String,
    enabled: bool,
    choose: impl Fn(&mut V, String, &mut Window, &mut Context<V>) + Clone + 'static,
    cx: &mut Context<V>,
) -> gpui::AnyElement {
    let this = cx.entity();
    let options = ["none", "freeBusy", "read"].map(|one| {
        let text = cx.text(&format!("calendar.organization.{one}"));
        (one.to_owned(), text)
    });
    choice(
        "organization",
        cx.text("calendar.organizationAccess"),
        options.into(),
        chosen,
        enabled,
        move |value, window, cx| {
            let choose = choose.clone();
            this.update(cx, |this, cx| choose(this, value, window, cx));
        },
    )
}

impl Render for NewCalendar {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        let kinds = vec![
            (false, cx.text("calendar.team.kind.personal")),
            (true, cx.text("calendar.team.kind.team")),
        ];
        let kind = choice(
            "kind",
            cx.text("calendar.team.calendarKind"),
            kinds,
            &self.team,
            true,
            move |team, _, cx| {
                this.update(cx, |this, cx| {
                    this.team = team;
                    // A calendar of a team is there for others to see.
                    if team {
                        this.organization = "read".into();
                    }
                    cx.notify();
                });
            },
        );
        let organization = organization_choice(
            &self.organization,
            true,
            |this: &mut Self, value, _, cx| {
                this.organization = value;
                cx.notify();
            },
            cx,
        );
        column()
            .gap(px(14.))
            .child(field(
                cx.text("calendar.calendarName"),
                div()
                    .relative()
                    .child(Input::new(&self.name))
                    .named("calendar-name"),
                cx,
            ))
            .child(field(cx.text("calendar.team.calendarKind"), kind, cx))
            .child(field(
                cx.text("calendar.organizationAccess"),
                organization,
                cx,
            ))
            .child(field(
                cx.text("calendar.addDescription"),
                div()
                    .relative()
                    .child(Input::new(&self.description))
                    .named("calendar-description"),
                cx,
            ))
            .children(problem_text(self.problem.as_ref(), cx))
    }
}

/// What went wrong, below the fields it is about.
pub fn problem_text(problem: Option<&SharedString>, cx: &gpui::App) -> Option<gpui::Div> {
    let ink = cx.paint().error;
    problem.map(|text| {
        div()
            .relative()
            .text_color(ink)
            .child(text.clone())
            .named("problem")
    })
}

/// The calendars of the organization's teams that a person may subscribe to.
pub struct Discover {
    input: Entity<InputState>,
    found: Loaded<Vec<Shared>>,
    turn: usize,
    problem: Option<SharedString>,
    _heard: Subscription,
}
impl EventEmitter<CalendarsChanged> for Discover {}
impl Discover {
    pub fn show(window: &mut Window, cx: &mut gpui::App) -> Entity<Self> {
        let view = cx.new(|cx| {
            let hint = cx.text("calendar.team.searchPlaceholder");
            let input = cx.new(|cx| InputState::new(window, cx).placeholder(hint));
            input.update(cx, |input, cx| input.focus(window, cx));
            let heard = cx.subscribe(&input, |this: &mut Self, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    this.look(cx);
                }
            });
            let mut this = Self {
                input,
                found: Loaded::Waiting,
                turn: 0,
                problem: None,
                _heard: heard,
            };
            this.read(cx);
            this
        });
        show(
            cx.text("calendar.team.browseTitle"),
            520.,
            view.clone(),
            window,
            cx,
        );
        view
    }
    fn look(&mut self, cx: &mut Context<Self>) {
        self.turn += 1;
        let turn = self.turn;
        cx.spawn(async move |this, cx| {
            let pause = cx.background_executor().timer(Duration::from_millis(150));
            pause.await;
            let _ = this.update(cx, |this, cx| {
                if this.turn == turn {
                    this.read(cx);
                }
            });
        })
        .detach();
    }
    fn read(&mut self, cx: &mut Context<Self>) {
        let query = self.input.read(cx).value().trim().to_owned();
        let turn = self.turn;
        let input = CalendarDiscoverInput {
            query: Some(query).filter(|query| !query.is_empty()),
            ..Default::default()
        };
        cx.call::<CalendarDiscover>(input, move |this, answer, _| {
            if this.turn == turn {
                this.found.take(answer.map(|answer| answer.calendars));
            }
        });
    }
    fn turn_subscription(&mut self, one: &Shared, window: &mut Window, cx: &mut Context<Self>) {
        self.problem = None;
        let calendar = one.id.clone();
        if one.subscribed == Some(true) {
            let input = CalendarUnsubscribeInput { calendar };
            cx.call_in::<CalendarUnsubscribe>(window, input, |this, answer, _, cx| {
                this.turned(answer.err(), cx);
            });
        } else {
            let input = CalendarSubscribeInput { calendar };
            cx.call_in::<CalendarSubscribe>(window, input, |this, answer, _, cx| {
                this.turned(answer.err(), cx);
            });
        }
    }
    fn turned(&mut self, error: Option<ows_client::CallError>, cx: &mut Context<Self>) {
        self.problem = error.map(|error| cx.problem(&error));
        self.read(cx);
        cx.emit(CalendarsChanged);
    }
}
impl Render for Discover {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let list = match &self.found {
            Loaded::Waiting => waiting_rows(3).into_any_element(),
            Loaded::Failed(error) => {
                failed(error, cx.listener(|this, _, _, cx| this.read(cx)), cx).into_any_element()
            }
            Loaded::Ready(found) if found.is_empty() => empty(
                "event",
                cx.text("calendar.team.empty"),
                None::<SharedString>,
                cx,
            )
            .into_any_element(),
            Loaded::Ready(found) => {
                let rows = found.clone().into_iter().map(|one| {
                    let on = one.subscribed == Some(true);
                    let level = cx.text(&format!("calendar.level.{}", one.access));
                    let owner = one.owner.name.as_ref().unwrap_or(&one.owner.id);
                    let team = one.kind.as_deref() == Some("team");
                    let name = one.name.clone();
                    let button = Button::new(SharedString::from(format!("subscribe {}", one.id)))
                        .small()
                        .label(cx.text(if on {
                            "calendar.team.unsubscribe"
                        } else {
                            "calendar.team.subscribe"
                        }));
                    let button = if on {
                        button.outline()
                    } else {
                        button.primary()
                    };
                    row()
                        .gap(px(12.))
                        .py(px(8.))
                        .child(
                            div()
                                .size(px(14.))
                                .flex_none()
                                .rounded(px(4.))
                                .bg(color(&one.color)),
                        )
                        .child(
                            column()
                                .flex_1()
                                .min_w_0()
                                .child(
                                    row()
                                        .gap(px(8.))
                                        .child(div().truncate().child(name.clone()))
                                        .children(team.then(|| {
                                            chip(
                                                cx.text("calendar.team.badge"),
                                                paint.secondary_container,
                                                paint.on_secondary_container,
                                            )
                                        })),
                                )
                                .child(quiet(format!("{owner} · {level}"), cx)),
                        )
                        .child(
                            button
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.turn_subscription(&one, window, cx);
                                }))
                                .named(format!("subscribe {name}")),
                        )
                });
                column()
                    .max_h(px(360.))
                    .children(rows.collect::<Vec<_>>())
                    .overflow_y_scrollbar()
                    .into_any_element()
            }
        };
        column()
            .gap(px(12.))
            .child(
                div()
                    .relative()
                    .child(Input::new(&self.input))
                    .named("discover-search"),
            )
            .children(problem_text(self.problem.as_ref(), cx))
            .child(list)
    }
}
