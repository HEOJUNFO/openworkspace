//! Who is in the call, who waits to be let in, whose hand is up, and what a host may do about each of them.

use super::Room;
use gpui::{
    AnyElement, App, AppContext, Context, Div, Entity, FontWeight, Render, SharedString, Window,
    div, prelude::*, px,
};
use gpui_component::{
    button::{Button, ButtonVariants},
    input::{Input, InputState},
    menu::DropdownMenu,
    scroll::ScrollableElement,
};
use ows_api::{
    meet::{HostDelegate, HostDelegateInput},
    rtc::{
        HandLower, HandLowerInput, ParticipantAdmit, ParticipantAdmitInput, ParticipantRemove,
        ParticipantRemoveInput, ParticipantRestrict, ParticipantRestrictInput,
        call_get::Participant, hand_lower::Hand,
    },
};
use ows_ui::{
    Named, Paints, Words,
    parts::{column, confirm, icon_button, menu_item, quiet, row, symbol},
    people,
};

pub struct People {
    room: Entity<Room>,
    search: Entity<InputState>,
}

/// Lets somebody in who waits, or does not.
pub fn admit(room: &Entity<Room>, participant: String, admit: bool, cx: &mut App) {
    room.update(cx, |room, cx| {
        let Some(call) = room.id().map(str::to_owned) else {
            return;
        };
        let input = ParticipantAdmitInput {
            call,
            participant,
            admit,
        };
        room.act::<ParticipantAdmit>(input, cx);
    });
}

/// What a host does to somebody, by the menu's names of it.
#[derive(Clone, Copy)]
enum Act {
    Mute,
    StopCamera,
    StopScreen,
    MakeCohost,
    RemoveCohost,
    Transfer,
    Remove,
}

fn act(room: &Entity<Room>, act: Act, person: &Participant, window: &mut Window, cx: &mut App) {
    let (participant, user) = (person.id.clone(), person.user.id.clone());
    let name = person.user.name.clone();
    let restrict = |what: &str, cx: &mut App| {
        let what = what.to_owned();
        room.update(cx, |room, cx| {
            let Some(call) = room.id().map(str::to_owned) else {
                return;
            };
            let input = ParticipantRestrictInput {
                call,
                participant: participant.clone(),
                stop: vec![what],
                reason: None,
            };
            room.act::<ParticipantRestrict>(input, cx);
        });
    };
    let role = |role: &'static str, room: &Entity<Room>, cx: &mut App| {
        room.update(cx, |room, cx| {
            let meeting = room.meeting.ready().map(|meeting| meeting.id.clone());
            let input = HostDelegateInput {
                meeting,
                call: None,
                user: user.clone(),
                role: role.to_owned(),
            };
            room.act::<HostDelegate>(input, cx);
        });
    };
    match act {
        Act::Mute => restrict("audio", cx),
        Act::StopCamera => restrict("video", cx),
        Act::StopScreen => restrict("screen", cx),
        Act::MakeCohost => role("cohost", room, cx),
        Act::RemoveCohost => role("participant", room, cx),
        Act::Transfer => {
            let title = cx.text_with("meet.people.transferTitle", &[("name", name.into())]);
            let lead = cx.text("meet.people.transferLead");
            let action = cx.text("meet.people.transfer");
            let (room, user) = (room.clone(), user.clone());
            let then = move |_: &mut Window, cx: &mut App| {
                room.update(cx, |room, cx| {
                    let input = HostDelegateInput {
                        meeting: room.meeting.ready().map(|meeting| meeting.id.clone()),
                        call: None,
                        user: user.clone(),
                        role: "host".to_owned(),
                    };
                    room.act::<HostDelegate>(input, cx);
                });
            };
            confirm(title, lead, action, false, then, window, cx);
        }
        Act::Remove => {
            let title = cx.text_with("meet.people.removeTitle", &[("name", name.into())]);
            let lead = cx.text("meet.people.removeLead");
            let action = cx.text("meet.people.remove");
            let room = room.clone();
            let then = move |_: &mut Window, cx: &mut App| {
                room.update(cx, |room, cx| {
                    let Some(call) = room.id().map(str::to_owned) else {
                        return;
                    };
                    let input = ParticipantRemoveInput {
                        call,
                        participant: participant.clone(),
                    };
                    room.act::<ParticipantRemove>(input, cx);
                });
            };
            confirm(title, lead, action, true, then, window, cx);
        }
    }
}

