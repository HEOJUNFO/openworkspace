//! The list on the left: shortcuts, direct messages, spaces, and the sections a person made themselves.

use crate::{
    Chat,
    faces::room_face,
    place::{Place, RoomPlace},
    wire::Room,
};
use gpui::{Context, Div, FontWeight, IntoElement, ParentElement, Styled, div, prelude::*, px};
use gpui_component::scroll::ScrollableElement;
use ows_ui::{
    Loaded, Named, Words, Workspace, open,
    parts::{Parts, count, failed, side, side_head, side_row, side_section, symbol, waiting_rows},
};

impl Chat {
    pub fn side(&self, cx: &mut Context<Self>) -> Div {
        let book = self.book.read(cx);
        let mentions = book.mentions();
        let shortcuts = [
            (Place::Home, "home", "chat.home", 0),
            (
                Place::Mentions,
                "alternate_email",
                "chat.mentions",
                mentions,
            ),
            (Place::Starred, "star", "chat.starred", 0),
        ];
        let shortcuts = shortcuts.map(|(place, icon, label, waiting)| {
            let (open_now, route) = (self.place == place, place.route());
            side_row(label, open_now, cx)
                .child(symbol(icon).size(px(20.)))
                .child(div().flex_1().child(cx.text(label)))
                .children(count(waiting, cx))
                .on_click(move |_, window, cx| open(route.clone(), window, cx))
                .named(format!("go {icon}"))
                .into_any_element()
        });
        let rooms: Parts = match &book.rooms {
            Loaded::Waiting => vec![waiting_rows(8).into_any_element()],
            Loaded::Failed(error) => {
                let again = cx.listener(|this, _, _, cx| {
                    this.book.update(cx, |book, cx| book.read(cx));
                });
                vec![failed(error, again, cx).into_any_element()]
            }
            Loaded::Ready(_) => self.sections(cx),
        };
        side(cx)
            .child(side_head(cx.text("chat.name"), div()))
            .child(
                div().flex_1().min_h_0().child(
                    div()
                        .size_full()
                        .pb(px(12.))
                        .children(shortcuts)
                        .children(rooms)
                        .overflow_y_scrollbar(),
                ),
            )
    }

    fn sections(&self, cx: &mut Context<Self>) -> Parts {
        let book = self.book.read(cx);
        let mut rooms: Vec<&Room> = book.all().iter().collect();
        // One's own conversation first, then the pinned ones, then by what happened last.
        rooms.sort_by_key(|room| {
            let own = room.kind() != "self";
            (
                own,
                std::cmp::Reverse((room.pinned_at.is_some(), room.last_at())),
            )
        });
        let placed = |id: &str| {
            let mut sections = book.sections.iter();
            sections.any(|section| section.conversations.iter().any(|room| room == id))
        };
        let (spaces, direct): (Vec<&Room>, Vec<&Room>) = rooms
            .iter()
            .copied()
            .filter(|room| !placed(&room.id))
            .partition(|room| room.is_space());
        let mut groups = vec![
            (
                cx.text("chat.directMessages"),
                direct,
                "chat.noDirectMessages",
            ),
            (cx.text("chat.spaces"), spaces, "chat.noSpaces"),
        ];
        for section in &book.sections {
            let here = |room: &&Room| section.conversations.contains(&room.id);
            let own = rooms.iter().copied().filter(here).collect();
            groups.push((section.name.clone().into(), own, "chat.sections.empty"));
        }
        let mut out = vec![];
        for (title, rooms, nothing) in groups {
            out.push(side_section(title).into_any_element());
            if rooms.is_empty() {
                let words = div().px(px(16.)).text_size(px(12.)).opacity(0.8);
                out.push(words.child(cx.text(nothing)).into_any_element());
            }
            out.extend(rooms.into_iter().map(|room| self.room_row(room, cx)));
        }
        out
    }

    fn room_row(&self, room: &Room, cx: &Context<Self>) -> gpui::AnyElement {
        let name = room.name(cx);
        let bold = !room.muted() && room.is_unread();
        let is_open = matches!(&self.place, Place::Room(place) if place.room == room.id);
        let route = RoomPlace::of(&room.id).route();
        let waiting = if room.muted() { 0 } else { room.unread };
        side_row(gpui::SharedString::from(room.id.clone()), is_open, cx)
            .child(room_face(room, 24., cx))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .when(bold, |name| name.font_weight(FontWeight::BOLD))
                    .child(name.clone()),
            )
            .when(room.pinned_at.is_some(), |row| {
                row.child(symbol("keep").size(px(14.)))
            })
            .when(room.muted(), |row| {
                row.child(symbol("notifications_off").size(px(14.)))
            })
            .children(count(usize::try_from(waiting).unwrap_or(0), cx))
            .on_click(move |_, window, cx| open(route.clone(), window, cx))
            .named(format!("room {name}"))
            .into_any_element()
    }

    pub fn me(cx: &Context<Self>) -> String {
        Workspace::of(cx).me.user.id.clone()
    }
}
