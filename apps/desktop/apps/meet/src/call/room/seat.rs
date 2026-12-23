//! Which of a person's devices speaks for them. One does, and the others listen and look on.

use super::{
    Room, Stand,
    joining::{self, Way},
};
use gpui::Context;
use ows_calls::session::Phase;
use ows_ui::{Calls as _, Words};

/// What this device is for the person.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Seat {
    #[default]
    Speaks,
    /// They came in to listen, as another device speaks for them.
    Listens,
    /// Another device took the place of this one, which goes on listening.
    Moved,
}

impl Room {
    /// What to tell a person who speaks through another device, and how to offer them this one.
    pub fn elsewhere(&self) -> Option<(&'static str, &'static str)> {
        match self.seat {
            Seat::Speaks => None,
            Seat::Listens => Some(("meet.lobby.elsewhere", "meet.lobby.moveHere")),
            Seat::Moved => Some(("meet.call.taken", "meet.call.takeBack")),
        }
    }

    /// Takes the call from the person's other device.
    pub fn take_back(&mut self, cx: &mut Context<Self>) {
        let way = Way {
            endpoint: self.joined.as_ref().and_then(|it| it.endpoint.clone()),
            handover: true,
            ..Way::default()
        };
        let choice = self.own.chosen.clone();
        self.call = None;
        self.enter(way, vec![], choice, cx);
    }

    /// Where another device took the place of this one, the server ended the session of this one and made it a
    /// listener. It opens a new session as that, and nothing it captured goes on.
    pub(super) fn listen_on(&mut self, cx: &mut Context<Self>) {
        let ended = self.stand == Stand::In && self.media.phase == Phase::Ended;
        let endpoint = self.joined.as_ref().and_then(|it| it.endpoint.clone());
        let own = self.yourself().into_iter().flat_map(|own| &own.endpoints);
        let listens = own
            .filter(|device| Some(&device.id) == endpoint.as_ref())
            .any(|device| device.mode == "listen");
        if !ended || !listens || self.seat != Seat::Speaks {
            return;
        }
        self.seat = Seat::Moved;
        let way = Way {
            endpoint,
            listens: true,
            ..Way::default()
        };
        let at = self.at.clone();
        cx.work(
            move |api| joining::enter(&api, &at, &way),
            |room, answer, cx| {
                if room.stand != Stand::In || room.seat != Seat::Moved {
                    return;
                }
                match answer {
                    Ok(joined) => {
                        room.joined = Some(joined);
                        room.start(cx);
                    }
                    Err(error) => room.problem = Some(cx.problem(&error)),
                }
            },
        );
    }
}