impl People {
    pub fn new(room: Entity<Room>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe(&room, |_, _, cx| cx.notify()).detach();
        let placeholder = cx.text("meet.people.search");
        let search = cx.new(|cx| InputState::new(window, cx).placeholder(placeholder));
        cx.observe(&search, |_, _, cx| cx.notify()).detach();
        Self { room, search }
    }

    fn face(person: &Participant, cx: &App) -> AnyElement {
        let user = &person.user;
        match &person.agent {
            Some(agent) => {
                let own = agent.face.as_ref().map(|face| people::Face {
                    shape: face.shape.clone(),
                    color: face.color.clone(),
                    eyes: face.eyes.clone(),
                });
                people::agent(&agent.of, user.name.clone(), own, "idle", 32.).into_any_element()
            }
            None => people::person(&user.id, user.name.clone(), user.picture.clone(), 32., cx)
                .into_any_element(),
        }
    }

    fn line(face: AnyElement, name: SharedString, under: Option<SharedString>, cx: &App) -> Div {
        row()
            .relative()
            .min_h(px(48.))
            .px(px(20.))
            .gap(px(12.))
            .child(face)
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .child(div().truncate().child(name))
                    .children(under.map(|under| quiet(under, cx).truncate())),
            )
    }

    fn head(title: SharedString, actions: Option<AnyElement>) -> Div {
        row()
            .h(px(36.))
            .px(px(20.))
            .justify_between()
            .child(div().font_weight(FontWeight::MEDIUM).child(title))
            .children(actions)
    }

    fn small(
        id: String,
        text: SharedString,
        first: bool,
        then: impl Fn(&mut App) + 'static,
    ) -> impl IntoElement {
        let button = Button::new(SharedString::from(id.clone())).label(text);
        let button = if first {
            button.primary()
        } else {
            button.outline()
        };
        div().relative().flex_none().child(
            button
                .h(px(28.))
                .on_click(move |_, _, cx| then(cx))
                .named(id),
        )
    }

    fn lower(&self, hands: Vec<Hand>, cx: &mut App) {
        self.room.update(cx, |room, cx| {
            if let Some(call) = room.id().map(str::to_owned) {
                room.act::<HandLower>(HandLowerInput { call, hands }, cx);
            }
        });
    }

    fn waiting(&self, waits: Vec<Participant>, cx: &mut Context<Self>) -> Div {
        let title = cx.text("meet.people.waiting");
        let lines = waits.into_iter().map(|person| {
            let (id, name) = (person.id.clone(), person.user.name.clone());
            let button = |yes: bool, text: &str| {
                let (room, id) = (self.room.clone(), id.clone());
                let verb = if yes { "admit" } else { "deny" };
                let then = move |cx: &mut App| admit(&room, id.clone(), yes, cx);
                Self::small(format!("{verb} {name}"), cx.text(text), yes, then)
            };
            let (no, yes) = (
                button(false, "meet.people.deny"),
                button(true, "meet.people.admit"),
            );
            Self::line(Self::face(&person, cx), name.clone().into(), None, cx)
                .child(row().gap(px(6.)).child(no).child(yes))
        });
        let lines: Vec<_> = lines.collect();
        column().child(Self::head(title, None)).children(lines)
    }

    fn hands(&self, raised: Vec<Participant>, hosts: bool, cx: &mut Context<Self>) -> Div {
        let hand = |person: &Participant| Hand {
            user: person.user.id.clone(),
            revision: person.hand_revision.unwrap_or_default(),
        };
        let all: Vec<_> = raised.iter().map(hand).collect();
        let lower_all = hosts.then(|| {
            Button::new("lower-all")
                .ghost()
                .label(cx.text("meet.people.lowerAll"))
                .on_click(cx.listener(move |people, _, _, cx| people.lower(all.clone(), cx)))
                .named("lower-all")
        });
        let lower_all = lower_all.map(|it| div().relative().child(it).into_any_element());
        let lines = raised.iter().map(|person| {
            let name = person.user.name.clone();
            let own = vec![hand(person)];
            let text = cx.text_with("meet.people.lowerHand", &[("name", (&name).into())]);
            let id = SharedString::from(format!("lower {name}"));
            Self::line(Self::face(person, cx), name.into(), None, cx).children(hosts.then(|| {
                div().relative().child(
                    icon_button(id.clone(), "back_hand-fill", text)
                        .on_click(
                            cx.listener(move |people, _, _, cx| people.lower(own.clone(), cx)),
                        )
                        .named(id),
                )
            }))
        });
        let lines: Vec<_> = lines.collect();
        column()
            .child(Self::head(cx.text("meet.people.hands"), lower_all))
            .children(lines)
    }

    /// What a host may do to somebody now, each only where the server lets them.
    fn acts(&self, person: &Participant, cx: &App) -> Vec<(Act, &'static str, &'static str)> {
        let room = self.room.read(cx);
        if person.id == room.you() || person.agent.as_ref().is_some_and(|agent| agent.hosting) {
            return vec![];
        }
        let sends = |source| {
            room.media
                .producers
                .iter()
                .any(|it| it.participant == person.id && it.source == source && !it.paused)
        };
        use ows_calls::contract::Source;
        let mut acts = vec![];
        if room.may("call.mute") {
            if sends(Source::Microphone) {
                acts.push((Act::Mute, "mic_off-fill", "meet.people.mute"));
            }
            if sends(Source::Camera) {
                acts.push((
                    Act::StopCamera,
                    "videocam_off-fill",
                    "meet.people.stopCamera",
                ));
            }
            if sends(Source::Screen) {
                acts.push((Act::StopScreen, "present_to_all", "meet.people.stopScreen"));
            }
        }
        let meeting = room.meeting.ready();
        let is_host = meeting.is_some_and(|meeting| meeting.you == "host");
        if is_host && person.agent.is_none() && person.role != "guest" {
            if person.role == "cohost" {
                acts.push((Act::RemoveCohost, "person", "meet.people.removeCohost"));
            } else {
                acts.push((Act::MakeCohost, "security", "meet.people.makeCohost"));
            }
            acts.push((Act::Transfer, "swap_horiz", "meet.people.transferTo"));
        }
        if room.may("call.remove") {
            acts.push((Act::Remove, "person_remove", "meet.people.removeFrom"));
        }
        acts
    }

    fn person(&self, person: &Participant, cx: &mut Context<Self>) -> Div {
        let room = self.room.read(cx);
        let paint = cx.paint();
        let you = person.id == room.you();
        let name: SharedString = if you {
            cx.text_with("meet.people.you", &[("name", (&person.user.name).into())])
        } else {
            person.user.name.clone().into()
        };
        let devices = person
            .endpoints
            .iter()
            .filter(|it| it.state != "left")
            .count();
        let agent = person.agent.as_ref();
        let mut under = vec![];
        match person.role.as_str() {
            "host" => under.push(cx.text("meet.people.host")),
            "cohost" => under.push(cx.text("meet.people.cohost")),
            "guest" => under.push(cx.text("meet.people.guest")),
            _ => {}
        }
        if let Some(owner) = agent.and_then(|agent| agent.for_name.as_ref()) {
            under.push(cx.text_with("meet.people.agentFor", &[("name", owner.into())]));
        }
        if person.stopped.audio {
            under.push(cx.text("meet.people.audioStopped"));
        }
        if devices > 1 {
            under.push(cx.text_with("meet.people.devices", &[("count", devices.into())]));
        }
        let under = under.join(" \u{b7} ");
        let under = (!under.is_empty()).then(|| under.into());
        let talks = room.talks(&person.id);
        let speaks = room.speaking.contains(&person.id);
        let acts = self.acts(person, cx);
        let shown = person.user.name.clone();
        let (of, room) = (person.clone(), self.room.clone());
        Self::line(Self::face(person, cx), name, under, cx)
            .children(talks.map(|on| {
                let (icon, ink) = match (on, speaks) {
                    (true, true) => ("mic-fill", paint.primary),
                    (true, false) => ("mic", paint.on_surface_variant),
                    (false, _) => ("mic_off-fill", paint.on_surface_variant),
                };
                symbol(icon).size(px(20.)).text_color(ink)
            }))
            .children((!acts.is_empty()).then(|| {
                let label = cx.text_with("meet.people.actions", &[("name", (&shown).into())]);
                let id = SharedString::from(format!("actions {shown}"));
                div()
                    .relative()
                    .child(icon_button(id.clone(), "more_vert", label).dropdown_menu(
                        move |menu, _, cx| {
                            acts.iter().fold(menu, |menu, (act, icon, text)| {
                                let (act, room, of) = (*act, room.clone(), of.clone());
                                let id = format!("act {}", text.rsplit('.').next().unwrap_or(text));
                                menu.item(menu_item(id, icon, cx.text(text)).on_click(
                                    move |_, window, cx| self::act(&room, act, &of, window, cx),
                                ))
                            })
                        },
                    ))
                    .named(id)
            }))
            .named(format!("person {shown}"))
    }
}

