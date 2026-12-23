//! The list on the left: shortcuts, agents, invitations, direct messages, spaces, and the sections a person made
//! themselves.

use crate::{
    Chat,
    place::{Place, RoomPlace, Terms},
    rows::Dragged,
    wire::Room,
};
use gpui::{
    AnyElement, App, Context, Div, FontWeight, IntoElement, MouseButton, MouseDownEvent,
    MouseMoveEvent, ParentElement, Pixels, SharedString, Styled, Window, div, prelude::*, px,
};
use gpui_component::{Sizable, button::ButtonVariants, scroll::ScrollableElement};
use ows_api::chat;
use ows_ui::{
    Calls, Loaded, Named, Paints, Words, Workspace, open,
    parts::{Parts, count, failed, side, side_button, side_head, side_row, symbol, waiting_rows},
    people::agent,
};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// How one section of the list is shown on this computer.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Shown {
    /// Only for the sections the chat has itself: the person's own keep it in the workspace.
    pub closed: bool,
    pub unread: bool,
    pub alpha: bool,
    /// How many of its conversations are in sight. None is as many as the chat finds right.
    pub rows: Option<usize>,
}
/// Everything is shown.
pub const ALL: usize = usize::MAX;
/// How many direct messages are shown where nobody said how many.
const FEW: usize = 5;
/// How high a line is, for making a section higher or lower.
const LINE: f32 = 32.;

impl Shown {
    fn name(section: &str) -> String {
        format!("chat.section/{section}")
    }
    pub fn of(section: &str, cx: &App) -> Self {
        let store = &Workspace::of(cx).store;
        store.choice(&Self::name(section)).unwrap_or_default()
    }
    pub fn change(section: &str, cx: &mut Context<Chat>, change: impl FnOnce(&mut Self)) {
        let mut shown = Self::of(section, cx);
        change(&mut shown);
        Workspace::of(cx).store.choose(&Self::name(section), &shown);
        cx.notify();
    }
}

/// The lower edge of a section while it is drawn up or down.
pub struct Drawn {
    section: String,
    from: Pixels,
    rows: usize,
    all: usize,
}

impl Chat {
    pub fn side(&self, cx: &mut Context<Self>) -> Div {
        let mentions = self.book.read(cx).mentions() + self.counts.read(cx).mentions(cx);
        let search = Place::Search(Terms::default());
        let is_search = matches!(self.place, Place::Search(_));
        let shortcuts = [
            (Place::Home, "home", "chat.home", 0),
            (
                Place::Mentions,
                "alternate_email",
                "chat.mentions",
                mentions,
            ),
            (Place::Starred, "star", "chat.starred", 0),
            (search, "search", "chat.search", 0),
        ];
        let shortcuts = shortcuts.map(|(place, icon, label, waiting)| {
            let home = place == Place::Home && self.place == Place::Threads;
            let open_now = self.place == place || home || (is_search && icon == "search");
            let route = place.route();
            side_row(label, open_now, cx)
                .child(symbol(icon).size(px(20.)))
                .child(div().flex_1().child(cx.text(label)))
                .children(count(waiting, cx))
                .on_click(move |_, window, cx| open(route.clone(), window, cx))
                .named(format!("go {icon}"))
                .into_any_element()
        });
        let rooms: Parts = match &self.book.read(cx).rooms {
            _ if self.book.read(cx).absent => self.apps(cx),
            Loaded::Waiting => vec![waiting_rows(8).into_any_element()],
            Loaded::Failed(error) => {
                let again = cx.listener(|this, _, _, cx| {
                    this.book.update(cx, |book, cx| book.read(cx));
                });
                vec![failed(error, again, cx).into_any_element()]
            }
            Loaded::Ready(_) => {
                let mut parts = self.invitations(cx);
                parts.extend(self.agents(cx));
                parts.extend(self.sections(cx));
                parts.extend(self.apps(cx));
                parts
            }
        };
        let settings = side_button("chat-settings", "settings", cx.text("chat.settings"), cx)
            .on_click(cx.listener(|this, _, window, cx| this.settings(window, cx)))
            .named("chat-settings");
        let plus = side_button("new-chat", "add", cx.text("chat.newChat"), cx)
            .on_click(cx.listener(|this, event: &gpui::ClickEvent, window, cx| {
                this.new_menu(event.position(), window, cx);
            }))
            .named("new-chat");
        // While a conversation is dragged there is a place to make a section of it.
        let new_section = cx.has_active_drag().then(|| {
            div()
                .id("new-section")
                .relative()
                .m(px(8.))
                .p(px(10.))
                .rounded(px(8.))
                .border_1()
                .border_dashed()
                .text_size(px(12.))
                .drag_over::<Dragged>(|place, _, _, cx| place.bg(cx.paint().chrome_selected))
                .on_drop(cx.listener(|this, dragged: &Dragged, window, cx| {
                    this.name_section(None, Some(dragged.id.clone()), window, cx);
                }))
                .child(cx.text("chat.sections.drop"))
                .named("new-section")
        });
        side(cx)
            .relative()
            .on_mouse_move(cx.listener(|this, event, _, cx| this.draw_height(event, cx)))
            .child(side_head(
                cx.text("chat.name"),
                ows_ui::parts::row().child(settings).child(plus),
            ))
            .child(
                div().flex_1().min_h_0().child(
                    div()
                        .size_full()
                        .pb(px(12.))
                        .children(shortcuts)
                        .children(new_section)
                        .children(rooms)
                        .overflow_y_scrollbar(),
                ),
            )
            .named("side")
    }

