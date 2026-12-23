//! One approval of a file: its steps, what the approvers were given, and what the person can decide.

use super::*;

impl Review {
    pub(super) fn draw_approval(
        &self,
        known: &FileVersionsOutput,
        approval: &Approval,
        cx: &mut Context<Self>,
    ) -> Div {
        let paint = cx.paint();
        let (ground, ink) = match approval.status.as_str() {
            "approved" => (paint.success_container, paint.on_success_container),
            "declined" => (paint.error_container, paint.on_error_container),
            "pending" => (paint.warning_container, paint.on_warning_container),
            _ => (paint.surface_container_high, paint.on_surface),
        };
        let pending = approval.status == "pending";
        let asked_by = approval.requested_by_name.clone().unwrap_or_default();
        let category = approval
            .classification
            .as_ref()
            .and_then(|kind| kind.name.clone())
            .unwrap_or_else(|| cx.text("drive.approvals.unclassified").to_string());
        let mode = cx.text(&format!("drive.approvals.modeShort.{}", approval.mode));
        let mut lines: Vec<SharedString> = vec![cx.text_with(
            "drive.approvals.categoryLabel",
            &[("name", category.into())],
        )];
        if let (Some(due), true) = (approval.due_at, pending) {
            let date = cx.long(due as i64).to_string();
            lines.push(cx.text_with("drive.approvals.due", &[("date", date.into())]));
        }
        if approval.reset_count > 0 && pending {
            lines.push(cx.text_with(
                "drive.approvals.resetNotice",
                &[
                    ("count", approval.reset_count.into()),
                    ("version", approval.version_number.into()),
                ],
            ));
        }
        if approval.steps.len() > 1 {
            let done = approval
                .steps
                .iter()
                .filter(|step| step.decision == "approved")
                .count();
            lines.push(cx.text_with(
                "drive.approvals.stageCount",
                &[
                    ("done", done.into()),
                    ("total", approval.steps.len().into()),
                ],
            ));
        }
        let stamp = known
            .versions
            .iter()
            .flat_map(|version| &version.approvals)
            .find(|stamp| stamp.approval_id == approval.id)
            .map(|stamp| stamp_text(stamp, cx))
            .or_else(|| approval.approval_summary.clone().map(Into::into));
        let message = approval
            .message
            .clone()
            .filter(|message| !message.is_empty());
        card(cx)
            .p(px(12.))
            .gap(px(8.))
            .child(
                row()
                    .gap(px(8.))
                    .child(chip(
                        cx.text(&format!("drive.approvals.status.{}", approval.status)),
                        ground,
                        ink,
                    ))
                    .child(quiet(
                        format!("{} \u{b7} {mode}", tag(approval.version_number, cx)),
                        cx,
                    )),
            )
            .child(
                row()
                    .gap(px(6.))
                    .child(person(
                        &approval.requested_by,
                        asked_by.clone(),
                        None,
                        18.,
                        cx,
                    ))
                    .child(div().min_w_0().child(
                        cx.text_with("drive.approvals.requestedBy", &[("who", asked_by.into())]),
                    )),
            )
            .children(lines.into_iter().map(|line| hint(line, cx)))
            .children(message.map(|message| {
                // The page's plain words with marks: what it underlines has no mark here.
                markdown(
                    SharedString::from(format!("message {}", approval.id)),
                    message.replace("++", ""),
                    cx,
                )
            }))
            .children(self.draw_materials(known, approval, cx))
            .children(stamp.map(|text| draw_stamp(text, cx)))
            .children(
                approval
                    .steps
                    .iter()
                    .map(|step| draw_step(approval, step, cx)),
            )
            .when(approval.can_decide == Some(true), |card| {
                card.child(self.draw_decision(approval, cx))
            })
            .when(pending && approval.can_cancel == Some(true), |card| {
                let id = approval.id.clone();
                card.child(
                    row().child(
                        Button::new(SharedString::from(format!("cancel {id}")))
                            .ghost()
                            .small()
                            .label(cx.text("drive.approvals.cancelRequest"))
                            .disabled(self.busy)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.cancel(id.clone(), cx);
                            }))
                            .named("cancel-request"),
                    ),
                )
            })
    }

    /// The files and requests that were given with an approval. They open where they are.
    pub(super) fn draw_materials(
        &self,
        known: &FileVersionsOutput,
        approval: &Approval,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let Some(detail) = known
            .history
            .iter()
            .find(|event| {
                event.event_kind == "requested"
                    && event.approval_id.as_deref() == Some(&approval.id)
            })
            .and_then(|event| event.detail.as_ref())
        else {
            return vec![];
        };
        let files = texts_of(&detail["attachmentIds"]);
        let requests = texts_of(&detail["relatedRequestIds"]);
        let drive = self.drive.upgrade();
        let files = files.into_iter().map(|id| {
            let found = drive
                .as_ref()
                .and_then(|drive| drive.read(cx).get(&id).cloned());
            let name = found.map_or_else(|| cx.text("drive.file"), |file| file.name.into());
            (Route::of(["file", &id]), "attach_file", name, id)
        });
        let link = cx.text("drive.approvals.relatedRequest");
        let requests = requests
            .into_iter()
            .map(|id| (Route::of(["requests", &id]), "approval", link.clone(), id));
        files
            .chain(requests)
            .map(|(route, icon, name, id)| {
                row()
                    .child(
                        Button::new(SharedString::from(format!("material {id}")))
                            .ghost()
                            .small()
                            .icon(symbol(icon))
                            .label(name)
                            .on_click(move |_, window, cx| open(route.clone(), window, cx)),
                    )
                    .into_any_element()
            })
            .collect()
    }

    pub(super) fn draw_decision(&self, approval: &Approval, cx: &mut Context<Self>) -> Div {
        let button = |approved: bool, cx: &mut Context<Self>| {
            let (name, text) = if approved {
                ("approve", "drive.approvals.approve")
            } else {
                ("decline", "drive.approvals.decline")
            };
            let approval = approval.clone();
            Button::new(SharedString::from(format!("{name} {}", approval.id)))
                .small()
                .label(cx.text(text))
                .disabled(self.busy)
                .map(|button| {
                    if approved {
                        button.primary()
                    } else {
                        button.outline()
                    }
                })
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.ask_to_decide(&approval, approved, window, cx);
                }))
                .named(name)
        };
        column()
            .gap(px(8.))
            .children(self.comments.get(&approval.id).map(|input| {
                div()
                    .relative()
                    .child(Input::new(input).small())
                    .named("approval-comment")
            }))
            .child(
                row()
                    .gap(px(8.))
                    .child(button(true, cx))
                    .child(button(false, cx)),
            )
    }
}

