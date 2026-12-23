//! What another mail program needs to reach the mailbox, with a password of its own, and the mailbox's other addresses.

use super::wrong;
use crate::known::{Alias, Way};
use gpui::{
    AppContext, ClipboardItem, Context, Div, Entity, IntoElement, Render, SharedString, Window,
    div, prelude::*, px,
};
use gpui_component::{
    ActiveTheme, Disableable, Sizable,
    button::{Button, ButtonVariants},
    input::{Input, InputEvent, InputState},
    scroll::ScrollableElement,
};
use ows_api::mail::{
    AccessPolicyGet, AccessPolicyGetInput, AccessPolicyGetOutput, AliasList, AliasListInput,
    AppPasswordCreate, AppPasswordCreateInput, AppPasswordList, AppPasswordListInput,
    AppPasswordRevoke, AppPasswordRevokeInput,
};
use ows_ui::{
    Calls, Loaded, Named, Paints, Words,
    parts::{chip, column, failed, field, quiet, row, waiting},
};

pub struct Access {
    mailbox: String,
    policy: Loaded<AccessPolicyGetOutput>,
    /// The passwords of other programs: their ids, names and beginnings.
    passwords: Vec<(String, String, String)>,
    name: Entity<InputState>,
    busy: bool,
    /// A new password. The server shows it once, and it is gone when the dialog closes.
    secret: Option<String>,
    copied: bool,
    problem: Option<SharedString>,
    _typed: gpui::Subscription,
}
impl Access {
    pub fn new(mailbox: String, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let hint = cx.text("mail.access.appPasswords.namePlaceholder");
        let name = cx.new(|cx| InputState::new(window, cx).placeholder(hint));
        let typed = cx.subscribe_in(&name, window, |this, _, event, window, cx| match event {
            InputEvent::PressEnter { .. } => this.create(window, cx),
            _ => cx.notify(),
        });
        let this = Self {
            mailbox,
            policy: Loaded::Waiting,
            passwords: vec![],
            name,
            busy: false,
            secret: None,
            copied: false,
            problem: None,
            _typed: typed,
        };
        this.read(cx);
        this
    }
    fn read(&self, cx: &mut Context<Self>) {
        let input = AccessPolicyGetInput {
            mailbox: Some(self.mailbox.clone()),
            ..Default::default()
        };
        cx.call::<AccessPolicyGet>(input, |this, answer, cx| {
            this.policy.take(answer);
            cx.notify();
        });
        cx.call::<AppPasswordList>(AppPasswordListInput {}, |this, answer, cx| {
            if let Ok(answer) = answer {
                let all = answer.into_iter();
                this.passwords = all.map(|one| (one.id, one.name, one.prefix)).collect();
                cx.notify();
            }
        });
    }
    fn create(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.name.read(cx).value().trim().to_owned();
        if name.is_empty() || self.busy {
            return;
        }
        self.busy = true;
        self.copied = false;
        self.problem = None;
        let input = AppPasswordCreateInput { name };
        cx.call_in::<AppPasswordCreate>(window, input, |this, answer, window, cx| {
            this.busy = false;
            match answer {
                Ok(made) => {
                    let one = made.app_password;
                    this.passwords.insert(0, (one.id, one.name, one.prefix));
                    this.secret = Some(made.secret);
                    this.name
                        .update(cx, |name, cx| name.set_value("", window, cx));
                }
                Err(error) => this.problem = Some(cx.problem(&error)),
            }
            cx.notify();
        });
        cx.notify();
    }
    fn revoke(&mut self, id: String, cx: &mut Context<Self>) {
        self.busy = true;
        self.problem = None;
        let input = AppPasswordRevokeInput { id: id.clone() };
        cx.call::<AppPasswordRevoke>(input, move |this, answer, cx| {
            this.busy = false;
            match answer {
                Ok(_) => this.passwords.retain(|one| one.0 != id),
                Err(error) => this.problem = Some(cx.problem(&error)),
            }
            cx.notify();
        });
        cx.notify();
    }

