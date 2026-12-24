//! The rules by which the person's own agent plans and confirms their to-dos. Every rule starts off, and an
//! administrator can rule one out. The page's are `PersonalTaskRules` of `modules/calendar/client`.

use gpui::{
    Context, IntoElement, Render, Role, SharedString, Subscription, Window, div, prelude::*, px,
};
use ows_api::todos::{
    RulesConfigure, RulesConfigureInput, RulesSettings, RulesSettingsInput, RulesSettingsOutput,
};
use ows_ui::{
    Calls, Named, Paints, Words,
    parts::{column, row, symbol},
};

/// Plans what is due this week in the working hours.
pub const PLAN: &str = "weeklyPlan";
/// Confirms what a meeting the person organized gave them to do.
pub const MEETING: &str = "organizedMeeting";

/// The person's choices, at the foot of the lists. Who has none, such as a guest, sees nothing of them.
pub struct Rules {
    kept: Option<RulesSettingsOutput>,
    shown: bool,
    busy: bool,
    problem: Option<SharedString>,
    _heard: Subscription,
}

impl Rules {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let _heard = cx.follow(&["todos.rules."], Self::read);
        let mut this = Self {
            kept: None,
            shown: false,
            busy: false,
            problem: None,
            _heard,
        };
        this.read(cx);
        this
    }

    fn read(&mut self, cx: &mut Context<Self>) {
        cx.read::<RulesSettings>("", RulesSettingsInput {}, |this, answer, _| {
            if let Ok(kept) = answer {
                this.kept = Some(kept);
            }
        });
    }

    fn turn(&mut self, rule: &'static str, cx: &mut Context<Self>) {
        let Some(kept) = self.kept.as_ref().filter(|_| !self.busy) else {
            return;
        };
        let mut enabled = kept.enabled.clone();
        if enabled.iter().any(|one| one == rule) {
            enabled.retain(|one| one != rule);
        } else {
            enabled.push(rule.to_owned());
        }
        let input = RulesConfigureInput {
            enabled,
            expected_version: kept.version,
        };
        (self.busy, self.problem) = (true, None);
        cx.call::<RulesConfigure>(input, |this, answer, cx| {
            this.busy = false;
            match answer {
                Ok(kept) => {
                    this.kept = Some(RulesSettingsOutput {
                        enabled: kept.enabled,
                        allowed: kept.allowed,
                        version: kept.version,
                    });
                }
                Err(error) => {
                    this.problem = Some(cx.problem(&error));
                    this.read(cx);
                }
            }
            cx.notify();
        });
        cx.notify();
    }

    fn draw_rule(&self, rule: &'static str, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let paint = cx.paint();
        let holds = |list: &[String]| list.iter().any(|one| one == rule);
        let kept = self.kept.as_ref();
        let on = kept.is_some_and(|kept| holds(&kept.enabled));
        let allowed = kept.is_some_and(|kept| holds(&kept.allowed));
        // One that was ruled out after the person chose it can still be given up.
        let may = !self.busy && (allowed || on);
        let label = cx.text(&format!("todos.rule.{rule}"));
        let ink = paint.on_chrome_container;
        // The rule fades where it cannot be chosen, and not the reason why.
        let shade = if may { 1. } else { 0.6 };
        row()
            .id(rule)
            .role(Role::CheckBox)
            .aria_label(label.clone())
            .aria_toggled(on.into())
            .relative()
            .items_start()
            .gap(px(8.))
            .mx(px(8.))
            .px(px(8.))
            .py(px(6.))
            .rounded(px(6.))
            .text_size(px(13.))
            .line_height(px(18.))
            .child(
                row()
                    .justify_center()
                    .flex_none()
                    .mt(px(1.))
                    .size(px(16.))
                    .rounded(px(4.))
                    .border_2()
                    .border_color(ink)
                    .opacity(shade)
                    .when(on, |tick| {
                        let mark = symbol("check").size(px(13.));
                        tick.bg(ink).child(mark.text_color(paint.chrome_container))
                    }),
            )
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .child(div().opacity(shade).child(label))
                    .children(
                        (!allowed)
                            .then(|| div().text_size(px(12.)).child(cx.text("todos.ruleLimited"))),
                    ),
            )
            .when(may, |line| {
                line.cursor_pointer()
                    .hover(|line| line.bg(paint.chrome_hover))
                    .on_click(cx.listener(move |this, _, _, cx| this.turn(rule, cx)))
            })
            .named(format!("rule {rule} {}", if on { "on" } else { "off" }))
    }
}

impl Render for Rules {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let arrow = if self.shown {
            "keyboard_arrow_down"
        } else {
            "chevron_right"
        };
        column()
            .when(self.kept.is_some(), |part| {
                part.pt(px(12.)).child(
                    row()
                        .id("rules")
                        .role(Role::Button)
                        .aria_expanded(self.shown)
                        .relative()
                        .gap(px(4.))
                        .mx(px(8.))
                        .px(px(4.))
                        .py(px(4.))
                        .rounded(px(6.))
                        .cursor_pointer()
                        .text_size(px(12.))
                        .hover(|head| head.bg(paint.chrome_hover))
                        .child(symbol(arrow).size(px(16.)))
                        .child(cx.text("todos.rules"))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.shown = !this.shown;
                            cx.notify();
                        }))
                        .named("rules"),
                )
            })
            .when(self.shown && self.kept.is_some(), |part| {
                part.child(self.draw_rule(PLAN, cx))
                    .child(self.draw_rule(MEETING, cx))
                    .children(self.problem.clone().map(|problem| {
                        div()
                            .relative()
                            .px(px(16.))
                            .py(px(4.))
                            .text_size(px(12.))
                            .child(problem)
                            .named("rules-problem")
                    }))
            })
    }
}
