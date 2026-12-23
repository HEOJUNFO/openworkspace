//! What became of a sent message, for each of its recipients.

use crate::known::Delivered;
use gpui::{App, Div, FontWeight, div, prelude::*, px};
use ows_api::mail::DeliveryGetOutput;
use ows_ui::{
    Named, Paints, When, Words,
    parts::{chip, column, quiet, row},
};

pub fn draw(answer: &DeliveryGetOutput, cx: &App) -> Div {
    let paint = cx.paint();
    if !answer.available {
        let reason = answer.reason.clone().unwrap_or_default();
        return column()
            .child(quiet(cx.text("mail.web.deliveryUnavailable"), cx))
            .child(quiet(reason, cx))
            .named("no-delivery");
    }
    let lines = answer.recipients.iter().map(|one| {
        let (ground, ink) = match one.status.as_str() {
            "delivered" | "accepted" => (paint.success_container, paint.on_success_container),
            "bounced" => (paint.error_container, paint.on_error_container),
            "retrying" => (paint.warning_container, paint.on_warning_container),
            _ => (paint.surface_container_high, paint.on_surface),
        };
        let known = [
            "queued",
            "retrying",
            "delivered",
            "accepted",
            "bounced",
            "unavailable",
        ];
        let status = match known.iter().find(|known| **known == one.status) {
            Some(known) => cx.text(&format!("mail.delivery.{known}")),
            None => one.status.clone().into(),
        };
        column()
            .gap(px(2.))
            .child(
                row()
                    .flex_wrap()
                    .gap(px(8.))
                    .child(div().min_w_0().truncate().child(one.recipient.clone()))
                    .child(chip(status, ground, ink))
                    .child(quiet(detail(one, cx), cx)),
            )
            .children(one.reason.clone().map(|reason| {
                div()
                    .text_size(px(12.))
                    .text_color(paint.error)
                    .child(reason)
            }))
            .named(format!("delivery {} {}", one.recipient, one.status))
    });
    column()
        .gap(px(6.))
        .pt(px(12.))
        .mt(px(12.))
        .border_t_1()
        .border_color(paint.outline_variant)
        .child(
            div()
                .text_size(px(12.))
                .font_weight(FontWeight::BOLD)
                .child(cx.text("mail.read.delivery")),
        )
        .children(lines.collect::<Vec<_>>())
}

/// When it last changed, and what more is known: answers, tries, the next one, and who answered.
fn detail(one: &Delivered, cx: &App) -> String {
    let mut out = vec![cx.long(one.at).to_string()];
    let count = |id: &str, many: i64| cx.text_with(id, &[("count", many.into())]).to_string();
    if one.attempts > 1 {
        out.push(count("mail.read.answers", one.attempts));
    }
    if let Some(tries) = one.tries.filter(|tries| *tries > 0) {
        out.push(count("mail.read.tries", tries));
    }
    if let Some(next) = one.next_at {
        let given = [("time", cx.long(next).as_ref().into())];
        out.push(cx.text_with("mail.read.nextTry", &given).to_string());
    }
    if let Some(host) = one.host.as_ref().filter(|_| one.status != "delivered") {
        out.push(
            cx.text_with("mail.read.answeredBy", &[("host", host.into())])
                .to_string(),
        );
    }
    out.join(" \u{b7} ")
}
