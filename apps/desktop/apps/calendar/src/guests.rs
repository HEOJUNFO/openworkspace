//! The guests of an event: who they are to the server when it is written, and who comes when it is read.

use crate::{
    details::Details,
    form::{Form, GOOGLE_GUEST},
    times::line,
};
use gpui::{Context, Div, Window, div, prelude::*, px};
use gpui_component::{
    Disableable, Selectable, Sizable,
    button::{Button, ButtonVariants},
    input::Textarea,
};
use ows_api::{
    calendar::event_get::Event,
    contacts::{
        AddressbookResolve, AddressbookResolveInput, AddressbookSearch, AddressbookSearchInput,
    },
};
use ows_ui::{
    Calls, Named, Paints, Words, Workspace,
    parts::{chip, column, quiet, row, symbol},
    people::person,
    pick::Someone,
};

impl Form {
    /// Guests who are members of the organization, by id and name.
    pub(crate) fn people(&self, cx: &gpui::App) -> Vec<(String, String)> {
        let chosen = self.guests.read(cx).chosen().iter();
        chosen
            .filter(|one| matches!(one.kind.as_str(), "person" | "agent"))
            .map(|one| (one.id.clone(), one.name.clone()))
            .collect()
    }
    /// The guests as the server takes them: members, groups and agents by id, and others by their address.
    pub(crate) fn invited(&self, cx: &gpui::App) -> (Vec<String>, Vec<String>) {
        let google = self.calendar.starts_with("google-");
        let (mut guests, mut outside) = (vec![], vec![]);
        for one in self.guests.read(cx).chosen() {
            match one.kind.as_str() {
                "group" if one.id.starts_with("group:") => guests.push(one.id.clone()),
                "group" => guests.push(format!("group:{}", one.id)),
                "address" if google => guests.push(format!("{GOOGLE_GUEST}{}", one.id)),
                "address" => outside.push(one.id.clone()),
                _ => guests.push(one.id.clone()),
            }
        }
        (guests, outside)
    }

    /// A label becomes its members. A contact and an address become the member who has it, and stay an address where
    /// nobody has.
    pub(crate) fn settle_guests(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let people = self.people(cx);
        self.words.update(cx, |words, _| words.name(people));
        let open: Vec<_> = self
            .guests
            .read(cx)
            .chosen()
            .iter()
            .filter(|one| {
                one.kind == "label"
                    || (one.kind == "address" && one.source.is_empty())
                    || (one.kind == "person" && !matches!(one.source.as_str(), "" | "directory"))
            })
            .cloned()
            .collect();
        for one in open {
            let mut addresses: Vec<_> = one.email.iter().cloned().collect();
            if addresses.is_empty() && one.kind != "label" {
                self.problem = Some(cx.text("calendar.noSuchPerson"));
            }
            addresses.dedup();
            let (members, asked) = (one.members.clone(), one.clone());
            cx.work_in(
                window,
                move |api| {
                    let find = |text: &str| {
                        let input = AddressbookSearchInput {
                            query: Some(text.to_owned()),
                            sources: Some(vec!["directory".into()]),
                            kinds: Some(vec!["person".into()]),
                            limit: Some(8),
                            ..Default::default()
                        };
                        let answer = api.call::<AddressbookSearch>(&input);
                        answer.map(|answer| answer.results).unwrap_or_default()
                    };
                    let mut found: Vec<Someone> = vec![];
                    if !members.is_empty() {
                        let input = AddressbookResolveInput {
                            ids: Some(members.clone()),
                            emails: None,
                        };
                        let known = api.call::<AddressbookResolve>(&input);
                        let known = known.map(|known| known.entries).unwrap_or_default();
                        found.extend(members.iter().map(|id| {
                            let known = known.iter().find(|one| one.id == *id);
                            let name = known.map_or(id, |one| &one.name);
                            Someone {
                                picture: known.and_then(|one| one.picture.clone()),
                                ..Someone::person(id, name)
                            }
                        }));
                    }
                    for address in &addresses {
                        let same = |other: &Option<String>| {
                            other
                                .as_ref()
                                .is_some_and(|other| other.eq_ignore_ascii_case(address))
                        };
                        let known = find(address).into_iter().find(|other| same(&other.email));
                        found.extend(known.map(Someone::from));
                    }
                    found
                },
                move |this, mut found, window, cx| {
                    if found.is_empty()
                        && let Some(address) = asked.email.clone()
                    {
                        found.push(Someone {
                            kind: "address".into(),
                            id: address.to_lowercase(),
                            name: asked.name.clone(),
                            email: Some(address),
                            source: "address".into(),
                            ..Default::default()
                        });
                    }
                    this.guests.update(cx, |guests, cx| {
                        let mut chosen = guests.chosen().to_vec();
                        let at = chosen.iter().position(|one| one.id == asked.id);
                        let Some(at) = at else { return };
                        chosen.remove(at);
                        for one in found {
                            if !chosen.iter().any(|other| other.id == one.id) {
                                chosen.push(one);
                            }
                        }
                        guests.set(chosen, cx);
                    });
                    this.settle_names(cx);
                    this.follow_times(window, cx);
                },
            );
        }
    }
    pub(crate) fn settle_names(&mut self, cx: &mut Context<Self>) {
        let people = self.people(cx);
        self.words.update(cx, |words, _| words.name(people));
    }
}

