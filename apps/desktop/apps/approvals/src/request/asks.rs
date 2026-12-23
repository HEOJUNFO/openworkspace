//! What is asked before a request goes on: a reason, a step to return to, another approver.

use super::{RequestView, sum_of};
use crate::{
    decide,
    model::{ApproverAdd, RequestDecide, RequestReturn, RequestWithdraw},
};
use gpui::{Context, Entity, IntoElement, Render, Window, div, prelude::*, px};
use gpui_component::input::{Input, InputState, Textarea, TextareaState};
use ows_api::approvals::{self as api, RequestRemind};
use ows_ui::{
    Calls, Named, Words,
    parts::{Ask, column, confirm, field, quiet, row, toast, toast_problem},
    pick::{People, choice_button},
};

impl RequestView {
    pub(super) fn ask_decision(
        &mut self,
        approve: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (Some(request), Some(step)) = (self.request.ready(), self.step()) else {
            return;
        };
        let sum = sum_of(request, cx)
            .map(|sum| format!(" \u{b7} {sum}"))
            .unwrap_or_default();
        let title = format!("{}{sum}", request.title);
        let who = request.requester_name.clone();
        let note = self.note.clone();
        decide::ask_with(
            approve,
            &title,
            &who,
            note,
            window,
            cx,
            move |this, note, window, cx| {
                this.busy = true;
                cx.notify();
                let input = api::RequestDecideInput {
                    id: this.id.clone(),
                    decision: if approve { "approved" } else { "declined" }.into(),
                    comment: Some(note).filter(|note| !note.is_empty()),
                    step_id: Some(step.clone()),
                };
                cx.call_in::<RequestDecide>(window, input, move |this, answer, window, cx| {
                    let done = if approve {
                        "approvals.notice.approved"
                    } else {
                        "approvals.notice.declined"
                    };
                    this.took(answer, done, true, window, cx);
                });
            },
        );
    }

