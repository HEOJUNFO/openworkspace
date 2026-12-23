//! The way of a request: its steps, who is asked in each, what they decided, and what is still to come.

use crate::{
    inbox::{stages, state_colors},
    model::{Assigned, Comment, Decision, Progress, Request, Step},
};
use gpui::{App, Div, FontWeight, SharedString, div, prelude::*, px};
use ows_ui::{
    Named, Paints, When, Words,
    parts::{chip, column, quiet, row, symbol},
    people::person,
};

pub fn draw(request: &Request, cx: &App) -> Div {
    let steps = request.steps.iter().enumerate();
    let last = request.steps.len().saturating_sub(1);
    let steps = steps.map(|(at, step)| draw_step(step, at == last, cx));
    column()
        .children(progress(request).map(|progress| div().pb(px(12.)).child(stages(&progress, cx))))
        .children(steps)
}

/// Where a pending request stands. What came before it was last returned counts no more.
fn progress(request: &Request) -> Option<Progress> {
    let active = request.steps.iter().find(|step| step.status == "active")?;
    let returned = request
        .steps
        .iter()
        .filter(|step| step.status == "returned")
        .map(|step| step.step_order)
        .max();
    let now = request
        .steps
        .iter()
        .filter(|step| step.step_order > returned.unwrap_or(-1) && step.status != "skipped");
    let now: Vec<_> = now.collect();
    let current = now.iter().position(|step| step.id == active.id)?;
    let approved = active
        .decisions
        .iter()
        .filter(|one| one.decision == "approved")
        .count();
    Some(Progress {
        current: current as i64 + 1,
        total: now.len() as i64,
        approved: approved as i64,
        required: if active.mode == "all" {
            active.assigned_users.len() as i64
        } else {
            1
        },
    })
}

fn draw_step(step: &Step, last: bool, cx: &App) -> Div {
    let paint = cx.paint();
    let (ground, ink) = state_colors(&step.status, &paint);
    let icon = match step.status.as_str() {
        "approved" | "auto_passed" => "check",
        "declined" => "close",
        "returned" => "undo",
        "active" => "schedule",
        _ => "radio_button_unchecked",
    };
    let several = step.assigned_users.len() > 1;
    let mode = several.then(|| {
        let word = if step.mode == "all" {
            "approvals.mode.all"
        } else {
            "approvals.mode.any_one"
        };
        chip(
            cx.text(word),
            paint.surface_container_high,
            paint.on_surface_variant,
        )
    });
    let waits = |one: &&Assigned| {
        !step
            .decisions
            .iter()
            .any(|given| given.user_id == one.user_id)
    };
    let waiting = step
        .assigned_users
        .iter()
        .filter(waits)
        .map(|one| draw_assigned(one, cx));
    let due = step.due_at.filter(|_| step.status == "active").map(|due| {
        let date = cx.clock().long(due);
        quiet(
            cx.text_with("approvals.detail.dueAt", &[("date", date.as_str().into())]),
            cx,
        )
    });
    let notes = (!step.notes.is_empty()).then(|| quiet(step.notes.join(" \u{b7} "), cx));
    row()
        .items_start()
        .gap(px(12.))
        .child(
            column()
                .flex_none()
                .self_stretch()
                .items_center()
                .child(
                    row()
                        .justify_center()
                        .size(px(26.))
                        .rounded_full()
                        .bg(ground)
                        .text_color(ink)
                        .child(symbol(icon).size(px(16.))),
                )
                .when(!last, |rail| {
                    rail.child(
                        div()
                            .w(px(2.))
                            .flex_1()
                            .min_h(px(12.))
                            .bg(paint.outline_variant),
                    )
                }),
        )
        .child(
            column()
                .flex_1()
                .min_w_0()
                .gap(px(6.))
                .pb(px(16.))
                .child(
                    row()
                        .flex_wrap()
                        .gap(px(8.))
                        .min_h(px(26.))
                        .child(
                            div()
                                .font_weight(FontWeight::MEDIUM)
                                .child(step.label.clone()),
                        )
                        .child(quiet(
                            cx.text(&format!("approvals.stepStatus.{}", step.status)),
                            cx,
                        ))
                        .children(mode),
                )
                .children(due)
                .children(step.decisions.iter().map(|given| draw_decision(given, cx)))
                .child(row().flex_wrap().gap(px(6.)).children(waiting))
                .children(notes)
                .relative()
                .named(format!("step {}", step.label)),
        )
}