    /// The conversations someone asked the person into.
    fn invitations(&self, cx: &mut Context<Self>) -> Parts {
        let invitations = self.book.read(cx).invitations.clone();
        if invitations.is_empty() {
            return vec![];
        }
        let mut out = vec![self.section_head("invitations", cx.text("chat.invitations.title"), cx)];
        for invitation in invitations {
            let name = invitation.conversation_name.clone();
            let from = &invitation.invited_by.name;
            let from = cx.text_with("chat.invitations.from", &[("name", from.into())]);
            let answer = |accept: bool, label: &str, cx: &mut Context<Self>| {
                let (id, room) = (invitation.id.clone(), invitation.conversation.clone());
                let word = if accept { "accept" } else { "decline" };
                let button =
                    gpui_component::button::Button::new(SharedString::from(format!("{word} {id}")));
                let button = button.small().label(cx.text(label));
                let button = if accept {
                    button.primary()
                } else {
                    button.outline()
                };
                button
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.answer_invitation(&id, &room, accept, window, cx);
                    }))
                    .named(format!("{word} {name}"))
            };
            let buttons = ows_ui::parts::row()
                .gap(px(6.))
                .child(answer(true, "chat.invitations.accept", cx))
                .child(answer(false, "chat.invitations.decline", cx));
            let line = ows_ui::parts::column()
                .px(px(16.))
                .py(px(6.))
                .gap(px(4.))
                .child(
                    div()
                        .font_weight(FontWeight::BOLD)
                        .truncate()
                        .child(name.clone()),
                )
                .child(div().text_size(px(12.)).opacity(0.8).child(from))
                .child(buttons);
            out.push(line.into_any_element());
        }
        out
    }
    fn answer_invitation(
        &mut self,
        id: &str,
        room: &str,
        accept: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let input = chat::InvitationRespondInput {
            invitation: id.to_owned(),
            accept,
        };
        let room = room.to_owned();
        cx.call_in::<chat::InvitationRespond>(window, input, move |this, answer, window, cx| {
            this.book.update(cx, |book, cx| book.read_invitations(cx));
            match answer {
                Ok(_) if accept => {
                    this.book.update(cx, |book, cx| book.again(&room, cx));
                    crate::new::open_room(&room, window, cx);
                }
                Ok(_) => {}
                Err(error) => ows_ui::parts::toast_problem(&error, window, cx),
            }
        });
    }

    /// The organization's agents, each in the space it can be asked in.
    fn agents(&self, cx: &mut Context<Self>) -> Parts {
        let agents = self.book.read(cx).agents.clone();
        if agents.is_empty() {
            return vec![];
        }
        let mut out = vec![self.section_head("agents", cx.text("chat.agents"), cx)];
        if Shown::of("agents", cx).closed {
            return out;
        }
        for one in agents {
            let place = RoomPlace {
                ask: Some(one.address.clone()),
                ..RoomPlace::of(&one.conversation)
            };
            let here = matches!(&self.place, Place::Room(now) if now.room == place.room && now.ask == place.ask);
            let face = crate::mention::face(&one.face);
            let route = place.route();
            let id = SharedString::from(format!("{} {}", one.address, one.conversation));
            let row = side_row(id, here, cx)
                .child(agent(
                    &one.address,
                    one.name.clone(),
                    Some(face),
                    "idle",
                    24.,
                ))
                .child(
                    ows_ui::parts::row()
                        .flex_1()
                        .min_w_0()
                        .gap(px(6.))
                        .child(div().flex_none().child(one.name.clone()))
                        .child(
                            div()
                                .truncate()
                                .opacity(0.7)
                                .text_size(px(12.))
                                .child(one.space.clone()),
                        ),
                )
                .on_click(move |_, window, cx| open(route.clone(), window, cx))
                .named(format!("agent {}", one.name));
            out.push(row.into_any_element());
        }
        out
    }

    fn sections(&self, cx: &mut Context<Self>) -> Parts {
        let book = self.book.read(cx);
        let mut rooms: Vec<Room> = book.all().to_vec();
        // One's own conversation first, then the pinned ones, then by what happened last. Ignored ones keep to the end.
        rooms.sort_by_key(|room| {
            let last = (room.pinned_at.is_some(), !room.muted(), room.last_at());
            (room.kind() != "self", std::cmp::Reverse(last))
        });
        let mut groups: Vec<(String, SharedString, Vec<Room>, &str)> = vec![];
        for section in &book.sections {
            let name = section.name.clone().into();
            groups.push((section.id.clone(), name, vec![], "chat.sections.empty"));
        }
        let direct = (cx.text("chat.directMessages"), "chat.noDirectMessages");
        groups.push(("direct".into(), direct.0, vec![], direct.1));
        groups.push((
            "spaces".into(),
            cx.text("chat.spaces"),
            vec![],
            "chat.noSpaces",
        ));
        for room in rooms {
            let place = book.place_of(&room.id);
            if let Some(group) = groups.iter_mut().find(|group| group.0 == place) {
                group.2.push(room);
            }
        }
        let closed: Vec<String> = book
            .sections
            .iter()
            .filter(|one| one.collapsed)
            .map(|one| one.id.clone())
            .collect();
        let mut out = vec![];
        for (id, title, mut rooms, nothing) in groups {
            let shown = Shown::of(&id, cx);
            out.push(self.section_head(&id, title, cx));
            if shown.unread {
                rooms.retain(|room| room.mentions > 0 || (!room.muted() && room.is_unread()));
            }
            if shown.alpha {
                rooms.sort_by_key(|room| room.name(cx).to_lowercase());
            }
            if closed.contains(&id) || shown.closed {
                let open_one = rooms.iter().find(|room| self.is_open(&room.id));
                out.extend(
                    open_one
                        .into_iter()
                        .flat_map(|room| self.room_rows(room, cx)),
                );
                continue;
            }
            if rooms.is_empty() {
                let nothing = if shown.unread {
                    "chat.sections.noUnread"
                } else {
                    nothing
                };
                let words = div().px(px(16.)).text_size(px(12.)).opacity(0.8);
                out.push(words.child(cx.text(nothing)).into_any_element());
            }
            let whole = self.whole.contains(&id);
            let few = if id == "direct" { FEW } else { ALL };
            let limit = shown.rows.unwrap_or(few);
            let folded = self.folded(&rooms, limit);
            let in_sight = rooms
                .iter()
                .filter(|room| whole || !folded.contains(&room.id));
            let lines: Vec<_> = in_sight
                .clone()
                .flat_map(|room| self.room_rows(room, cx))
                .collect();
            let count = in_sight.count();
            out.extend(lines);
            if !folded.is_empty() {
                out.push(self.more_rows(&id, &rooms, &folded, cx));
            }
            if !whole && !rooms.is_empty() {
                out.push(self.height(&id, count, rooms.len(), cx));
            }
        }
        out
    }

    /// The conversations a section leaves out. One's own, the pinned ones and the open one always stay.
    fn folded(&self, rooms: &[Room], limit: usize) -> HashSet<String> {
        let stays = |room: &&Room| {
            room.kind() == "self" || room.pinned_at.is_some() || self.is_open(&room.id)
        };
        let kept = rooms.iter().filter(stays).count();
        let others = rooms.iter().filter(|room| !stays(room));
        let folded = others.skip(limit.saturating_sub(kept));
        folded.map(|room| room.id.clone()).collect()
    }
    fn more_rows(
        &self,
        id: &str,
        rooms: &[Room],
        folded: &HashSet<String>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let whole = self.whole.contains(id);
        let left = i64::try_from(folded.len()).unwrap_or(i64::MAX);
        let words = if whole {
            cx.text("chat.directLess")
        } else {
            cx.text_with("chat.directMore", &[("count", left.into())])
        };
        let hidden = rooms.iter().filter(|room| folded.contains(&room.id));
        let unread: i64 = hidden
            .filter(|room| !room.muted())
            .map(|room| room.unread)
            .sum();
        let unread = usize::try_from(unread).unwrap_or(0);
        let section = id.to_owned();
        side_row(SharedString::from(format!("more rows {id}")), false, cx)
            .text_size(px(12.))
            .child(div().flex_1().opacity(0.85).child(words))
            .children((!whole).then(|| count(unread, cx)).flatten())
            .on_click(cx.listener(move |this, _, _, cx| {
                if !this.whole.remove(&section) {
                    this.whole.insert(section.clone());
                }
                cx.notify();
            }))
            .named(format!("more-rows {id}"))
            .into_any_element()
    }
    /// The edge under a section, which is drawn to make it higher or lower.
    fn height(&self, id: &str, now: usize, all: usize, cx: &mut Context<Self>) -> AnyElement {
        let section = id.to_owned();
        div()
            .id(SharedString::from(format!("height {id}")))
            .relative()
            .h(px(5.))
            .mx(px(12.))
            .cursor_row_resize()
            .hover(|edge| edge.bg(cx.paint().chrome_hover))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    this.drawn = Some(Drawn {
                        section: section.clone(),
                        from: event.position.y,
                        rows: now,
                        all,
                    });
                }),
            )
            .named(format!("height {id}"))
            .into_any_element()
    }
    fn draw_height(&mut self, event: &MouseMoveEvent, cx: &mut Context<Self>) {
        let Some(drawn) = &self.drawn else { return };
        if event.pressed_button != Some(MouseButton::Left) {
            self.drawn = None;
            return;
        }
        let lines = ((event.position.y - drawn.from) / px(LINE)).round() as isize;
        let rows = drawn.rows.saturating_add_signed(lines).clamp(1, drawn.all);
        let section = drawn.section.clone();
        if Shown::of(&section, cx).rows != Some(rows) {
            Shown::change(&section, cx, |shown| shown.rows = Some(rows));
        }
    }

    pub fn is_open(&self, room: &str) -> bool {
        matches!(&self.place, Place::Room(place) if place.room == room && place.ask.is_none())
    }

    /// The name of a section, which opens and closes it, and takes conversations that are dropped on it.
    pub fn section_head(
        &self,
        id: &str,
        title: SharedString,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let paint = cx.paint();
        let own = self
            .book
            .read(cx)
            .sections
            .iter()
            .find(|section| section.id == id)
            .cloned();
        let closed = own
            .as_ref()
            .map_or(Shown::of(id, cx).closed, |section| section.collapsed);
        let has_menu = !matches!(id, "agents" | "invitations" | "apps");
        let icon = if closed {
            "chevron_right"
        } else {
            "keyboard_arrow_down"
        };
        let (toggled, dropped, menu) = (id.to_owned(), id.to_owned(), id.to_owned());
        let name = title.to_string();
        let more = has_menu.then(|| {
            let label = cx.text_with("chat.sections.options", &[("name", (&name).into())]);
            side_button(
                SharedString::from(format!("section-menu {id}")),
                "more_vert",
                label,
                cx,
            )
            .small()
            .on_click(
                cx.listener(move |this, event: &gpui::ClickEvent, window, cx| {
                    cx.stop_propagation();
                    this.section_menu(&menu, event.position(), window, cx);
                }),
            )
            .named(format!("section-menu {name}"))
        });
        ows_ui::parts::row()
            .id(SharedString::from(format!("section {id}")))
            .relative()
            .mx(px(8.))
            .px(px(4.))
            .mt(px(8.))
            .h(px(28.))
            .gap(px(2.))
            .rounded(px(6.))
            .text_size(px(12.))
            .cursor_pointer()
            .hover(|line| line.bg(paint.chrome_hover))
            .drag_over::<Dragged>(|line, _, _, cx| line.bg(cx.paint().chrome_selected))
            .on_drop(cx.listener(move |this, dragged: &Dragged, window, cx| {
                let (room, section) = (dragged.id.clone(), dropped.clone());
                this.book
                    .update(cx, |book, cx| book.put(&room, &section, window, cx));
            }))
            .child(symbol(icon).size(px(16.)))
            .child(div().flex_1().truncate().opacity(0.85).child(title))
            .children(more)
            .on_click(cx.listener(move |this, _, window, cx| {
                let Some(section) = own.clone() else {
                    return Shown::change(&toggled, cx, |shown| shown.closed = !shown.closed);
                };
                this.book.update(cx, |book, cx| {
                    book.fold(&section.id, !section.collapsed, window, cx)
                });
            }))
            .named(format!("section {name}"))
            .into_any_element()
    }
}
