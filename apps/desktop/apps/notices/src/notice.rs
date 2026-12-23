//! One attention item as it stands in the list, and the parts of it the card and the details show too.

use crate::words::{app, text, title, waits};
use gpui::{AnyElement, App, Div, FontWeight, Hsla, SharedString, div, prelude::*, px};
use ows_api::notifications::attention_list::{Item, PersonalAgent};
use ows_ui::{
    Named, Paints, When, Words,
    parts::{chip, column, quiet, row, symbol},
    people::{self, person},
};

/// The picture of an app that tells people something.
fn icon(app: &str) -> &'static str {
    match app {
        "admin" => "admin_panel_settings",
        "approvals" => "approval",
        "automation" => "account_tree",
        "calendar" => "calendar_month",
        "chat" => "chat",
        "copilot" => "smart_toy",
        "drive" | "exchange" => "folder",
        "forms" => "list_alt",
        "knowledge" => "menu_book",
        "mail" => "mail",
        "meet" | "minutes" | "recording" => "videocam",
        "office" => "description",
        "projects" => "assignment",
        "requests" | "identity" => "verified_user",
        "sites" => "web",
        "todos" => "task_alt",
        _ => "notifications",
    }
}

pub fn agent_face(agent: &PersonalAgent, size: f32) -> impl IntoElement + use<> {
    let face = agent.face.as_ref();
    let face = face.and_then(|face| {
        Some(people::Face {
            shape: face.shape.clone()?,
            color: face.color.clone()?,
            eyes: face.eyes.clone()?,
        })
    });
    people::agent(&agent.id, agent.name.clone(), face, &agent.state, size)
}

/// Who or what tells: the person's agent, whoever did it, or the app.
pub fn face(item: &Item, size: f32, cx: &App) -> AnyElement {
    if let Some(agent) = &item.personal_agent {
        return agent_face(agent, size).into_any_element();
    }
    if let Some(actor) = &item.actor {
        let picture = actor.picture.clone();
        return person(&actor.id, actor.name.clone(), picture, size, cx).into_any_element();
    }
    mark(icon(&item.app), size, cx).into_any_element()
}
/// A picture on a quiet ground, for what is no person.
pub fn mark(icon: &str, size: f32, cx: &App) -> Div {
    let paint = cx.paint();
    row()
        .flex_none()
        .justify_center()
        .size(px(size))
        .rounded(px(size / 4.))
        .bg(paint.surface_container_high)
        .text_color(paint.on_surface_variant)
        .child(symbol(icon).size(px(size * 0.6)))
}

/// How much it presses: urgent and important are said, and the rest is not.
pub fn level(item: &Item, cx: &App) -> Option<Div> {
    let paint = cx.paint();
    let (label, ground, ink) = match item.level.as_str() {
        "P0" => ("urgent", paint.error_container, paint.on_error_container),
        "P1" => (
            "important",
            paint.warning_container,
            paint.on_warning_container,
        ),
        _ => return None,
    };
    Some(chip(
        cx.text(&format!("notices.attention.{label}")),
        ground,
        ink,
    ))
}
/// A quiet word beside it.
pub fn note(text: impl Into<SharedString>, cx: &App) -> Div {
    let paint = cx.paint();
    chip(text, paint.surface_container, paint.on_surface_variant)
}
pub fn behalf(item: &Item, cx: &App) -> Option<Div> {
    let name = item.on_behalf_of_user_name.as_deref()?;
    let said = cx.text_with("notices.attention.onBehalfOf", &[("name", name.into())]);
    Some(note(said, cx))
}

/// The dot of what was not read yet, or its place.
fn dot(new: bool, ink: Hsla) -> Div {
    div()
        .flex_none()
        .size(px(8.))
        .rounded_full()
        .when(new, |dot| dot.bg(ink))
}

/// What stands in a row of the list, without what can be done with it.
pub fn body(item: &Item, cx: &App) -> Div {
    let paint = cx.paint();
    let language = cx.language();
    let new = item.read_at.is_none();
    let from = match &item.personal_agent {
        Some(agent) => agent.name.clone().into(),
        None => app(language, &item.app),
    };
    let ended = !waits(&item.state) && item.state != "dismissed";
    row()
        .flex_1()
        .min_w_0()
        .items_start()
        .gap(px(12.))
        .child(row().h(px(36.)).child(dot(new, paint.primary)))
        .child(face(item, 36., cx))
        .child(
            column()
                .flex_1()
                .min_w_0()
                .gap(px(2.))
                .child(
                    div()
                        .when(new, |title| title.font_weight(FontWeight::MEDIUM))
                        .line_clamp(2)
                        .child(title(language, item)),
                )
                .children(item.body.as_ref().map(|body| {
                    div()
                        .line_clamp(2)
                        .text_size(px(13.))
                        .text_color(paint.on_surface_variant)
                        .child(text(language, item, body))
                }))
                .child(
                    row()
                        .flex_wrap()
                        .gap(px(6.))
                        .child(quiet(from, cx))
                        .child(quiet("\u{b7}", cx))
                        .child(quiet(cx.short(item.at as i64), cx))
                        .children(level(item, cx))
                        .children(behalf(item, cx))
                        .children(ended.then(|| {
                            let state = format!("notices.attention.state.{}", item.state);
                            note(cx.text(&state), cx)
                                .relative()
                                .named(format!("state {}", item.state))
                        })),
                ),
        )
}