/// Someone on a line: their face, their name, and what they are here for.
pub fn someone(id: &str, name: &str, words: Option<String>, cx: &App) -> Div {
    let paint = cx.paint();
    row()
        .flex_none()
        .max_w_full()
        .gap(px(6.))
        .h(px(28.))
        .pl(px(3.))
        .pr(px(10.))
        .rounded_full()
        .bg(paint.surface_container)
        .text_size(px(13.))
        .child(person(id, name.to_owned(), None, 22., cx))
        .child(div().min_w_0().truncate().child(name.to_owned()))
        .children(words.map(|words| quiet(words, cx).min_w_0().truncate()))
}

fn draw_assigned(one: &Assigned, cx: &App) -> Div {
    let role = one.role_name.clone();
    let behalf = one
        .on_behalf_of_name
        .as_ref()
        .map(|name| behalf_of(name, cx).to_string());
    let words: Vec<_> = role.into_iter().chain(behalf).collect();
    someone(
        &one.user_id,
        &one.name,
        (!words.is_empty()).then(|| words.join(" \u{b7} ")),
        cx,
    )
}
pub fn behalf_of(name: &str, cx: &App) -> SharedString {
    cx.text_with("approvals.onBehalfOf", &[("name", name.into())])
}

fn draw_decision(given: &Decision, cx: &App) -> Div {
    let paint = cx.paint();
    let name = given
        .user_name
        .clone()
        .unwrap_or_else(|| given.user_id.clone());
    let (ground, ink) = state_colors(&given.decision, &paint);
    let agent = given.decided_by_agent.as_ref().map(|agent| {
        let words = cx.text_with(
            "approvals.detail.decidedByAgent",
            &[("name", (&agent.name).into())],
        );
        chip(
            words,
            paint.surface_container_high,
            paint.on_surface_variant,
        )
    });
    column()
        .gap(px(4.))
        .p(px(10.))
        .rounded(px(8.))
        .bg(paint.surface_container)
        .child(
            row()
                .flex_wrap()
                .gap(px(8.))
                .child(person(&given.user_id, name.clone(), None, 22., cx))
                .child(div().font_weight(FontWeight::MEDIUM).child(name))
                .children(
                    given
                        .on_behalf_of_name
                        .as_ref()
                        .map(|name| quiet(behalf_of(name, cx), cx)),
                )
                .child(chip(
                    cx.text(&format!("approvals.status.{}", given.decision)),
                    ground,
                    ink,
                ))
                .children(agent)
                .child(quiet(cx.clock().long(given.decided_at), cx)),
        )
        .children(
            given
                .comment
                .as_ref()
                .map(|words| div().child(words.clone())),
        )
}

pub fn draw_comment(comment: &Comment, cx: &App) -> Div {
    let paint = cx.paint();
    let system = comment.kind == "system" || comment.author_id.is_empty();
    let face = if system {
        row()
            .justify_center()
            .flex_none()
            .size(px(28.))
            .rounded_full()
            .bg(paint.surface_container_high)
            .child(symbol("info").size(px(16.)))
            .into_any_element()
    } else {
        person(
            &comment.author_id,
            comment.author_name.clone(),
            None,
            28.,
            cx,
        )
        .into_any_element()
    };
    // What a model wrote begins with the workspace's mark for it.
    let model = comment.body.trim_start().starts_with("[AI");
    row()
        .items_start()
        .gap(px(10.))
        .child(face)
        .child(
            column()
                .flex_1()
                .min_w_0()
                .gap(px(2.))
                .child(
                    row()
                        .flex_wrap()
                        .gap(px(8.))
                        .child(
                            div()
                                .font_weight(FontWeight::MEDIUM)
                                .child(comment.author_name.clone()),
                        )
                        .children(model.then(|| {
                            chip(
                                cx.text("approvals.aiDisclosure.badge"),
                                paint.surface_container_high,
                                paint.on_surface_variant,
                            )
                        }))
                        .child(quiet(cx.clock().long(comment.created_at), cx)),
                )
                .child(div().child(comment.body.clone())),
        )
        .relative()
        .named(format!("comment {}", comment.body))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn step(id: &str, order: i64, status: &str) -> Step {
        Step {
            id: id.into(),
            step_order: order,
            status: status.into(),
            ..Default::default()
        }
    }

    #[test]
    fn a_returned_request_counts_from_its_new_start() {
        let mut request = Request {
            steps: vec![
                step("a", 0, "returned"),
                step("b", 1, "approved"),
                step("c", 2, "skipped"),
                step("d", 3, "active"),
                step("e", 4, "waiting"),
            ],
            ..Default::default()
        };
        request.steps[3].mode = "all".into();
        request.steps[3].assigned_users = vec![Assigned::default(), Assigned::default()];
        let progress = progress(&request).unwrap();
        assert_eq!((progress.current, progress.total), (2, 3));
        assert_eq!((progress.approved, progress.required), (0, 2));
    }
}
