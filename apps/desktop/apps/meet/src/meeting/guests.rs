//! People from outside: a link they join by without an account, and invitations to single addresses.

use crate::page::parts::{copy, link, section};
use gpui::{
    AppContext, ClipboardItem, Context, Entity, InteractiveElement, IntoElement, ParentElement,
    Render, Styled, Subscription, Window, div, px,
};
use gpui_component::{
    Disableable,
    button::Button,
    input::{Input, InputEvent, InputState},
};
use ows_api::meet::{
    ExternalInvite, ExternalInviteInput, ExternalRevoke, ExternalRevokeInput, GuestlinkCreate,
    GuestlinkCreateInput, GuestlinkCreateOutput, GuestlinkRevoke, GuestlinkRevokeInput,
    external_invite::Invite, meeting_get::Meeting,
};
use ows_ui::{
    Calls, Named, Paints, When, Words,
    parts::{column, confirm, field, icon_button, quiet, row, symbol, toast, toast_problem},
    pick::choice_button,
};

/// The link guests join by. Its passcode is told once, when the link is made: whoever needs it again makes a new one.
pub struct GuestLink {
    meeting: String,
    available: bool,
    open_allowed: bool,
    /// What the link in force asks for, where there is one.
    active: Option<String>,
    mode: String,
    made: Option<GuestlinkCreateOutput>,
    busy: bool,
}

impl GuestLink {
    pub fn new(meeting: &Meeting, _: &mut Context<Self>) -> Self {
        let mut this = Self {
            meeting: meeting.id.clone(),
            available: false,
            open_allowed: false,
            active: None,
            mode: "password".into(),
            made: None,
            busy: false,
        };
        this.set(meeting);
        this
    }

    pub fn take(&mut self, meeting: &Meeting, cx: &mut Context<Self>) {
        let now = meeting
            .guest_link
            .as_ref()
            .and_then(|link| link.mode.clone());
        if now != self.active {
            self.set(meeting);
            self.made = self
                .made
                .take()
                .filter(|made| now.as_ref() == Some(&made.mode));
        }
        cx.notify();
    }

    fn set(&mut self, meeting: &Meeting) {
        let Some(link) = &meeting.guest_link else {
            return;
        };
        (self.available, self.open_allowed) = (link.available, link.open_allowed);
        self.active = link.mode.clone();
        let kept = link.mode.clone();
        let kept = kept.filter(|mode| mode != "open" || link.open_allowed);
        self.mode = kept.unwrap_or("password".into());
    }

    fn make(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.busy = true;
        let input = GuestlinkCreateInput {
            meeting: self.meeting.clone(),
            mode: Some(self.mode.clone()),
        };
        cx.call_in::<GuestlinkCreate>(window, input, |this, answer, window, cx| {
            this.busy = false;
            match answer {
                Ok(made) => {
                    let mut text = made.link.clone();
                    if let Some(password) = &made.password {
                        let password = [("password", password.into())];
                        text = format!(
                            "{text}\n{}",
                            cx.text_with("meet.visitor.passcode", &password)
                        );
                    }
                    cx.write_to_clipboard(ClipboardItem::new_string(text));
                    toast(cx.text("meet.visitor.copied"), window, cx);
                    this.active = Some(made.mode.clone());
                    this.made = Some(made);
                }
                Err(error) => toast_problem(&error, window, cx),
            }
        });
        cx.notify();
    }

    fn revoke(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let input = GuestlinkRevokeInput {
            meeting: self.meeting.clone(),
        };
        cx.call_in::<GuestlinkRevoke>(window, input, |this, answer, window, cx| match answer {
            Ok(_) => {
                (this.made, this.active) = (None, None);
                this.mode = "password".into();
                toast(cx.text("meet.visitor.revoked"), window, cx);
            }
            Err(error) => toast_problem(&error, window, cx),
        });
    }

    fn draw_revoke(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let this = cx.entity();
        Button::new("revoke-link")
            .outline()
            .label(cx.text("meet.visitor.revoke"))
            .on_click(move |_, window, cx| {
                let this = this.clone();
                confirm(
                    cx.text("meet.visitor.revoke"),
                    cx.text("meet.visitor.revokeHint"),
                    cx.text("meet.visitor.confirm"),
                    true,
                    move |window, cx| this.update(cx, |this, cx| this.revoke(window, cx)),
                    window,
                    cx,
                );
            })
            .named("revoke-link")
    }
}

