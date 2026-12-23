//! Looking for events: by their words, a calendar, who is invited, the place, and between dates.

use crate::{
    Calendar,
    choice::choice,
    layout::add_days,
    model::{Shown, color, instant, iso, own_dates, title_of},
    stage::Full,
    times::date_field,
};
use gpui::{
    AnyElement, AppContext, Context, Div, Entity, EventEmitter, FontWeight, Point, Render, Role,
    SharedString, Subscription, UniformListScrollHandle, Window, div, point, prelude::*, px,
    uniform_list,
};
use gpui_component::{
    Sizable,
    button::{Button, ButtonVariants},
    date_picker::{DatePicker, DatePickerEvent, DatePickerState},
    input::{Input, InputEvent, InputState},
    scroll::ScrollableElement,
};
use jiff::civil::Date;
use ows_api::calendar::{EventList, EventListInput, event_list::Search as SearchWords};
use ows_ui::{
    Calls, Loaded, Named, Paints, Route, When, Words,
    parts::{column, empty, failed, field, icon_button, main_head, quiet, row, waiting_rows},
    pick::{Chosen, People, Someone},
};

/// The server looks through no more than this at once.
const MOST_DAYS: i32 = 4019;
const ROW: f32 = 40.;

/// What is looked for, as an address holds it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Asked {
    pub words: String,
    pub calendar: Option<String>,
    pub person: Option<String>,
    pub location: String,
    pub without: String,
    pub from: Option<Date>,
    pub to: Option<Date>,
}
impl Asked {
    pub fn of(route: &Route) -> Option<Self> {
        let text = |name: &str| route.get(name).unwrap_or_default().trim().to_owned();
        let some = |name: &str| Some(text(name)).filter(|text| !text.is_empty());
        let asked = Self {
            words: text("search"),
            calendar: some("calendar"),
            person: some("person"),
            location: text("location"),
            without: text("without"),
            from: text("from").parse().ok(),
            to: text("to").parse().ok(),
        };
        (asked != Self::default()).then_some(asked)
    }
    /// The first and the last day that are looked through: five years around today, or ten from the one that is said.
    pub fn days(&self, today: Date) -> Option<(Date, Date)> {
        let year = |date: Option<Date>, by: i16| date.map(|date| date.year() + by);
        let first = year(self.to, -10).unwrap_or(today.year() - 5);
        let last = year(self.from, 10).unwrap_or(today.year() + 5);
        let first = self.from.or_else(|| Date::new(first, 1, 1).ok())?;
        let last = self.to.or_else(|| Date::new(last, 12, 31).ok())?;
        let days = crate::layout::days_between(first, last);
        (0..MOST_DAYS).contains(&days).then_some((first, last))
    }
}

pub enum Found {
    Closed,
    /// The person opened one of the results.
    Open(Box<Shown>, Point<gpui::Pixels>),
}

pub struct Search {
    words: Entity<InputState>,
    location: Entity<InputState>,
    without: Entity<InputState>,
    people: Entity<People>,
    from: Entity<DatePickerState>,
    to: Entity<DatePickerState>,
    asked: Asked,
    calendars: Vec<(Option<String>, SharedString)>,
    /// Calendars the person took off the days are not looked through.
    hidden: Vec<String>,
    options: bool,
    found: Option<Loaded<Vec<Shown>>>,
    trouble: bool,
    turn: usize,
    list: UniformListScrollHandle,
    _heard: Vec<Subscription>,
}
impl EventEmitter<Found> for Search {}

