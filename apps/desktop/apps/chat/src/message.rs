//! One message as it stands in a timeline: who wrote it and when, what it says and carries, and what people did with it.

use crate::{
    rich,
    timeline::{Timeline, Unsent},
    wire::{Notice, Post, Room},
};
use gpui::{
    AnyElement, App, Context, Div, FontWeight, IntoElement, ParentElement, SharedString, Styled,
    Window, div, prelude::*, px,
};
use gpui_component::button::{Button, ButtonVariants};
use ows_api::chat;
use ows_ui::{
    Named, Paints, When, Words,
    parts::{chip, column, quiet, row, symbol},
    people::{Face, agent, person},
};

pub fn sender_face(sender: &chat::message_get::Sender, size: f32, cx: &App) -> AnyElement {
    if sender.kind == "person" {
        let picture = sender.picture.clone();
        return person(&sender.id, sender.name.clone(), picture, size, cx)
            .square()
            .into_any_element();
    }
    let face = sender.face.clone().map(|face| Face {
        shape: face.shape,
        color: face.color,
        eyes: face.eyes,
    });
    agent(&sender.id, sender.name.clone(), face, "idle", size)
        .square()
        .into_any_element()
}

/// The frame of a message: the picture's place on the left, the content beside it.
fn frame(gutter: impl IntoElement) -> Div {
    row()
        .w_full()
        .items_start()
        .relative()
        .gap(px(10.))
        .px(px(20.))
        .py(px(4.))
        .child(div().w(px(36.)).flex_none().child(gutter))
}

pub fn draw(
    timeline: &Timeline,
    post: &Post,
    headed: bool,
    _: &mut Window,
    cx: &mut Context<Timeline>,
) -> AnyElement {
    let paint = cx.paint();
    if let Some(notice) = &post.notice {
        return row()
            .w_full()
            .justify_center()
            .px(px(20.))
            .py(px(6.))
            .child(quiet(said(notice, &timeline.room, cx), cx).text_center())
            .into_any_element();
    }
    let gutter = headed.then(|| sender_face(&post.sender, 36., cx));
    let head = headed.then(|| {
        row()
            .gap(px(8.))
            .child(
                div()
                    .font_weight(FontWeight::BOLD)
                    .child(post.sender.name.clone()),
            )
            .when(post.sender.kind != "person", |head| {
                let label = cx.text("chat.appLabel");
                head.child(chip(
                    label,
                    paint.surface_container,
                    paint.on_surface_variant,
                ))
            })
            .when(post.sender.external == Some(true), |head| {
                let label = cx.text("chat.external");
                head.child(chip(
                    label,
                    paint.warning_container,
                    paint.on_warning_container,
                ))
            })
            .child(quiet(cx.clock().time(post.sent_at), cx))
    });
    let words = if post.is_whole() {
        rich::blocks(&post.id, &post.blocks(), cx)
    } else {
        div()
            .italic()
            .text_color(paint.on_surface_variant)
            .child(post.line(cx))
    };
    let name = format!("message {}", post.line(cx));
    frame(div().children(gutter))
        .hover(|row| row.bg(paint.surface_hover))
        .child(
            column()
                .flex_1()
                .min_w_0()
                .gap(px(2.))
                .children(head)
                .child(words)
                .when(post.edited.is_some() && post.is_whole(), |body| {
                    body.child(quiet(cx.text("chat.edited"), cx))
                })
                .children(files(post, cx))
                .children(reactions(post, cx)),
        )
        .named(name)
        .into_any_element()
}

fn files(post: &Post, cx: &App) -> Option<Div> {
    let paint = cx.paint();
    (post.is_whole() && !post.files.is_empty()).then(|| {
        row()
            .flex_wrap()
            .gap(px(8.))
            .pt(px(4.))
            .children(post.files.iter().map(|file| {
                let name = file.name.clone().map(SharedString::from);
                row()
                    .gap(px(8.))
                    .h(px(36.))
                    .px(px(10.))
                    .border_1()
                    .border_color(paint.outline_variant)
                    .rounded(px(8.))
                    .child(symbol("draft").size(px(18.)))
                    .child(name.unwrap_or_else(|| cx.text("chat.attachment")))
            }))
    })
}

fn reactions(post: &Post, cx: &App) -> Option<Div> {
    let paint = cx.paint();
    (post.is_whole() && !post.reactions.is_empty()).then(|| {
        row()
            .flex_wrap()
            .gap(px(4.))
            .pt(px(4.))
            .children(post.reactions.iter().map(|given| {
                let mine = given.mine == Some(true);
                let emoji = given.emoji.clone().unwrap_or_default();
                row()
                    .relative()
                    .gap(px(4.))
                    .h(px(24.))
                    .px(px(8.))
                    .border_1()
                    .rounded(px(12.))
                    .text_size(px(12.))
                    .border_color(if mine {
                        paint.primary
                    } else {
                        paint.outline_variant
                    })
                    .when(mine, |chip| chip.bg(paint.primary_container))
                    .child(emoji.clone())
                    .child(given.count.unwrap_or(0).to_string())
                    .named(format!("reaction {emoji}"))
            }))
    })
}

/// A message that has not arrived yet, or could not.
pub fn draw_unsent(unsent: &Unsent, cx: &mut Context<Timeline>) -> AnyElement {
    let paint = cx.paint();
    let state = match &unsent.problem {
        None => quiet(cx.text("chat.sending"), cx).into_any_element(),
        Some(problem) => {
            let id = unsent.id.clone();
            row()
                .gap(px(8.))
                .text_size(px(12.))
                .text_color(paint.error)
                .child(cx.text("chat.notSent"))
                .child(cx.problem(problem))
                .child(
                    Button::new(SharedString::from(format!("retry {id}")))
                        .link()
                        .compact()
                        .label(cx.text("chat.retry"))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.deliver(&id, window, cx);
                        }))
                        .named("send-again"),
                )
                .into_any_element()
        }
    };
    let blocks = crate::text::blocks(&unsent.text, &[], true);
    frame(div())
        .child(
            column()
                .flex_1()
                .min_w_0()
                .child(rich::blocks(&unsent.id, &blocks, cx).opacity(0.6))
                .child(state),
        )
        .into_any_element()
}

/// What a notice says, with the names of those it is about.
fn said(notice: &Notice, room: &Room, cx: &App) -> SharedString {
    let name_of = |id: &str| {
        let known = room.people().iter().find(|person| person.id == id);
        known.map_or_else(
            || cx.text("chat.someone").to_string(),
            |person| person.name.clone(),
        )
    };
    let by = notice.by.as_deref().map(name_of).unwrap_or_default();
    let people: Vec<_> = notice.people.iter().map(|id| name_of(id)).collect();
    let people = people.join(", ");
    let count = i64::try_from(notice.people.len()).unwrap_or(0);
    let earlier = notice.history.as_ref().map(|earlier| {
        let count = earlier.count.unwrap_or(0);
        cx.text_with(
            &format!("chat.history.{}", earlier.mode),
            &[("count", count.into())],
        )
        .to_string()
    });
    // Where a notice names only one person, it is who did it; otherwise the name is what something is called now.
    let name = notice.name.clone().unwrap_or_else(|| by.clone());
    let given = [
        ("by", (&by).into()),
        ("name", (&name).into()),
        ("people", (&people).into()),
        ("count", count.into()),
        ("history", (&earlier.unwrap_or_default()).into()),
    ];
    let kind = &notice.kind;
    let id = format!("chat.notice.{kind}");
    if cx.language().text_if(&id).is_none() {
        return cx.text("chat.messageUnavailable");
    }
    cx.text_with(&id, &given)
}
