//! Who a meeting is for: its host, those who host it together, those invited, and what the host may do about each.

use super::Detail;
use crate::page::{meetings::hosts, names::chip as person_chip, parts::section};
use gpui::{
    AnyElement, Context, Div, InteractiveElement, IntoElement, ParentElement, SharedString, Styled,
    Window, div, px,
};
use gpui_component::menu::DropdownMenu;
use ows_api::meet::{HostDelegate, HostDelegateInput, meeting_get::Meeting};
use ows_ui::{
    Calls, Named, Words, Workspace,
    parts::{column, confirm, icon_button, menu_item, quiet, row, toast_problem},
};

impl Detail {
    /// Adds the ones that were just picked. A meeting in the calendar gets its people there.
    pub(super) fn invite(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let picked = self.invites.read(cx).ids();
        let Some(meeting) = self.meeting.ready().filter(|_| !picked.is_empty()) else {
            return;
        };
        let mut invitees = meeting.invitees.clone();
        invitees.extend(picked);
        self.invites
            .update(cx, |invites, cx| invites.clear(window, cx));
        self.change(|input| input.invitees = Some(invitees), window, cx);
    }

    fn delegate(
        &mut self,
        user: String,
        role: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let input = HostDelegateInput {
            meeting: Some(self.id.clone()),
            call: None,
            user,
            role: role.into(),
        };
        cx.call_in::<HostDelegate>(window, input, |this, answer, window, cx| match answer {
            Ok(answer) => this.changed(answer.meeting, cx),
            Err(error) => toast_problem(&error, window, cx),
        });
    }

    fn uninvite(&mut self, user: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(meeting) = self.meeting.ready() else {
            return;
        };
        let left = meeting.invitees.iter().filter(|one| *one != user);
        let left = left.cloned().collect();
        self.change(|input| input.invitees = Some(left), window, cx);
    }

    pub(super) fn draw_people(&self, meeting: &Meeting, cx: &mut Context<Self>) -> Div {
        let host = meeting.host.id.clone().unwrap_or_default();
        let mut rows = vec![self.draw_person(meeting, &host, "meet.role.host", cx)];
        for id in meeting.cohosts.iter().filter(|id| **id != host) {
            rows.push(self.draw_person(meeting, id, "meet.role.cohost", cx));
        }
        let invited = meeting.invitees.iter();
        for id in invited.filter(|id| **id != host && !meeting.cohosts.contains(id)) {
            rows.push(self.draw_person(meeting, id, "meet.people.invited", cx));
        }
        let adds = (hosts(meeting) && meeting.calendar_event_id.is_none()).then(|| {
            div()
                .relative()
                .child(self.invites.clone())
                .named("invite-people")
        });
        column()
            .gap(px(6.))
            .child(section(cx.text("meet.panel.people")))
            .children(rows)
            .children(adds)
    }

    fn draw_person(
        &self,
        meeting: &Meeting,
        id: &str,
        role: &'static str,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let name = self.names.read(cx).name(id, cx);
        let me = Workspace::of(cx).me.user.id == id;
        let leads = meeting.you == "host" && !me;
        let may_remove =
            hosts(meeting) && meeting.calendar_event_id.is_none() && role == "meet.people.invited";
        let menu = (leads || may_remove)
            .then(|| self.draw_choices(id.to_owned(), name.clone(), role, leads, may_remove, cx));
        row()
            .id(SharedString::from(id.to_owned()))
            .h(px(32.))
            .gap(px(8.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(person_chip(&self.names, id, cx)),
            )
            .child(quiet(cx.text(role), cx))
            .children(menu)
            .into_any_element()
    }

    fn draw_choices(
        &self,
        id: String,
        name: SharedString,
        role: &'static str,
        leads: bool,
        may_remove: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let this = cx.entity();
        let label = cx.text_with("meet.people.actions", &[("name", name.to_string().into())]);
        let shown = name.clone();
        div().relative().named(format!("person {shown}")).child(
            icon_button("choices", "more_vert", label).dropdown_menu(move |mut menu, _, cx| {
                if leads {
                    let cohost = role == "meet.role.cohost";
                    let (icon, words, next) = if cohost {
                        ("person_remove", "meet.people.removeCohost", "participant")
                    } else {
                        ("supervisor_account", "meet.people.makeCohost", "cohost")
                    };
                    let (user, detail) = (id.clone(), this.clone());
                    menu = menu.item(menu_item("cohost", icon, cx.text(words)).on_click(
                        move |_, window, cx| {
                            detail.update(cx, |this, cx| {
                                this.delegate(user.clone(), next, window, cx);
                            });
                        },
                    ));
                    let (user, detail, name) = (id.clone(), this.clone(), name.clone());
                    menu = menu.item(
                        menu_item(
                            "transfer",
                            "swap_horiz",
                            cx.text("meet.people.transferHost"),
                        )
                        .on_click(move |_, window, cx| {
                            let (user, detail) = (user.clone(), detail.clone());
                            confirm(
                                cx.text("meet.people.transferHost"),
                                cx.text_with(
                                    "meet.detail.transferLead",
                                    &[("name", name.to_string().into())],
                                ),
                                cx.text("meet.people.transferHost"),
                                false,
                                move |window, cx| {
                                    detail.update(cx, |this, cx| {
                                        this.delegate(user.clone(), "host", window, cx);
                                    });
                                },
                                window,
                                cx,
                            );
                        }),
                    );
                }
                if may_remove {
                    let (user, detail) = (id.clone(), this.clone());
                    menu = menu.item(
                        menu_item("uninvite", "close", cx.text("meet.detail.uninvite")).on_click(
                            move |_, window, cx| {
                                detail.update(cx, |this, cx| this.uninvite(&user, window, cx));
                            },
                        ),
                    );
                }
                menu
            }),
        )
    }
}