    pub(super) fn ask_return(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(step) = self.step() else { return };
        let hint = cx.text("approvals.detail.returnPlaceholder");
        let words = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(3, 8)
                .placeholder(hint)
        });
        words.update(cx, |words, cx| words.focus(window, cx));
        let name = self
            .request
            .ready()
            .map(|request| request.requester_name.clone())
            .unwrap_or_default();
        let lead = cx.text_with("approvals.return.lead", &[("name", name.as_str().into())]);
        let (shown, view) = (words.clone(), cx.entity());
        Ask::new(
            cx.text("approvals.action.return"),
            cx.text("approvals.action.confirmReturn"),
        )
        .careful()
        .open(
            move |_, cx| {
                let field = field(
                    cx.text("approvals.detail.returnFeedback"),
                    div()
                        .relative()
                        .child(Textarea::new(&shown))
                        .named("return-words"),
                    cx,
                );
                column()
                    .gap(px(12.))
                    .child(quiet(lead.clone(), cx))
                    .child(field)
                    .into_any_element()
            },
            move |window, cx| {
                let said = words.read(cx).value().trim().to_owned();
                if said.is_empty() {
                    words.update(cx, |words, cx| words.focus(window, cx));
                    return false;
                }
                view.update(cx, |this, cx| {
                    this.busy = true;
                    let input = api::RequestReturnInput {
                        id: this.id.clone(),
                        comment: said,
                        step_id: Some(step.clone()),
                    };
                    cx.call_in::<RequestReturn>(window, input, |this, answer, window, cx| {
                        this.took(answer, "approvals.notice.returned", true, window, cx);
                    });
                });
                true
            },
            window,
            cx,
        );
    }

    pub(super) fn ask_approver(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let asker = cx.new(|cx| Approver::new(window, cx));
        let (shown, view) = (asker.clone(), cx.entity());
        Ask::new(
            cx.text("approvals.action.addApprover"),
            cx.text("approvals.action.addApprover"),
        )
        .careful()
        .open(
            move |_, _| shown.clone().into_any_element(),
            move |window, cx| {
                let asked = asker.read(cx);
                let Some(user) = asked.person.read(cx).ids().pop() else {
                    return false;
                };
                let input = api::ApproverAddInput {
                    user_id: user,
                    position: Some(
                        if asked.beside {
                            "current_step"
                        } else {
                            "after_current"
                        }
                        .into(),
                    ),
                    label: Some(asked.label.read(cx).value().trim().to_owned())
                        .filter(|label| !label.is_empty()),
                    ..Default::default()
                };
                view.update(cx, |this, cx| {
                    this.busy = true;
                    let input = api::ApproverAddInput {
                        id: this.id.clone(),
                        ..input
                    };
                    cx.call_in::<ApproverAdd>(window, input, |this, answer, window, cx| {
                        this.took(answer, "approvals.notice.approverAdded", false, window, cx);
                    });
                });
                true
            },
            window,
            cx,
        );
    }

    pub(super) fn ask_withdraw(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let view = cx.entity();
        confirm(
            cx.text("approvals.withdraw.title"),
            cx.text("approvals.withdraw.lead"),
            cx.text("approvals.action.withdraw"),
            true,
            move |window, cx| {
                view.update(cx, |this, cx| {
                    this.busy = true;
                    let input = api::RequestWithdrawInput {
                        id: this.id.clone(),
                        reason: None,
                    };
                    cx.call_in::<RequestWithdraw>(window, input, |this, answer, window, cx| {
                        this.took(answer, "approvals.notice.withdrawn", false, window, cx);
                    });
                });
            },
            window,
            cx,
        );
    }

    /// Reminds those who are asked now, after saying who that is.
    pub(super) fn ask_remind(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(request) = self.request.ready() else {
            return;
        };
        let active = request.steps.iter().find(|step| step.status == "active");
        let names = active.into_iter().flat_map(|step| {
            let waits = |user: &&crate::model::Assigned| {
                !step
                    .decisions
                    .iter()
                    .any(|given| given.user_id == user.user_id)
            };
            step.assigned_users
                .iter()
                .filter(waits)
                .map(|user| user.name.clone())
        });
        let names = names.collect::<Vec<_>>().join(", ");
        let lead = cx.text_with("approvals.remind.lead", &[("names", names.as_str().into())]);
        let view = cx.entity();
        Ask::new(
            cx.text("approvals.remind.title"),
            cx.text("approvals.action.remind"),
        )
        .careful()
        .width(440.)
        .open(
            move |_, _| div().child(lead.clone()).into_any_element(),
            move |window, cx| {
                view.update(cx, |this, cx| {
                    let input = api::RequestRemindInput {
                        id: this.id.clone(),
                        message: None,
                    };
                    cx.call_in::<RequestRemind>(window, input, |this, answer, window, cx| {
                        match answer {
                            Ok(answer) => {
                                let count = answer.reminded_user_ids.len();
                                toast(
                                    cx.text_with(
                                        "approvals.notice.reminded",
                                        &[("count", count.into())],
                                    ),
                                    window,
                                    cx,
                                );
                                this.read(cx);
                            }
                            Err(error) => toast_problem(&error, window, cx),
                        }
                    });
                });
                true
            },
            window,
            cx,
        );
    }
}

/// Who else is to approve, and where in the chain.
struct Approver {
    person: Entity<People>,
    label: Entity<InputState>,
    /// Whether they join the step that is open, instead of one after it.
    beside: bool,
}
impl Approver {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let hint = cx.text("approvals.detail.pickApproverPlaceholder");
        Self {
            person: cx.new(|cx| People::new(hint, window, cx).one().patient()),
            label: cx.new(|cx| InputState::new(window, cx)),
            beside: false,
        }
    }
}
impl Render for Approver {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        let places = vec![
            (false, cx.text("approvals.detail.positionAfter")),
            (true, cx.text("approvals.detail.positionCurrent")),
        ];
        let place = choice_button(
            "approver-place",
            &self.beside,
            places,
            move |beside, _, cx| {
                this.update(cx, |this, cx| {
                    this.beside = beside;
                    cx.notify();
                });
            },
        );
        let person = div()
            .relative()
            .child(self.person.clone())
            .named("approver");
        let label = div()
            .relative()
            .child(Input::new(&self.label))
            .named("step-label");
        column()
            .gap(px(12.))
            .child(field(cx.text("approvals.detail.pickApprover"), person, cx))
            .child(field(
                cx.text("approvals.detail.addPosition"),
                row().child(place),
                cx,
            ))
            .children(
                (!self.beside).then(|| field(cx.text("approvals.detail.stepLabel"), label, cx)),
            )
            .child(quiet(cx.text("approvals.approver.hears"), cx))
    }
}