    fn part(&self, title: &str, on: Option<bool>, cx: &Context<Self>) -> Div {
        let paint = cx.paint();
        let state = on.map(|on| {
            if on {
                let ground = paint.success_container;
                chip(
                    cx.text("mail.access.enabled"),
                    ground,
                    paint.on_success_container,
                )
            } else {
                let ground = paint.surface_container_high;
                chip(
                    cx.text("mail.access.disabled"),
                    ground,
                    paint.on_surface_variant,
                )
            }
        });
        let title = div()
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .child(cx.text(title));
        column()
            .gap(px(6.))
            .p(px(12.))
            .rounded(px(8.))
            .bg(paint.surface_container)
            .child(row().gap(px(8.)).child(title).children(state))
    }
    fn lines(
        &self,
        host: &Option<String>,
        port: i64,
        security: &str,
        user: &str,
        cx: &Context<Self>,
    ) -> Div {
        let host = host.clone().map(SharedString::from);
        let host = host.unwrap_or_else(|| cx.text("mail.access.hostNotSet"));
        let lines = [
            ("mail.add.host", host),
            ("mail.add.port", port.to_string().into()),
            ("mail.add.security", security.to_uppercase().into()),
            ("mail.add.user", user.to_owned().into()),
        ];
        column().children(lines.map(|(label, value)| {
            row()
                .gap(px(8.))
                .child(
                    div()
                        .w(px(100.))
                        .flex_none()
                        .child(quiet(cx.text(label), cx)),
                )
                .child(div().min_w_0().child(value))
        }))
    }
    fn draw_way(&self, title: &str, way: &Way, shut: &str, cx: &Context<Self>) -> Div {
        let part = self.part(title, Some(way.enabled), cx);
        let user = way.username.as_deref().unwrap_or(&self.mailbox);
        // The server's reason is a code and its guidance English only: both say what stands here in the person's words.
        if way.enabled {
            part.child(self.lines(&way.host, way.port, &way.security, user, cx))
        } else {
            part.child(cx.text(shut))
        }
    }