impl Search {
    fn new(
        asked: Asked,
        calendars: Vec<(Option<String>, SharedString)>,
        hidden: Vec<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut input = |text: &str, hint: SharedString| {
            let text = text.to_owned();
            cx.new(|cx| {
                InputState::new(window, cx)
                    .placeholder(hint)
                    .default_value(text)
            })
        };
        let words = input(&asked.words, "".into());
        let location = input(&asked.location, "".into());
        let without = input(&asked.without, "".into());
        let hint = cx.text("calendar.find.hint");
        words.update(cx, |words, cx| {
            words.set_placeholder(hint, window, cx);
            words.focus(window, cx);
        });
        let hint = cx.text("calendar.find.anyone");
        let person = asked.person.clone();
        let people = cx.new(|cx| {
            let known = person.map(|id| Someone::person(&id, &id));
            People::new(hint, window, cx)
                .one()
                .patient()
                .having(known.into_iter().collect())
        });
        let from = date_field(asked.from, window, cx);
        let to = date_field(asked.to, window, cx);
        let heard = vec![
            cx.subscribe(&words, |this: &mut Self, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.look(cx);
                }
            }),
            cx.subscribe(&location, |this: &mut Self, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.look(cx);
                }
            }),
            cx.subscribe(&without, |this: &mut Self, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.look(cx);
                }
            }),
            cx.subscribe(&people, |this, people, _: &Chosen, cx| {
                this.asked.person = people.read(cx).ids().pop();
            }),
            cx.subscribe(&from, |this, _, event: &DatePickerEvent, _| {
                let DatePickerEvent::Change(value) = event;
                this.asked.from = value.start().map(|start| start.date());
            }),
            cx.subscribe(&to, |this, _, event: &DatePickerEvent, _| {
                let DatePickerEvent::Change(value) = event;
                this.asked.to = value.start().map(|start| start.date());
            }),
            cx.follow(&["calendar."], |this, cx| {
                if this.found.is_some() {
                    this.read(cx);
                }
            }),
        ];
        let begun = asked != Asked::default();
        let mut this = Self {
            words,
            location,
            without,
            people,
            from,
            to,
            asked,
            calendars,
            hidden,
            options: false,
            found: None,
            trouble: false,
            turn: 0,
            list: UniformListScrollHandle::new(),
            _heard: heard,
        };
        if begun {
            this.look(cx);
        }
        this
    }

    fn look(&mut self, cx: &mut Context<Self>) {
        let text = |input: &Entity<InputState>| input.read(cx).value().trim().to_owned();
        self.asked.words = text(&self.words);
        self.asked.location = text(&self.location);
        self.asked.without = text(&self.without);
        self.options = false;
        self.found = Some(Loaded::Waiting);
        self.read(cx);
        cx.notify();
    }
    fn read(&mut self, cx: &mut Context<Self>) {
        self.turn += 1;
        let turn = self.turn;
        let clock = cx.clock();
        let days = self.asked.days(clock.now().date());
        self.trouble = days.is_none();
        let Some((first, last)) = days else {
            return;
        };
        let start = |day: Date| iso(instant(day.at(0, 0, 0, 0), &clock.zone));
        let input = EventListInput {
            from: Some(start(first)),
            to: Some(start(add_days(last, 1))),
            time_zone: Some(Calendar::zone_name(cx)),
            calendars: self.asked.calendar.clone().map(|one| vec![one]),
            search: Some(SearchWords {
                words: Some(self.asked.words.clone()),
                location: Some(self.asked.location.clone()),
                without: Some(self.asked.without.clone()),
                person: Some(self.asked.person.clone().unwrap_or_default()),
            }),
            ..Default::default()
        };
        let all = self.asked.calendar.is_some();
        cx.call::<EventList>(input, move |this, answer, _| {
            if this.turn != turn {
                return;
            }
            let hidden = &this.hidden;
            let answer = answer.map(|answer| {
                answer
                    .occurrences
                    .unwrap_or_default()
                    .into_iter()
                    .filter(|one| {
                        all || one.invited == Some(true) || !hidden.contains(&one.calendar)
                    })
                    .filter_map(Shown::of)
                    .collect()
            });
            this.found.get_or_insert(Loaded::Waiting).take(answer);
        });
    }

    fn draw_options(&self, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let this = cx.entity();
        let calendar = choice(
            "find-calendar",
            cx.text("calendar.find.calendar"),
            self.calendars.clone(),
            &self.asked.calendar,
            true,
            move |calendar, _, cx| {
                this.update(cx, |this, cx| {
                    this.asked.calendar = calendar;
                    cx.notify();
                });
            },
        );
        let input = |name: &'static str, input: &Entity<InputState>| {
            div().relative().child(Input::new(input)).named(name)
        };
        let date = |name: &'static str, state: &Entity<DatePickerState>| {
            div()
                .relative()
                .child(DatePicker::new(state).cleanable(true))
                .named(name)
        };
        let half = |part: Div| part.flex_1().min_w_0();
        let pair = |one: Div, other: Div| {
            row()
                .items_start()
                .gap(px(16.))
                .child(half(one))
                .child(half(other))
        };
        column()
            .relative()
            .flex_none()
            .gap(px(12.))
            .px(px(20.))
            .py(px(14.))
            .border_b_1()
            .border_color(paint.outline_variant)
            .child(pair(
                field(cx.text("calendar.find.calendar"), calendar, cx),
                field(
                    cx.text("calendar.find.who"),
                    div()
                        .relative()
                        .child(self.people.clone())
                        .named("find-who"),
                    cx,
                ),
            ))
            .child(pair(
                field(
                    cx.text("calendar.find.where"),
                    input("find-where", &self.location),
                    cx,
                ),
                field(
                    cx.text("calendar.find.without"),
                    input("find-without", &self.without),
                    cx,
                ),
            ))
            .child(pair(
                field(
                    cx.text("calendar.find.from"),
                    date("find-from", &self.from),
                    cx,
                ),
                field(cx.text("calendar.find.to"), date("find-to", &self.to), cx),
            ))
            .child(
                row().justify_end().child(
                    Button::new("find-now")
                        .primary()
                        .small()
                        .label(cx.text("calendar.search.open"))
                        .on_click(cx.listener(|this, _, _, cx| this.look(cx)))
                        .named("find-now"),
                ),
            )
            .named("find-options")
    }

    fn draw_row(&self, at: usize, found: &[Shown], cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let clock = cx.clock();
        let shown = &found[at];
        let day = |one: &Shown| {
            own_dates(&one.it.time).map_or_else(
                || clock.zone.to_datetime(one.placed.start).date(),
                |(first, _)| first,
            )
        };
        let date = day(shown);
        let first = at == 0 || day(&found[at - 1]) != date;
        let when = if shown.it.time.kind == "allDay" {
            cx.text("calendar.allDay")
        } else {
            let start = shown.placed.start.as_millisecond();
            let end = shown.placed.end.as_millisecond();
            format!("{} \u{2013} {}", clock.time(start), clock.time(end)).into()
        };
        let title = title_of(&shown.it, cx);
        let one = shown.clone();
        let place = shown.it.location.clone();
        row()
            .h(px(ROW))
            .px(px(20.))
            .gap(px(12.))
            .child(
                div()
                    .w(px(190.))
                    .flex_none()
                    .truncate()
                    .font_weight(FontWeight::MEDIUM)
                    .children(first.then(|| clock.day_of(date))),
            )
            .child(
                row()
                    .id(at)
                    .role(Role::Button)
                    .aria_label(title.clone())
                    .tab_index(0)
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .h(px(34.))
                    .gap(px(12.))
                    .px(px(10.))
                    .rounded(px(8.))
                    .cursor_pointer()
                    .hover(|line| line.bg(paint.surface_container))
                    .child(
                        div()
                            .size(px(10.))
                            .flex_none()
                            .rounded_full()
                            .bg(color(&shown.it.color)),
                    )
                    .child(
                        div()
                            .w(px(150.))
                            .flex_none()
                            .truncate()
                            .child(quiet(when, cx)),
                    )
                    .child(div().truncate().child(title.clone()))
                    .children(place.map(|place| div().flex_1().truncate().child(quiet(place, cx))))
                    .on_click(cx.listener(move |_, event: &gpui::ClickEvent, window, cx| {
                        let middle = window.viewport_size().width / 2.;
                        let at = event.position();
                        cx.emit(Found::Open(Box::new(one.clone()), point(middle, at.y)));
                    }))
                    .named(format!("found-event {title}")),
            )
            .into_any_element()
    }
}

