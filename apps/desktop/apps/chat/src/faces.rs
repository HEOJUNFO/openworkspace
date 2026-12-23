//! What a conversation looks like: the other person, the cover of a space or a group, or the people in it side by side
//! as `modules/chat/client/GroupAvatar.tsx` lays them out.

use crate::wire::Room;
use gpui::{AnyElement, App, IntoElement, ParentElement, Styled, px};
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
    if let Some(cover) = room.avatar_url.clone().filter(|cover| !cover.is_empty()) {
        return avatar(name, Some(cover), size).square().into_any_element();
    }
    let shown = room
        .avatar_people
        .as_deref()
        .filter(|people| !people.is_empty());
    let mut people = shown.unwrap_or(room.people()).iter();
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
