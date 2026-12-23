//! The head of the overview: which days are looked at, what is searched for, and the way to the person's duties.

use crate::{
    overview::Overview,
    period::{LAST, Period, earliest},
    rows::{link, tab},
};
use gpui::{App, Context, Div, Entity, SharedString, Window, div, prelude::*, px};
use gpui_component::{
    Disableable, Icon, Sizable,
    button::{Button, ButtonVariants},
    date_picker::{DatePicker, DatePickerState},
    input::Input,
    menu::{DropdownMenu, PopupMenuItem},
};
use jiff::civil::Date;
use ows_ui::{
    Named, Paints, When, Words,
    parts::{Ask, column, field, quiet, row, symbol},
    pick::date_field,
};

impl Overview {
    fn ask_dates(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let range = &self.range;
        let (first, last) = (range.first(), range.last());
        let from = date_field(Some(first), window, cx);
        let to = date_field(Some(last), window, cx);
        let (today, begin) = (range.today, earliest(range.today, self.kept_days));
        let days = self.kept_days;
        let chosen = {
            let (from, to) = (from.clone(), to.clone());
            move |cx: &App| -> Option<(Date, Date)> {
                let from = from.read(cx).date().start()?;
                let to = to.read(cx).date().start()?;
                (begin <= from && from <= to && to <= today).then_some((from, to))
            }
        };
        let this = cx.entity();
        let agreed = chosen.clone();
        Ask::new(cx.text("workbench.custom"), cx.text("workbench.apply"))
            .width(420.)
            .open(
                move |_, cx| {
                    let ok = chosen(cx).is_some();
                    let given = [
                        ("count", days.into()),
                        ("date", cx.clock().date_of(begin).into()),
                    ];
                    let said = if ok {
                        cx.text_with("workbench.dateLimit", &given)
                    } else {
                        cx.text_with("workbench.dateError", &given)
                    };
                    let date = |name: &'static str, state: &Entity<DatePickerState>| {
                        div()
                            .relative()
                            .child(DatePicker::new(state))
                            .named(name)
                            .into_any_element()
                    };
                    column()
                        .gap(px(12.))
                        .child(
                            row()
                                .items_start()
                                .gap(px(12.))
                                .child(
                                    field(cx.text("workbench.from"), date("from", &from), cx)
                                        .flex_1(),
                                )
                                .child(
                                    field(cx.text("workbench.through"), date("through", &to), cx)
                                        .flex_1(),
                                ),
                        )
                        .child(quiet(said, cx).when(!ok, |said| said.text_color(cx.paint().error)))
                        .into_any_element()
                },
                move |_, cx| {
                    let Some((from, to)) = agreed(cx) else {
                        return false;
                    };
                    this.update(cx, |this, cx| this.choose_period(Period::Own(from, to), cx));
                    true
                },
                window,
                cx,
            );
    }

    fn draw_periods(&self, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let clock = cx.clock();
        let (today, first_day, days) = (self.range.today, clock.first_day, self.kept_days);
        let main = [Period::Today, Period::Week, Period::Month]
            .into_iter()
            .filter(|period| period.is_kept(today, first_day, days))
            .map(|period| {
                let id = period.id();
                tab(
                    id,
                    cx.text(&format!("workbench.period.{id}")),
                    self.period == period,
                    cx,
                )
                .on_click(cx.listener(move |this, _, _, cx| this.choose_period(period, cx)))
                .named(format!("period {id}"))
            })
            .collect::<Vec<_>>();
        let last = LAST.map(|(days, _)| Period::Last(days));
        let more: Vec<_> = [Period::LastWeek, Period::LastMonth]
            .into_iter()
            .chain(last)
            .filter(|period| *period == Period::LastWeek || period.is_kept(today, first_day, days))
            .collect();
        let own = match self.period {
            Period::Own(from, to) => Some(clock.dates(from, to).into()),
            other if more.contains(&other) => {
                Some(cx.text(&format!("workbench.period.{}", other.id())))
            }
            _ => None,
        };
        let is_more = own.is_some();
        let this = cx.entity();
        let period = self.period;
        row()
            .flex_none()
            .p(px(3.))
            .gap(px(2.))
            .rounded_full()
            .border_1()
            .border_color(paint.outline_variant)
            .children(main)
            .child(
                div().relative().named("more-dates").child(
                    Button::new("more-dates")
                        .ghost()
                        .small()
                        .rounded_full()
                        .label(own.unwrap_or_else(|| cx.text("workbench.more")))
                        .accessibility_label(cx.text("workbench.moreDates"))
                        .when(is_more, |more| {
                            more.bg(paint.secondary_container)
                                .text_color(paint.on_secondary_container)
                        })
                        .dropdown_caret(true)
                        .dropdown_menu(move |menu, _, cx| {
                            let item = |id: &'static str, label: SharedString| {
                                let read = label.clone();
                                PopupMenuItem::element(move |_, _| {
                                    div()
                                        .relative()
                                        .child(label.clone())
                                        .named(format!("period {id}"))
                                })
                                .accessibility_label(read)
                            };
                            let menu = more.iter().fold(menu, |menu, one| {
                                let (this, one) = (this.clone(), *one);
                                let id = one.id();
                                menu.item(
                                    item(id, cx.text(&format!("workbench.period.{id}")))
                                        .checked(one == period)
                                        .on_click(move |_, _, cx| {
                                            this.update(cx, |this, cx| this.choose_period(one, cx))
                                        }),
                                )
                            });
                            let this = this.clone();
                            menu.item(
                                item("custom", cx.text("workbench.custom"))
                                    .checked(matches!(period, Period::Own(..)))
                                    .on_click(move |_, window, cx| {
                                        this.update(cx, |this, cx| this.ask_dates(window, cx))
                                    }),
                            )
                        }),
                ),
            )
    }

    pub(crate) fn draw_head(&self, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let has_duties = self.data.requests.ready() == Some(&true)
            || self.data.groups.ready().into_iter().flatten().any(|group| {
                let leads = matches!(group.my_role.as_deref(), Some("owner" | "manager"));
                let waits = |count: Option<f64>| count.is_some_and(|count| count > 0.);
                leads
                    && (waits(group.pending_join_requests_count)
                        || waits(group.pending_moderation_count))
            });
        let title = row()
            .gap(px(12.))
            .child(
                div()
                    .text_size(px(24.))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child(cx.text("workbench.overview")),
            )
            .child(quiet(cx.clock().day_of(self.range.today), cx))
            .child(div().flex_1())
            .child(
                div().w(px(260.)).relative().named("search").child(
                    Input::new(&self.query)
                        .small()
                        .prefix(symbol("search").size(px(16.)))
                        .cleanable(true),
                ),
            )
            .child(
                div()
                    .relative()
                    .child(
                        link(
                            "duties",
                            cx.text("workbench.manage.title"),
                            "#/workbench?view=management",
                        )
                        .icon(symbol("group")),
                    )
                    .children(has_duties.then(|| {
                        div()
                            .id("duties-wait")
                            .aria_label(cx.text("workbench.manage.pending"))
                            .absolute()
                            .top(px(3.))
                            .right(px(3.))
                            .size(px(7.))
                            .rounded_full()
                            .bg(paint.error)
                            .named("duties-wait")
                    }))
                    .named("duties"),
            );
        let tools = row()
            .gap(px(10.))
            .child(self.draw_periods(cx))
            .child(quiet(
                cx.clock().dates(self.range.first(), self.range.last()),
                cx,
            ))
            .child(div().flex_1())
            .child(
                Button::new("refresh")
                    .ghost()
                    .small()
                    .icon(Icon::from(symbol("refresh")))
                    .label(cx.text("workbench.refresh"))
                    .loading(self.is_reading())
                    .disabled(self.is_reading())
                    .on_click(cx.listener(|this, _, _, cx| this.read_all(cx)))
                    .named(if self.is_reading() {
                        "refreshing"
                    } else {
                        "refresh"
                    }),
            );
        column().w_full().gap(px(10.)).child(title).child(tools)
    }
}