impl Render for GuestLink {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.available && self.active.is_none() {
            return div();
        }
        let this = cx.entity();
        let modes = ["password", "approval", "open"].into_iter();
        let modes = modes.filter(|mode| *mode != "open" || self.open_allowed);
        let modes: Vec<_> = modes
            .map(|mode| (mode.to_owned(), cx.text(&format!("meet.visitor.{mode}"))))
            .collect();
        let replaces = self
            .active
            .as_ref()
            .is_some_and(|active| *active != self.mode);
        let hint = cx.text(&format!("meet.visitor.{}Hint", self.mode));
        let made = self.made.as_ref().map(|made| {
            let password = made.password.as_ref().map(|password| {
                cx.text_with("meet.visitor.passcode", &[("password", password.into())])
            });
            let until = [("time", cx.long(made.expires_at).to_string().into())];
            let address = made.link.clone();
            column()
                .relative()
                .gap(px(4.))
                .p(px(10.))
                .rounded(px(8.))
                .bg(cx.paint().surface_container)
                .child(
                    link(
                        "guest-link",
                        made.link.clone(),
                        move |_, window, cx| copy(address.clone(), window, cx),
                        cx,
                    )
                    .truncate(),
                )
                .children(password)
                .child(quiet(cx.text_with("meet.visitor.expiry", &until), cx))
                .named("made-link")
        });
        let label = if replaces {
            "meet.visitor.replace"
        } else {
            "meet.visitor.copy"
        };
        let makes = self.available.then(|| {
            column()
                .gap(px(8.))
                .child(div().flex().child(choice_button(
                    "guest-mode",
                    &self.mode,
                    modes,
                    move |mode, _, cx| {
                        this.update(cx, |this, cx| {
                            this.mode = mode;
                            cx.notify();
                        });
                    },
                )))
                .child(quiet(hint, cx))
                .children(replaces.then(|| quiet(cx.text("meet.visitor.replaceHint"), cx)))
        });
        column()
            .gap(px(8.))
            .child(section(cx.text("meet.visitor.title")))
            .children(makes)
            .children(made)
            .child(
                row()
                    .gap(px(8.))
                    .children(self.available.then(|| {
                        Button::new("copy-guest")
                            .outline()
                            .label(cx.text(label))
                            .loading(self.busy)
                            .on_click(cx.listener(|this, _, window, cx| this.make(window, cx)))
                            .named("copy-guest")
                    }))
                    .children(self.active.is_some().then(|| self.draw_revoke(cx))),
            )
    }
}

/// Invitations to people outside the organization, by their address.
pub struct External {
    meeting: String,
    allowed: bool,
    passcodes: bool,
    invited: Vec<Invite>,
    email: Entity<InputState>,
    busy: bool,
    _entered: Subscription,
}

impl External {
    pub fn new(meeting: &Meeting, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let hint = cx.text("meet.people.externalEmailPlaceholder");
        let email = cx.new(|cx| InputState::new(window, cx).placeholder(hint));
        let entered = cx.subscribe_in(&email, window, |this, _, event, window, cx| match event {
            InputEvent::PressEnter { .. } => this.invite(window, cx),
            InputEvent::Change => cx.notify(),
            _ => {}
        });
        let mut this = Self {
            meeting: meeting.id.clone(),
            allowed: false,
            passcodes: false,
            invited: vec![],
            email,
            busy: false,
            _entered: entered,
        };
        this.take(meeting, cx);
        this
    }

    pub fn take(&mut self, meeting: &Meeting, cx: &mut Context<Self>) {
        self.allowed = meeting.guests;
        self.passcodes = meeting.guest_passcodes == Some(true);
        self.invited = meeting.external_invitees.clone().unwrap_or_default();
        cx.notify();
    }

    fn invite(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let email = self.email.read(cx).value().trim().to_owned();
        if !email.contains('@') || self.busy {
            return;
        }
        self.busy = true;
        let input = ExternalInviteInput {
            meeting: self.meeting.clone(),
            email,
            send_passcode: self.passcodes.then_some(true),
            name: None,
        };
        cx.call_in::<ExternalInvite>(window, input, |this, answer, window, cx| {
            this.busy = false;
            match answer {
                Ok(answer) => {
                    this.email
                        .update(cx, |email, cx| email.set_value("", window, cx));
                    this.take(&answer.meeting, cx);
                }
                Err(error) => toast_problem(&error, window, cx),
            }
        });
        cx.notify();
    }

    fn revoke(&mut self, email: String, window: &mut Window, cx: &mut Context<Self>) {
        let input = ExternalRevokeInput {
            meeting: self.meeting.clone(),
            email,
        };
        cx.call_in::<ExternalRevoke>(window, input, |this, answer, window, cx| match answer {
            Ok(answer) => this.take(&answer.meeting, cx),
            Err(error) => toast_problem(&error, window, cx),
        });
    }
}

impl Render for External {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.allowed && self.invited.is_empty() {
            return div();
        }
        let invited: Vec<_> = self
            .invited
            .iter()
            .map(|invite| {
                let email = invite.email.clone();
                let label =
                    cx.text_with("meet.people.revokeExternal", &[("email", (&email).into())]);
                let name = invite.name.clone().unwrap_or(email.clone());
                row()
                    .id(gpui::SharedString::from(email.clone()))
                    .gap(px(8.))
                    .child(symbol("mail").size(px(18.)))
                    .child(div().flex_1().min_w_0().truncate().child(name))
                    .child(
                        icon_button("revoke", "close", label)
                            .on_click(cx.listener({
                                let email = email.clone();
                                move |this, _, window, cx| {
                                    this.revoke(email.clone(), window, cx);
                                }
                            }))
                            .named(format!("revoke {email}")),
                    )
            })
            .collect();
        let valid = self.email.read(cx).value().contains('@');
        let invites = self.allowed.then(|| {
            row()
                .gap(px(8.))
                .child(
                    div()
                        .relative()
                        .flex_1()
                        .min_w_0()
                        .child(Input::new(&self.email))
                        .named("external"),
                )
                .child(
                    Button::new("invite-external")
                        .outline()
                        .label(cx.text("meet.people.inviteSend"))
                        .loading(self.busy)
                        .disabled(!valid)
                        .on_click(cx.listener(|this, _, window, cx| this.invite(window, cx)))
                        .named("invite-external"),
                )
        });
        let hint = if self.passcodes {
            "meet.guest.emailNotice"
        } else {
            "meet.guest.accountNotice"
        };
        let hint = self.allowed.then(|| quiet(cx.text(hint), cx));
        let body = column().gap(px(8.)).children(invited).children(invites);
        field(
            cx.text("meet.people.inviteExternal"),
            body.children(hint),
            cx,
        )
    }
}
