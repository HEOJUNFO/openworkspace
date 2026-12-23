//! What a conversation looks like: the other person, the cover of a space or a group, or the people in it side by side
//! as `modules/chat/client/GroupAvatar.tsx` lays them out.

use crate::wire::{Person, Room};
use gpui::{AnyElement, App, IntoElement, ParentElement, Styled, px};
use ows_api::chat;
use ows_ui::{
    Paints, Workspace,
    parts::{avatar, column, row},
    people::person,
};

/// How many stand in each row, for one to nine people.
const ROWS: [&[usize]; 9] = [
    &[1],
    &[2],
    &[1, 2],
    &[2, 2],
    &[2, 3],
    &[3, 3],
    &[1, 3, 3],
    &[2, 3, 3],
    &[3, 3, 3],
];

pub fn room_face(room: &Room, size: f32, cx: &App) -> AnyElement {
    let name = room.name(cx);
    if !room.is_group() {
        let me = &Workspace::of(cx).me.user.id;
        return match room.other(me).or_else(|| room.people().first()) {
            Some(other) => {
                person(&other.id, name, other.picture.clone(), size, cx).into_any_element()
            }
            None => avatar(name, None::<String>, size).into_any_element(),
        };
    }
    let shown = room.avatar_people.as_deref();
    let shown = shown.filter(|people| !people.is_empty());
    let people = shown.unwrap_or(room.people());
    cover(&name, room.avatar_url.as_deref(), people, size, cx)
}

/// The face of a conversation that was found by its name.
pub fn found_face(found: &chat::recipient_search::Result, size: f32, cx: &App) -> AnyElement {
    let people = found.avatar_people.iter().flatten().map(|one| Person {
        id: one.id.clone(),
        name: one.name.clone(),
        picture: one.picture.clone(),
        ..Default::default()
    });
    let people: Vec<_> = people.collect();
    cover(&found.name, found.picture.as_deref(), &people, size, cx)
}

/// The cover of a space or a group, or the people in it.
pub fn cover(
    name: &str,
    picture: Option<&str>,
    people: &[Person],
    size: f32,
    cx: &App,
) -> AnyElement {
    let name = name.to_owned();
    if let Some(cover) = picture.filter(|cover| !cover.is_empty()) {
        let cover = Some(cover.to_owned());
        return avatar(name, cover, size).square().into_any_element();
    }
    let mut people = people.iter();
    // Small ones hold four at most, or nobody could be told apart.
    let most = if size < 32. { 4 } else { 9 };
    let people: Vec<_> = people
        .by_ref()
        .filter(|person| person.state.as_deref() != Some("erased"))
        .take(most)
        .collect();
    let Some(rows) = people.len().checked_sub(1).map(|at| ROWS[at]) else {
        return avatar(name, None::<String>, size)
            .square()
            .into_any_element();
    };
    let across = match people.len() {
        1 => 1.,
        2..=4 => 2.,
        _ => 3.,
    };
    let (edge, gap) = match size {
        ..=24. => (1.5, 1.),
        ..=32. => (2., 1.5),
        _ => (2.5, 2.),
    };
    let cell = (size - edge * 2. - gap * (across - 1.)) / across;
    let mut people = people.into_iter();
    column()
        .size(px(size))
        .flex_none()
        .items_center()
        .justify_center()
        .gap(px(gap))
        .rounded(px(size * 0.25))
        .bg(cx.paint().surface_container_high)
        .children(rows.iter().map(|count| {
            let faces = people.by_ref().take(*count).map(|one| {
                let face = if one.state.as_deref() == Some("departed") {
                    avatar(one.name.clone(), one.picture.clone(), cell)
                } else {
                    person(&one.id, one.name.clone(), one.picture.clone(), cell, cx)
                };
                face.square()
            });
            row().gap(px(gap)).children(faces.collect::<Vec<_>>())
        }))
        .into_any_element()
}
