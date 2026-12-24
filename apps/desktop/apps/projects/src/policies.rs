//! My policies: the rules in force for the person, today or on another day, with the file each was locked in.

use gpui::{
    AnyElement, App, AppContext, Context, Entity, FontWeight, IntoElement, Render, SharedString,
    Subscription, Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
    date_picker::{DatePicker, DatePickerEvent, DatePickerState},
    input::{Input, InputEvent, InputState},
    scroll::ScrollableElement,
};
use ows_api::projects::{self as api, PolicyAnswerForDateOutput, policy_get::Policy};
use ows_ui::{
    Calls, Loaded, Named, Paints, Route, When, Words, open,
    parts::{
        Pressed, card, chip, column, empty, failed, heading, main_head, quiet, row, symbol,
        toast_problem, waiting_rows,
    },
};
use serde_json::json;

use crate::bits::plain_chip;

pub struct Policies {
    wanted: Option<String>,
    policies: Loaded<Vec<Policy>>,
    day: Entity<DatePickerState>,
    date: Option<String>,
    question: Entity<InputState>,
    answer: Option<PolicyAnswerForDateOutput>,
    asking: bool,
    turn: usize,
    _heard: [Subscription; 3],
}
impl Policies {
    pub fn new(wanted: Option<String>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let day = cx.new(|cx| DatePickerState::new(window, cx));
        let hint = cx.text("projects.policies.askPlaceholder");
        let question = cx.new(|cx| InputState::new(window, cx).placeholder(hint));
        let heard = [
            cx.subscribe(&day, |this, _, event, cx| {
                let DatePickerEvent::Change(date) = event;
                this.date = date.start().map(|date| date.date().to_string());
                this.answer = None;
                this.read(cx);
            }),
            cx.subscribe_in(&question, window, |this, _, event, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.ask(window, cx);
                }
            }),
            cx.follow(&["projects."], |this, cx| this.read(cx)),
        ];
        let mut policies = Self {
            wanted,
            policies: Loaded::Waiting,
            day,
            date: None,
            question,
            answer: None,
            asking: false,
            turn: 0,
            _heard: heard,
        };
        policies.read(cx);
        policies
    }
    pub fn want(&mut self, id: &str, cx: &mut Context<Self>) {
        self.wanted = Some(id.to_owned());
        cx.notify();
    }
    fn read(&mut self, cx: &mut Context<Self>) {
        self.turn += 1;
        let (turn, date) = (self.turn, self.date.clone());
        let name = format!("policies {}", date.as_deref().unwrap_or("today"));
        let input = api::PolicyMineInput {
            as_of: date.map(|date| json!(date)),
            query: None,
        };
        cx.read::<api::PolicyMine>(&name, input, move |this, answer, cx| {
            if this.turn == turn {
                this.policies.take(answer.map(|answer| answer.policies));
                cx.notify();
            }
        });
        cx.notify();
    }
    fn ask(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let question = self.question.read(cx).value().trim().to_owned();
        if question.is_empty() || self.asking {
            return;
        }
        self.asking = true;
        let input = api::PolicyAnswerForDateInput {
            question,
            as_of: self.date.clone().map(|date| json!(date)),
            ..Default::default()
        };
        cx.call_in::<api::PolicyAnswerForDate>(window, input, |this, answer, window, cx| {
            this.asking = false;
            match answer {
                Ok(answer) => this.answer = Some(answer),
                Err(error) => toast_problem(&error, window, cx),
            }
            cx.notify();
        });
        cx.notify();
    }
    fn choose(&mut self, policy: &Policy, cx: &mut Context<Self>) {
        self.wanted = Some(policy.id.clone());
        cx.notify();
        if policy.updated_since_last_opened != Some(true) {
            return;
        }
        let input = api::PolicyMarkOpenedInput {
            policy_id: policy.id.clone(),
        };
        // Reading a policy does not depend on whether this is noted.
        cx.call::<api::PolicyMarkOpened>(input, |this, answer, cx| {
            if let (Ok(answer), Loaded::Ready(all)) = (answer, &mut this.policies) {
                let known = all.iter_mut().find(|one| one.id == answer.policy.id);
                if let Some(known) = known {
                    *known = answer.policy;
                }
            }
            cx.notify();
        });
    }
    /// A day of the calendar, which has no zone.
    fn date(text: Option<&str>, cx: &App) -> SharedString {
        let date = text.and_then(|text| text.get(..10)?.parse().ok());
        date.map_or("\u{2014}".into(), |date| cx.clock().date_of(date).into())
    }

    fn draw_answer(&self, cx: &App) -> Option<impl IntoElement + use<>> {
        let answer = self.answer.as_ref()?;
        let from = answer.citations.first().map(|from| {
            plain_chip(
                cx.text_with(
                    "projects.policies.versionEffectiveChip",
                    &[
                        ("title", from.title.clone().into()),
                        ("version", from.version_number.into()),
                        ("date", Self::date(Some(&from.effective_from), cx).into()),
                    ],
                ),
                cx,
            )
        });
        Some(
            card(cx)
                .relative()
                .p(px(14.))
                .gap(px(8.))
                .child(
                    row()
                        .flex_wrap()
                        .gap(px(8.))
                        .child(symbol("verified_user").size(px(18.)))
                        .child(
                            div()
                                .font_weight(FontWeight::BOLD)
                                .child(cx.text("projects.policies.answerHeading")),
                        )
                        .children(from),
                )
                .child(div().child(answer.answer.clone()))
                .named("answer"),
        )
    }
    fn draw_line(&self, policy: &Policy, on: bool, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let scope = if policy.department_ids.is_empty() {
            "projects.policies.scopeOrgWide"
        } else {
            "projects.policies.scopeDepartment"
        };
        let date = Self::date(policy.effective_from.as_deref(), cx);
        let under = cx.text_with(
            "projects.policies.effectiveFromLabel",
            &[("date", date.into())],
        );
        let version = cx.text_with(
            "projects.policies.versionBadge",
            &[("version", policy.version_number.into())],
        );
        let updated = (policy.updated_since_last_opened == Some(true)).then(|| {
            let words = cx.text("projects.policies.updatedPill");
            chip(words, paint.primary, paint.on_primary)
        });
        let chosen = policy.clone();
        column()
            .id(SharedString::from(policy.id.clone()))
            .relative()
            .gap(px(4.))
            .p(px(12.))
            .rounded(px(10.))
            .pressed(paint.focus_ring)
            .when(on, |line| {
                line.bg(paint.primary_container)
                    .text_color(paint.on_primary_container)
            })
            .when(!on, |line| line.hover(|line| line.bg(paint.surface_hover)))
            .on_click(cx.listener(move |this, _, _, cx| this.choose(&chosen, cx)))
            .child(
                row()
                    .gap(px(6.))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .font_weight(FontWeight::MEDIUM)
                            .child(policy.title.clone()),
                    )
                    .child(plain_chip(version, cx))
                    .children(updated),
            )
            .child(
                div()
                    .text_size(px(13.))
                    .line_clamp(2)
                    .text_ellipsis()
                    .child(policy.summary.clone()),
            )
            .child(
                row()
                    .gap(px(8.))
                    .text_size(px(12.))
                    .child(symbol("lock").size(px(13.)))
                    .child(under)
                    .child("\u{b7}")
                    .child(cx.text(scope)),
            )
            .named(format!("policy {}", policy.title))
            .into_any_element()
    }
    fn draw_policy(&self, policy: &Policy, cx: &App) -> AnyElement {
        let paint = cx.paint();
        let head = cx.text_with(
            "projects.policies.versionEffectiveChip",
            &[
                ("title", policy.category.clone().into()),
                ("version", policy.version_number.into()),
                (
                    "date",
                    Self::date(policy.effective_from.as_deref(), cx).into(),
                ),
            ],
        );
        let file = policy.drive_file_id.clone().map(|id| {
            let version = policy.pinned_file_version.as_ref();
            let version = version
                .map(|version| format!(" (v{version})"))
                .unwrap_or_default();
            Button::new("open-policy-file")
                .small()
                .icon(symbol("description").size(px(16.)))
                .label(format!(
                    "{}{version}",
                    cx.text("projects.policies.openLockedFile")
                ))
                .on_click(move |_, window, cx| open(Route::of(["file", id.as_str()]), window, cx))
                .named("open-policy-file")
        });
        let limits = policy
            .policy_limits
            .as_object()
            .filter(|limits| !limits.is_empty());
        let limits = limits.map(|limits| {
            let lines = limits.iter().map(|(name, value)| {
                let value = value
                    .as_str()
                    .map_or_else(|| value.to_string(), str::to_owned);
                row()
                    .gap(px(12.))
                    .py(px(6.))
                    .border_t_1()
                    .border_color(paint.outline_variant)
                    .child(quiet(name.replace(['_', '-'], " "), cx).w(px(200.)))
                    .child(div().flex_1().child(value))
            });
            column()
                .gap(px(6.))
                .child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .child(cx.text("projects.policies.limitsHeading")),
                )
                .children(lines.collect::<Vec<_>>())
        });
        column()
            .relative()
            .gap(px(16.))
            .child(
                row()
                    .items_start()
                    .gap(px(12.))
                    .child(
                        column()
                            .flex_1()
                            .min_w_0()
                            .gap(px(4.))
                            .child(heading(policy.title.clone()))
                            .child(quiet(head, cx)),
                    )
                    .children(file),
            )
            .child(div().line_height(px(24.)).child(policy.rules_text.clone()))
            .children(limits)
            .named("policy")
            .into_any_element()
    }
}
impl Render for Policies {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let ask = Button::new("ask-policy")
            .primary()
            .small()
            .label(cx.text("projects.policies.checkButton"))
            .loading(self.asking)
            .disabled(self.asking)
            .on_click(cx.listener(|this, _, window, cx| this.ask(window, cx)))
            .named("ask-policy");
        let bar = row()
            .flex_wrap()
            .gap(px(10.))
            .child(quiet(cx.text("projects.policies.checkAsOfLabel"), cx))
            .child(
                div()
                    .relative()
                    .w(px(170.))
                    .child(DatePicker::new(&self.day).small().cleanable(true))
                    .named("policy-day"),
            )
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_w(px(220.))
                    .child(Input::new(&self.question).small())
                    .named("policy-question"),
            )
            .child(ask);
        let body = match &self.policies {
            Loaded::Waiting => waiting_rows(6).into_any_element(),
            Loaded::Failed(error) => {
                failed(error, cx.listener(|this, _, _, cx| this.read(cx)), cx).into_any_element()
            }
            Loaded::Ready(all) if all.is_empty() => {
                empty("policy", cx.text("projects.policies.empty"), None, cx).into_any_element()
            }
            Loaded::Ready(all) => {
                let shown = all.iter().find(|one| Some(&one.id) == self.wanted.as_ref());
                let shown = shown.unwrap_or(&all[0]).clone();
                let lines = all.clone();
                let lines = lines
                    .iter()
                    .map(|one| self.draw_line(one, one.id == shown.id, cx));
                let lines = lines.collect::<Vec<_>>();
                row()
                    .items_start()
                    .size_full()
                    .child(
                        column()
                            .w(px(340.))
                            .h_full()
                            .flex_none()
                            .gap(px(4.))
                            .p(px(10.))
                            .border_r_1()
                            .border_color(paint.outline_variant)
                            .overflow_y_scrollbar()
                            .children(lines),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .overflow_y_scrollbar()
                            .child(div().p(px(24.)).child(self.draw_policy(&shown, cx))),
                    )
                    .into_any_element()
            }
        };
        column()
            .size_full()
            .child(main_head(cx).child(heading(cx.text("projects.policies.heading"))))
            .child(
                column()
                    .gap(px(12.))
                    .p(px(16.))
                    .border_b_1()
                    .border_color(paint.outline_variant)
                    .child(quiet(cx.text("projects.policies.subtitle"), cx))
                    .child(bar)
                    .children(self.draw_answer(cx)),
            )
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(body)
                    .named("policies"),
            )
    }
}