impl Render for People {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let room = self.room.read(cx);
        let hosts = room.hosts();
        let waits: Vec<_> = room.waiting().filter(|_| hosts).cloned().collect();
        let all: Vec<_> = room.people().cloned().collect();
        let mut raised: Vec<_> = all.iter().filter(|it| it.hand.is_some()).cloned().collect();
        // Whoever raised it first is asked first.
        raised.sort_by_key(|person| person.hand);
        let rung = room.roster.iter().flat_map(|roster| &roster.invitations);
        let rung: Vec<_> = rung
            .filter(|it| it.state == "offered")
            .map(|it| (it.invitee.id.clone(), it.invitee.name.clone()))
            .collect();
        let wanted = self.search.read(cx).value().trim().to_lowercase();
        let found: Vec<_> = all
            .iter()
            .filter(|it| it.user.name.to_lowercase().contains(&wanted))
            .collect();
        let count = super::tiles::count(all.len(), room.complete);
        let title = cx.text_with("meet.people.inCall", &[("count", count.into())]);
        let nobody = found.is_empty();
        let lines: Vec<_> = found.into_iter().map(|it| self.person(it, cx)).collect();
        let rung: Vec<_> = rung
            .into_iter()
            .map(|(id, name)| {
                let face = people::person(&id, name.clone(), None, 32., cx).into_any_element();
                let under = Some(cx.text("meet.people.ringing"));
                Self::line(face, name.into(), under, cx)
            })
            .collect();
        div().size_full().overflow_y_scrollbar().child(
            column()
                .pb(px(16.))
                .gap(px(12.))
                .child(
                    div()
                        .relative()
                        .px(px(20.))
                        .child(
                            Input::new(&self.search)
                                .prefix(symbol("search").size(px(18.)))
                                .cleanable(true),
                        )
                        .named("search-people"),
                )
                .children((!waits.is_empty()).then(|| self.waiting(waits, cx)))
                .children((!raised.is_empty()).then(|| self.hands(raised, hosts, cx)))
                .child(
                    column()
                        .child(Self::head(title, None))
                        .children(lines)
                        .children(
                            nobody.then(|| quiet(cx.text("meet.people.noMatches"), cx).px(px(20.))),
                        ),
                )
                .children((!rung.is_empty()).then(|| {
                    column()
                        .child(Self::head(cx.text("meet.people.invited"), None))
                        .children(rung)
                })),
        )
    }
}