fn draw_step(approval: &Approval, step: &Step, cx: &App) -> Div {
    let label = match step.target_kind.as_str() {
        "manager" => cx.text("drive.approvals.target.manager"),
        "department_head" => cx.text("drive.approvals.target.departmentHead"),
        _ => step.target_label.clone().unwrap_or_default().into(),
    };
    let people: Vec<(String, String)> = step
        .resolved_users
        .iter()
        .flatten()
        .map(|user| {
            (
                user.id.clone().unwrap_or_default(),
                user.name.clone().unwrap_or_default(),
            )
        })
        .collect();
    let paint = cx.paint();
    let ink = match step.decision.as_str() {
        "approved" => paint.success,
        "declined" => paint.error,
        _ => paint.on_surface_variant,
    };
    let order = (approval.mode == "sequential").then(|| format!("{}.", step.step_order + 1));
    let by_several = step.require_all && step.resolved_user_ids.len() > 1;
    let votes = step.member_decisions.iter().flatten();
    let approved = votes
        .clone()
        .filter(|vote| vote.decision.as_deref() == Some("approved"))
        .count();
    column()
        .gap(px(4.))
        .child(
            row()
                .gap(px(6.))
                .children(order.map(|order| quiet(order, cx)))
                .child(
                    row()
                        .flex_1()
                        .min_w_0()
                        .flex_wrap()
                        .gap(px(6.))
                        .when(step.target_kind != "user" || people.is_empty(), |row| {
                            row.child(div().child(label))
                        })
                        .children(people.into_iter().map(|(id, name)| {
                            row()
                                .gap(px(4.))
                                .child(person(&id, name.clone(), None, 18., cx))
                                .child(name)
                        })),
                )
                .child(
                    div()
                        .flex_none()
                        .text_color(ink)
                        .child(cx.text(&format!("drive.approvals.step.{}", step.decision))),
                ),
        )
        .when(by_several, |part| {
            part.child(hint(
                cx.text_with(
                    "drive.approvals.groupProgress",
                    &[
                        ("approved", approved.into()),
                        ("total", step.resolved_user_ids.len().into()),
                    ],
                ),
                cx,
            ))
        })
        .children(votes.filter(|_| step.require_all).map(|vote| {
            let decision = vote.decision.as_deref().unwrap_or("pending");
            let mut text = format!(
                "{} \u{b7} {}",
                vote.name.clone().unwrap_or_default(),
                cx.text(&format!("drive.approvals.step.{decision}"))
            );
            if let Some(comment) = vote.comment.as_ref().filter(|text| !text.is_empty()) {
                text = format!("{text} \u{b7} {comment}");
            }
            hint(text, cx)
        }))
        .children(
            step.decided_by_name
                .clone()
                .filter(|_| !step.require_all && step.target_kind != "user")
                .map(|who| {
                    hint(
                        cx.text_with("drive.approvals.decidedBy", &[("who", who.into())]),
                        cx,
                    )
                }),
        )
        .children(
            step.comment
                .clone()
                .filter(|comment| !step.require_all && !comment.is_empty())
                .map(|comment| hint(format!("\u{201c}{comment}\u{201d}"), cx)),
        )
}

fn texts_of(value: &Value) -> Vec<String> {
    let all = value.as_array().into_iter().flatten();
    all.filter_map(|id| id.as_str().map(str::to_owned))
        .collect()
}