impl Details {
    pub(crate) fn draw_guests(&self, event: &Event, cx: &mut Context<Self>) -> Option<Div> {
        let guests = self.guests();
        let outside = event.external_attendees.clone().unwrap_or_default();
        let count = guests.len() + outside.len();
        if count == 0 {
            return None;
        }
        let paint = cx.paint();
        let rows: Vec<_> = guests
            .iter()
            .map(|one| {
                let name = one.name.clone().unwrap_or_else(|| one.id.clone());
                let given = self.response_of(&one.id);
                let response = given.map(|one| one.response.as_str());
                let mark = match response {
                    Some("accepted") => Some(("check", paint.success)),
                    Some("declined") => Some(("close", paint.error)),
                    _ => None,
                };
                let said = match response {
                    None => cx.text("calendar.rsvpPending"),
                    Some("agent") => given
                        .and_then(|one| one.label.clone())
                        .map_or_else(|| cx.text("calendar.agent.attendingLabel"), Into::into),
                    Some(response) => cx.text(&format!("calendar.response.{response}")),
                };
                let note = given.and_then(|one| one.decline_message.clone());
                row()
                    .relative()
                    .gap(px(10.))
                    .py(px(3.))
                    .child(
                        div()
                            .relative()
                            .child(person(&one.id, name.clone(), one.picture.clone(), 28., cx))
                            .children(mark.map(|(icon, ink)| {
                                row()
                                    .absolute()
                                    .right(px(-4.))
                                    .bottom(px(-3.))
                                    .size(px(15.))
                                    .justify_center()
                                    .rounded_full()
                                    .bg(ink)
                                    .text_color(paint.surface)
                                    .child(symbol(icon).size(px(11.)))
                            })),
                    )
                    .child(
                        column()
                            .flex_1()
                            .min_w_0()
                            .child(div().truncate().child(name.clone()))
                            .child(
                                row()
                                    .gap(px(6.))
                                    .children((response == Some("agent")).then(|| {
                                        chip(
                                            cx.text("calendar.agent.badge"),
                                            paint.tertiary_container,
                                            paint.on_surface,
                                        )
                                    }))
                                    .child(quiet(said, cx).flex_1().min_w_0()),
                            )
                            .children(note.map(|note| quiet(note, cx))),
                    )
                    .named(format!("guest {name}"))
            })
            .collect();
        let addresses = outside.into_iter().map(|address| {
            row()
                .relative()
                .gap(px(10.))
                .py(px(3.))
                .child(symbol("mail").flex_none().size(px(20.)))
                .child(div().flex_1().min_w_0().child(address.clone()))
                .named(format!("outside {address}"))
        });
        let count = cx.text_with("calendar.guestCount", &[("count", count.into())]);
        let body = column()
            .gap(px(2.))
            .child(div().child(count))
            .children(rows)
            .children(addresses);
        Some(line("group", body, cx))
    }