impl Render for Search {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let head = main_head(cx)
            .child(
                icon_button("find-close", "arrow_back", cx.text("calendar.close"))
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(Found::Closed)))
                    .named("find-close"),
            )
            .child(
                div()
                    .relative()
                    .flex_1()
                    .max_w(px(640.))
                    .child(Input::new(&self.words).cleanable(true))
                    .named("find-words"),
            )
            .child(
                icon_button("find-more", "tune", cx.text("calendar.find.options"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.options = !this.options;
                        cx.notify();
                    }))
                    .named("find-more"),
            )
            .child(
                Button::new("find-go")
                    .primary()
                    .small()
                    .label(cx.text("calendar.search.open"))
                    .on_click(cx.listener(|this, _, _, cx| this.look(cx)))
                    .named("find-go"),
            );
        let body = if self.trouble {
            div()
                .relative()
                .p(px(20.))
                .text_color(paint.error)
                .child(cx.text("calendar.find.range"))
                .named("problem")
                .into_any_element()
        } else {
            match &self.found {
                None => empty(
                    "search",
                    cx.text("calendar.find.begin"),
                    None::<SharedString>,
                    cx,
                )
                .into_any_element(),
                Some(Loaded::Waiting) => div().p(px(20.)).child(waiting_rows(6)).into_any_element(),
                Some(Loaded::Failed(error)) => {
                    failed(error, cx.listener(|this, _, _, cx| this.look(cx)), cx)
                        .into_any_element()
                }
                Some(Loaded::Ready(found)) if found.is_empty() => empty(
                    "search",
                    cx.text("calendar.find.empty"),
                    None::<SharedString>,
                    cx,
                )
                .into_any_element(),
                Some(Loaded::Ready(found)) => {
                    let count = [("count", found.len().into())];
                    let said = cx.text_with("calendar.find.results", &count);
                    let found = found.clone();
                    let this = cx.entity();
                    column()
                        .size_full()
                        .child(
                            div()
                                .relative()
                                .px(px(20.))
                                .py(px(8.))
                                .child(quiet(said, cx))
                                .named("find-count"),
                        )
                        .child(
                            div()
                                .relative()
                                .flex_1()
                                .min_h_0()
                                .child(
                                    uniform_list("found", found.len(), move |range, _, cx| {
                                        this.update(cx, |this, cx| {
                                            range
                                                .map(|at| this.draw_row(at, &found, cx))
                                                .collect::<Vec<_>>()
                                        })
                                    })
                                    .track_scroll(&self.list)
                                    .size_full(),
                                )
                                .vertical_scrollbar(&self.list),
                        )
                        .into_any_element()
                }
            }
        };
        column()
            .id("find")
            .relative()
            .size_full()
            .child(head)
            .children(self.options.then(|| self.draw_options(cx)))
            .child(div().flex_1().min_h_0().child(body))
            .named("find-page")
    }
}

