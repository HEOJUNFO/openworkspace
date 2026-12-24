//! What stands beside the stage: who is there, what is written, and what the people do together. One panel is open at a
//! time. What has to go on while it is closed, such as the messages that are counted, is kept as long as the call.

mod attached;
mod chat;
mod files;
mod host;
mod info;
mod people;

pub use people::admit;

use self::{chat::Chat, host::Host, info::Info, people::People};
use super::Room;
use gpui::{
    AnyElement, AnyView, App, AppContext, Div, Entity, IntoElement, ParentElement, Styled, Window,
    div, px,
};
use gpui_component::scroll::ScrollableElement;
use ows_ui::{
    Paints, Words,
    parts::{chip, column},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Panel {
    Info,
    People,
    Chat,
    Host,
}

impl Panel {
    /// Its name in menus and for a tour, its icon, and its title.
    pub fn named(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::Info => ("info", "info", "meet.info.title"),
            Self::People => ("people", "group", "meet.people.title"),
            Self::Chat => ("chat", "chat", "meet.chat.title"),
            Self::Host => ("host", "security", "meet.host.title"),
        }
    }
}

/// The panels of the call the person is in.
pub struct Panels {
    room: Entity<Room>,
    open: Option<(Panel, AnyView)>,
    pub chat: Entity<Chat>,
}

impl Panels {
    pub fn new(room: &Entity<Room>, window: &mut Window, cx: &mut App) -> Self {
        Self {
            open: None,
            chat: cx.new(|cx| Chat::new(room.clone(), window, cx)),
            room: room.clone(),
        }
    }

    pub fn open(&self) -> Option<Panel> {
        self.open.as_ref().map(|(panel, _)| *panel)
    }

    /// The panels there are in this call, in the order of their buttons.
    pub fn offered(&self, cx: &App) -> Vec<Panel> {
        let room = self.room.read(cx);
        let all = [
            (Panel::Info, true),
            (Panel::People, true),
            (Panel::Chat, true),
            (Panel::Host, room.hosts() && room.is_meeting()),
        ];
        let there = all.into_iter().filter(|(_, there)| *there);
        there.map(|(panel, _)| panel).collect()
    }

    /// Opens a panel, or closes the one that is open.
    pub fn show(&mut self, panel: Option<Panel>, window: &mut Window, cx: &mut App) {
        let room = self.room.clone();
        self.open = panel.map(|panel| {
            let view: AnyView = match panel {
                Panel::Info => cx.new(|cx| Info::new(room, cx)).into(),
                Panel::People => cx.new(|cx| People::new(room, window, cx)).into(),
                Panel::Chat => self.chat.clone().into(),
                Panel::Host => cx.new(|cx| Host::new(room, cx)).into(),
            };
            (panel, view)
        });
        let whole = matches!(panel, Some(Panel::People | Panel::Host));
        self.room
            .update(cx, |room, cx| room.need_everyone(whole, cx));
        let reads = panel == Some(Panel::Chat);
        self.chat
            .update(cx, |chat, cx| chat.open(reads, window, cx));
    }

    /// What the open panel shows. The messages and the people keep their place by themselves, and all else scrolls.
    pub fn body(&self) -> Option<AnyElement> {
        let (panel, view) = self.open.as_ref()?;
        let body = div().size_full();
        Some(match panel {
            Panel::Chat | Panel::People => body.child(view.clone()).into_any_element(),
            _ => body
                .overflow_y_scrollbar()
                .child(column().px(px(20.)).pb(px(20.)).child(view.clone()))
                .into_any_element(),
        })
    }
}

/// The mark of what an agent does or says: whoever sees it knows that it is no person.
pub fn mark(cx: &App) -> Div {
    let paint = cx.paint();
    chip(
        cx.text("meet.hosting.mark"),
        paint.tertiary_container,
        paint.on_surface,
    )
}
