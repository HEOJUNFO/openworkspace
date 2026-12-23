//! The way a request will take, as the server works it out while the form is filled in.

use crate::{
    chain::{behalf_of, someone},
    model::{Approver, Preview, PreviewStep},
};
use gpui::{App, Div, FontWeight, div, prelude::*, px};
use ows_ui::{
    Named, Paints, Words,
    money::money,
    parts::{chip, column, quiet, row, symbol},
};

pub fn draw(preview: &Preview, cx: &App) -> Div {
    let paint = cx.paint();
    let sum = preview.amount.map(|sum| {
        let sum = money(sum, preview.currency.as_deref(), cx);
        quiet(
            cx.text_with(
                "approvals.preview.total",
                &[("amount", sum.as_ref().into())],
            ),
            cx,
        )
    });
    // What is wrong with a field stands under the field.
    let known = |message: &String| {
        preview
            .field_errors
            .iter()
            .any(|error| error.message == *message)
    };
    let errors = preview
        .blocking_errors
        .iter()
        .filter(|message| !known(message))
        .map(|message| {
            row()
                .items_start()
                .gap(px(6.))
                .text_color(paint.error)
                .child(symbol("warning").size(px(16.)))
                .child(div().flex_1().min_w_0().child(message.clone()))
        });
    let incomplete = (!preview.field_errors.is_empty())
        .then(|| quiet(cx.text("approvals.preview.incomplete"), cx));
    let copied = (!preview.copy_to.is_empty()).then(|| {
        let people = preview
            .copy_to
            .iter()
            .map(|one| someone(&one.user_id, &one.name, None, cx));
        column()
            .gap(px(6.))
            .child(quiet(cx.text("approvals.preview.copyToList"), cx))
            .child(row().flex_wrap().gap(px(6.)).children(people))
    });
    column()
        .gap(px(12.))
        .children(sum)
        .children(incomplete)
        .children(errors)
        .children(
            preview
                .warnings
                .iter()
                .map(|words| quiet(words.clone(), cx)),
        )
        .children(preview.steps.iter().map(|step| draw_step(step, cx)))
        .children(copied)
}

fn draw_step(step: &PreviewStep, cx: &App) -> Div {
    let paint = cx.paint();
    let mode = (step.approvers.len() > 1).then(|| {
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
    let people = step.approvers.iter().map(|one| draw_approver(one, cx));
    let skipped = step.skipped_reason.clone().map(|why| quiet(why, cx));
    let passes = step
        .auto_pass_candidate
        .then(|| quiet(cx.text("approvals.preview.autoPassHint"), cx));
    column()
        .gap(px(6.))
        .p(px(10.))
        .rounded(px(8.))
        .bg(paint.surface)
        .border_1()
        .border_color(paint.outline_variant)
        .child(
            row()
                .flex_wrap()
                .gap(px(8.))
                .child(div().font_weight(FontWeight::MEDIUM).child(format!(
                    "{}. {}",
                    step.step_order + 1,
                    step.label
                )))
                .children(mode),
        )
        .map(|card| match skipped {
            Some(why) => card.child(why),
            None => card.child(row().flex_wrap().gap(px(6.)).children(people)),
        })
        .children(passes)
        .relative()
        .named(format!("preview {}", step.label))
}

fn draw_approver(one: &Approver, cx: &App) -> Div {
    let limit = one
        .approval_limit
        .as_ref()
        .map(|limit| money(limit.amount, Some(&limit.currency), cx).to_string());
    let behalf = one
        .delegated_from_name
        .as_ref()
        .map(|name| behalf_of(name, cx).to_string());
    let words: Vec<_> = one
        .role_name
        .clone()
        .into_iter()
        .chain(limit)
        .chain(behalf)
        .collect();
    someone(
        &one.user_id,
        &one.name,
        (!words.is_empty()).then(|| words.join(" \u{b7} ")),
        cx,
    )
}