    pub(crate) fn draw_rooms(&self, event: &Event, cx: &Context<Self>) -> Option<Div> {
        let rooms = event.resources.as_ref().filter(|rooms| !rooms.is_empty())?;
        let paint = cx.paint();
        let rooms: Vec<_> = rooms
            .iter()
            .map(|room| {
                let mut name = vec![room.name.clone()];
                name.extend(room.building_name.clone());
                name.extend(room.floor.clone());
                let ink = if room.status == "accepted" {
                    paint.success
                } else {
                    paint.error
                };
                let status = cx.text(&format!("calendar.resource.status.{}", room.status));
                row()
                    .gap(px(8.))
                    .child(div().min_w_0().child(name.join(" · ")))
                    .child(
                        div()
                            .flex_none()
                            .text_size(px(12.))
                            .text_color(ink)
                            .child(status),
                    )
            })
            .collect();
        Some(line("apartment", column().gap(px(4.)).children(rooms), cx))
    }

    /// The question whether they take part, for whom is invited.
    pub(crate) fn draw_answer(&self, cx: &mut Context<Self>) -> Option<Div> {
        if self.shown.it.invited != Some(true) {
            return None;
        }
        let paint = cx.paint();
        let workspace = Workspace::of(cx);
        let role = workspace.me.workspace.as_ref().map(|one| one.role.as_str());
        let denied = if role == Some("guest") {
            Some("calendar.agent.guestDisabled")
        } else {
            let event = self.event.ready();
            let off = event.is_some_and(|event| event.allow_attending_agents == Some(false));
            off.then_some("calendar.agent.hostDisabled")
        };
        let answers = ["accepted", "declined", "tentative", "agent"].map(|choice| {
            let on = self.answer.as_deref() == Some(choice);
            Button::new(choice)
                .map(|button| {
                    if on {
                        button.primary()
                    } else {
                        button.outline()
                    }
                })
                .small()
                .selected(on)
                .disabled(self.sending || (choice == "agent" && denied.is_some()))
                .label(cx.text(&format!("calendar.response.{choice}")))
                .on_click(cx.listener(move |this, _, window, cx| this.answer(choice, window, cx)))
                .named(format!("answer {choice}"))
        });
        let agent = self.answer.as_deref() == Some("agent") && denied.is_none();
        let update = agent.then(|| {
            column()
                .gap(px(8.))
                .child(cx.text("calendar.agent.updateLabel"))
                .child(
                    div()
                        .relative()
                        .child(Textarea::new(&self.update))
                        .named("agent-update"),
                )
                .child(quiet(cx.text("calendar.agent.updateHint"), cx))
                .child(
                    row()
                        .justify_end()
                        .gap(px(8.))
                        .children(self.update_kept.then(|| {
                            div()
                                .flex_1()
                                .child(quiet(cx.text("calendar.agent.saved"), cx))
                        }))
                        .child(
                            Button::new("save-update")
                                .primary()
                                .small()
                                .loading(self.sending)
                                .label(cx.text("calendar.agent.saveUpdate"))
                                .on_click(
                                    cx.listener(|this, _, window, cx| this.save_update(window, cx)),
                                )
                                .named("save-update"),
                        ),
                )
        });
        Some(
            column()
                .relative()
                .flex_none()
                .gap(px(10.))
                .px(px(20.))
                .py(px(12.))
                .border_t_1()
                .border_color(paint.outline_variant)
                .child(
                    row()
                        .flex_wrap()
                        .gap(px(8.))
                        .child(div().pr(px(6.)).child(cx.text("calendar.going")))
                        .children(answers),
                )
                .children(denied.map(|id| quiet(cx.text(id), cx)))
                .children(update)
                .named("answer"),
        )
    }
}