impl Calendar {
    pub(crate) fn search(&mut self, asked: Asked, window: &mut Window, cx: &mut Context<Self>) {
        self.close(window, cx);
        let mut calendars = vec![(None, cx.text("calendar.find.active"))];
        for one in self.calendars.ready().into_iter().flatten() {
            if one.access != "freeBusy" {
                calendars.push((Some(one.id.clone()), one.name.clone().into()));
            }
        }
        let hidden = self.kept.hidden.iter().cloned().collect();
        let view = cx.new(|cx| Search::new(asked, calendars, hidden, window, cx));
        let heard = cx.subscribe_in(
            &view,
            window,
            |this, _, found: &Found, window, cx| match found {
                Found::Closed => this.close(window, cx),
                Found::Open(shown, at) => this.show_event((**shown).clone(), *at, window, cx),
            },
        );
        self.full = Some(Full::of(view, heard).staying());
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    #[test]
    fn an_address_says_what_is_looked_for() {
        let asked = Asked::of(&Route::parse("#/calendar?search=plan&from=2026-03-01", "").unwrap());
        let asked = asked.unwrap();
        assert_eq!(asked.words, "plan");
        assert_eq!(asked.from, Some(date(2026, 3, 1)));
        assert_eq!(
            Asked::of(&Route::parse("#/calendar/week", "").unwrap()),
            None
        );
    }
    #[test]
    fn the_days_are_those_the_server_takes() {
        let today = date(2026, 12, 24);
        let days = |from, to| {
            Asked {
                from,
                to,
                ..Default::default()
            }
            .days(today)
        };
        assert_eq!(
            days(None, None),
            Some((date(2021, 1, 1), date(2031, 12, 31)))
        );
        assert_eq!(
            days(Some(date(2020, 5, 5)), None),
            Some((date(2020, 5, 5), date(2030, 12, 31)))
        );
        assert_eq!(days(Some(date(2026, 5, 5)), Some(date(2026, 5, 4))), None);
        assert_eq!(days(Some(date(2000, 1, 1)), Some(date(2026, 5, 4))), None);
    }
}