    fn draw_passwords(&self, open: bool, cx: &mut Context<Self>) -> Div {
        let part = self
            .part("mail.access.appPasswords.heading", None, cx)
            .child(quiet(cx.text("mail.access.appPasswords.help"), cx));
        let part = if open {
            let empty = self.name.read(cx).value().trim().is_empty();
            let create = Button::new("create-password")
                .outline()
                .disabled(self.busy || empty)
                .label(cx.text("mail.access.appPasswords.createButton"))
                .on_click(cx.listener(|this, _, window, cx| this.create(window, cx)))
                .named("create-password");
            let name = div()
                .relative()
                .flex_1()
                .child(Input::new(&self.name))
                .named("password-name");
            let label = cx.text("mail.access.appPasswords.nameLabel");
            part.child(field(
                label,
                row().gap(px(8.)).child(name).child(create),
                cx,
            ))
        } else {
            part.child(cx.text("mail.access.appPasswords.disabledNote"))
        };
        let secret = self.secret.clone().map(|secret| {
            let words = if self.copied {
                "mail.access.appPasswords.copied"
            } else {
                "mail.access.appPasswords.copy"
            };
            let shown = secret.clone();
            let copy = Button::new("copy-password")
                .small()
                .outline()
                .label(cx.text(words))
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.write_to_clipboard(ClipboardItem::new_string(secret.clone()));
                    this.copied = true;
                    cx.notify();
                }))
                .named("copy-password");
            let paint = cx.paint();
            column()
                .relative()
                .gap(px(6.))
                .p(px(10.))
                .rounded(px(6.))
                .bg(paint.warning_container)
                .text_color(paint.on_warning_container)
                .child(cx.text("mail.access.appPasswords.secretBanner"))
                .child(
                    row()
                        .gap(px(8.))
                        .child(
                            div()
                                .font_family(cx.theme().mono_font_family.clone())
                                .child(shown),
                        )
                        .child(copy),
                )
                .named("new-password")
        });
        let all = self.passwords.iter().map(|(id, name, prefix)| {
            let id = id.clone();
            let prefix = [("prefix", prefix.into())];
            let revoke = Button::new(SharedString::from(format!("revoke {id}")))
                .small()
                .ghost()
                .disabled(self.busy)
                .label(cx.text("mail.access.appPasswords.revoke"))
                .on_click(cx.listener(move |this, _, _, cx| this.revoke(id.clone(), cx)))
                .named(format!("revoke {name}"));
            row()
                .gap(px(8.))
                .child(div().min_w_0().truncate().child(name.clone()))
                .child(quiet(
                    cx.text_with("mail.access.appPasswords.prefix", &prefix),
                    cx,
                ))
                .child(div().flex_1())
                .child(revoke)
        });
        let all: Vec<_> = all.collect();
        let none = all
            .is_empty()
            .then(|| quiet(cx.text("mail.access.appPasswords.empty"), cx));
        part.children(secret).children(all).children(none)
    }
}
impl Render for Access {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mailbox = [("mailbox", (&self.mailbox).into())];
        let lead = quiet(cx.text_with("mail.access.help", &mailbox), cx);
        let inside = match &self.policy {
            Loaded::Waiting => waiting(cx).into_any_element(),
            Loaded::Failed(error) => {
                failed(error, cx.listener(|this, _, _, cx| this.read(cx)), cx).into_any_element()
            }
            Loaded::Ready(policy) => {
                let smtp = &policy.smtp;
                let imap = self.draw_way(
                    "mail.access.imapHeading",
                    &policy.imap,
                    "mail.access.imapDisabledNote",
                    cx,
                );
                let pop = self.draw_way(
                    "mail.access.popHeading",
                    &policy.pop,
                    "mail.access.popDisabledNote",
                    cx,
                );
                let out = self
                    .part("mail.access.smtpHeading", None, cx)
                    .child(self.lines(&smtp.host, smtp.port, &smtp.security, &self.mailbox, cx));
                let open = policy.imap.enabled || policy.pop.enabled;
                column()
                    .gap(px(10.))
                    .child(self.draw_passwords(open, cx))
                    .child(imap)
                    .child(pop)
                    .child(out)
                    .into_any_element()
            }
        };
        column()
            .gap(px(12.))
            .child(lead)
            .children(wrong(self.problem.clone(), cx))
            .child(div().max_h(px(460.)).overflow_y_scrollbar().child(inside))
    }
}

/// The mailbox's other addresses. An administrator gives them.
pub struct Aliases {
    mailbox: String,
    all: Loaded<Vec<Alias>>,
}
impl Aliases {
    pub fn new(mailbox: String, cx: &mut Context<Self>) -> Self {
        let this = Self {
            mailbox,
            all: Loaded::Waiting,
        };
        this.read(cx);
        this
    }
    fn read(&self, cx: &mut Context<Self>) {
        let input = AliasListInput {
            mailbox: Some(self.mailbox.clone()),
        };
        cx.call::<AliasList>(input, |this, answer, cx| {
            this.all.take(answer.map(|answer| answer.aliases));
            cx.notify();
        });
    }
}
impl Render for Aliases {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mailbox = [("mailbox", (&self.mailbox).into())];
        let inside = match &self.all {
            Loaded::Waiting => waiting(cx).into_any_element(),
            Loaded::Failed(error) => {
                failed(error, cx.listener(|this, _, _, cx| this.read(cx)), cx).into_any_element()
            }
            Loaded::Ready(all) if all.is_empty() => {
                quiet(cx.text("mail.aliases.none"), cx).into_any_element()
            }
            Loaded::Ready(all) => {
                let rows = all.iter().map(|one| {
                    row()
                        .gap(px(8.))
                        .h(px(32.))
                        .child(one.alias.clone())
                        .child(quiet(one.mailbox.clone(), cx))
                });
                column()
                    .children(rows.collect::<Vec<_>>())
                    .into_any_element()
            }
        };
        column()
            .relative()
            .gap(px(12.))
            .child(quiet(cx.text_with("mail.aliases.help", &mailbox), cx))
            .child(inside)
            .named("aliases")
    }
}
