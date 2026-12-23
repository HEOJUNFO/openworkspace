//! What the time of the shown days went into.

use crate::dialogs::show;
use gpui::{
    AppContext, Context, Div, Entity, FontWeight, Hsla, Render, Role, SharedString, Subscription,
    Window, div, prelude::*, px, relative,
};
use gpui_component::{
    input::{Input, InputEvent, InputState},
    scroll::ScrollableElement,
};
use jiff::civil::Date;
use ows_api::calendar::{InsightsGet, InsightsGetInput, InsightsGetOutput};
use ows_ui::{
    Calls, Loaded, Named, Paints, When, Words,
    parts::{column, empty, failed, field, quiet, row, waiting_rows},
    people::person,
};
use std::time::Duration;

pub struct Insights {
    from: String,
    to: String,
    zone: String,
    target: Entity<InputState>,
    found: Loaded<InsightsGetOutput>,
    turn: usize,
    _heard: Subscription,
}
impl Insights {
    pub fn show(
        (from, to): (String, String),
        zone: String,
        window: &mut Window,
        cx: &mut gpui::App,
    ) {
        let view = cx.new(|cx| {
            let target = cx.new(|cx| InputState::new(window, cx).default_value("15"));
            let heard = cx.subscribe(&target, |this: &mut Self, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    this.look(cx);
                }
            });
            let mut this = Self {
                from,
                to,
                zone,
                target,
                found: Loaded::Waiting,
                turn: 0,
                _heard: heard,
            };
            this.read(cx);
            this
        });
        show(cx.text("calendar.insights.title"), 600., view, window, cx);
    }
    fn look(&mut self, cx: &mut Context<Self>) {
        self.turn += 1;
        let turn = self.turn;
        cx.spawn(async move |this, cx| {
            let pause = cx.background_executor().timer(Duration::from_millis(300));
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
        let turn = self.turn;
        let target = self.target.read(cx).value().trim().parse::<f64>().ok();
        let input = InsightsGetInput {
            from: self.from.clone(),
            to: self.to.clone(),
            time_zone: Some(self.zone.clone()),
            target_meeting_hours_per_week: target.filter(|hours| (0. ..=168.).contains(hours)),
        };
        cx.call::<InsightsGet>(input, move |this, answer, _| {
            if this.turn == turn {
                this.found.take(answer);
            }
        });
    }

    fn draw_found(&self, found: &InsightsGetOutput, cx: &Context<Self>) -> Div {
        let paint = cx.paint();
        let fact = |head: SharedString, value: SharedString, more: SharedString| {
            column()
                .flex_1()
                .min_w_0()
                .gap(px(2.))
                .p(px(12.))
                .rounded(px(10.))
                .bg(paint.surface_container)
                .child(quiet(head, cx))
                .child(
                    div()
                        .text_size(px(18.))
                        .font_weight(FontWeight::MEDIUM)
                        .child(value),
                )
                .child(quiet(more, cx))
        };
        let share = number(found.meeting_share_percent);
        let busiest = found.busiest_day.as_ref();
        let day = busiest.and_then(|day| day.date.parse::<Date>().ok());
        let target = found.target.as_ref().map(|target| {
            let actual = number(target.actual_weekly_hours);
            let wanted = number(target.weekly_hours);
            fact(
                cx.text("calendar.insights.targetStatus"),
                cx.text(&format!("calendar.insights.status.{}", target.status)),
                cx.text_with(
                    "calendar.insights.actualVsTarget",
                    &[
                        ("actual", actual.as_str().into()),
                        ("target", wanted.as_str().into()),
                    ],
                ),
            )
        });
        let facts = row()
            .items_stretch()
            .gap(px(10.))
            .child(fact(
                cx.text("calendar.insights.totalMeetings"),
                hours(found.total_meeting_minutes, cx),
                cx.text_with(
                    "calendar.insights.shareOfWork",
                    &[("percent", share.as_str().into())],
                ),
            ))
            .child(fact(
                cx.text("calendar.insights.busiestDay"),
                day.map_or_else(|| "–".into(), |day| cx.clock().date_of(day).into()),
                busiest.map_or_else(
                    || cx.text("calendar.insights.noMeetings"),
                    |day| hours(day.meeting_minutes, cx),
                ),
            ))
            .children(target);
        let parts = &found.breakdown;
        let parts: [(&str, i64, Hsla); 5] = [
            ("oneOnOne", parts.one_on_one_minutes, paint.primary),
            ("groupMeetings", parts.group_meeting_minutes, paint.success),
            ("focusTime", parts.focus_time_minutes, paint.warning),
            ("soloTime", parts.solo_minutes, paint.outline),
            ("outOfOffice", parts.out_of_office_minutes, paint.error),
        ];
        let sum = parts.iter().map(|part| part.1).sum::<i64>().max(1);
        let bar = row()
            .id("breakdown")
            .role(Role::Image)
            .aria_label(cx.text("calendar.insights.breakdown"))
            .h(px(12.))
            .w_full()
            .rounded_full()
            .overflow_hidden()
            .bg(paint.surface_container_high)
            .children(parts.map(|(_, minutes, ink)| {
                div()
                    .h_full()
                    .bg(ink)
                    .w(relative(minutes as f32 / sum as f32))
            }));
        let legend = row()
            .flex_wrap()
            .gap(px(14.))
            .children(parts.map(|(id, minutes, ink)| {
                row()
                    .gap(px(6.))
                    .child(div().size(px(9.)).rounded_full().bg(ink))
                    .child(cx.text(&format!("calendar.insights.{id}")))
                    .child(quiet(hours(minutes, cx), cx))
            }));
        let people: Vec<_> = found
            .top_collaborators
            .iter()
            .map(|one| {
                let count = [("count", one.event_count.into())];
                let count = cx.text_with("calendar.insights.meetingCount", &count);
                row()
                    .gap(px(10.))
                    .py(px(4.))
                    .child(person(&one.id, one.name.clone(), None, 24., cx))
                    .child(div().flex_1().truncate().child(one.name.clone()))
                    .child(quiet(format!("{} · {count}", hours(one.minutes, cx)), cx))
            })
            .collect();
        let nobody = people.is_empty().then(|| {
            empty(
                "group",
                cx.text("calendar.insights.noCollaborators"),
                None::<SharedString>,
                cx,
            )
        });
        let head = |id: &str| div().font_weight(FontWeight::MEDIUM).child(cx.text(id));
        column()
            .relative()
            .gap(px(14.))
            .child(facts)
            .child(head("calendar.insights.breakdown"))
            .child(bar)
            .child(legend)
            .child(head("calendar.insights.topCollaborators"))
            .children(people)
            .children(nobody)
            .named("insights-found")
    }
}

/// With one decimal where there is one.
fn number(value: f64) -> String {
    let tenths = (value * 10.).round() / 10.;
    format!("{tenths}")
}
fn hours(minutes: i64, cx: &gpui::App) -> SharedString {
    let text = number(minutes as f64 / 60.);
    cx.text_with("calendar.hoursShort", &[("hours", text.as_str().into())])
}

impl Render for Insights {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = match &self.found {
            Loaded::Waiting => waiting_rows(4).into_any_element(),
            Loaded::Failed(error) => {
                failed(error, cx.listener(|this, _, _, cx| this.read(cx)), cx).into_any_element()
            }
            Loaded::Ready(found) => self.draw_found(found, cx).into_any_element(),
        };
        column()
            .max_h(window.viewport_size().height - px(260.))
            .gap(px(16.))
            .child(field(
                cx.text("calendar.insights.weeklyTarget"),
                div()
                    .relative()
                    .w(px(120.))
                    .child(Input::new(&self.target))
                    .named("insights-target"),
                cx,
            ))
            .child(body)
            .overflow_y_scrollbar()
    }
}
