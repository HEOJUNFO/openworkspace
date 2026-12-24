//! Calendars the person has elsewhere: their busy times stand among the workspace's, and with Google, whole meetings.
//! Signing in with Google goes on in the browser, which is where Google sends the person back to.

use crate::{
    Calendar,
    choice::choice,
    dialogs::{CalendarsChanged, problem_text, show},
};
use gpui::{
    AnyElement, AppContext, Context, Div, Entity, EventEmitter, FontWeight, Render, SharedString,
    Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
    checkbox::Checkbox,
    input::{Input, InputState},
    scroll::ScrollableElement,
};
use jiff::Timestamp;
use ows_api::calendar::{
    ExternalAccountConnect, ExternalAccountConnectInput, ExternalAccountDisconnect,
    ExternalAccountDisconnectInput, ExternalAccountList, ExternalAccountListInput,
    ExternalAccountSync, ExternalAccountSyncInput, ExternalAccountUpdate,
    ExternalAccountUpdateInput, GoogleAuthorize, GoogleAuthorizeInput, GoogleList, GoogleListInput,
    GoogleSync, GoogleSyncInput, ProviderList, ProviderListInput, external_account_list::Account,
    provider_list::Connection,
};
use ows_client::{Api, CallError};
use ows_ui::{
    Calls, Loaded, Named, Paints, When, Words, open_link,
    parts::{banner, chip, column, confirm, failed, field, icon_button, quiet, row, waiting_rows},
};
use std::collections::HashMap;

/// What the person has, and what the organization offers.
struct Known {
    accounts: Vec<Account>,
    connections: Vec<Connection>,
    /// The calendars of a Google account that can be chosen from.
    choices: HashMap<String, Vec<(Option<String>, SharedString)>>,
}
pub struct Outside {
    known: Loaded<Known>,
    /// The connection a new account is made with.
    connection: Option<String>,
    label: Entity<InputState>,
    token: Entity<InputState>,
    user: Entity<InputState>,
    password: Entity<InputState>,
    /// The new token of an account whose old one no longer holds.
    renewed: Entity<InputState>,
    chosen: HashMap<String, Option<String>>,
    write: bool,
    busy: bool,
    problem: Option<SharedString>,
    note: Option<SharedString>,
    /// An account a link asks to connect again.
    again: Option<String>,
}
impl EventEmitter<CalendarsChanged> for Outside {}

impl Outside {
    pub fn show(again: Option<String>, window: &mut Window, cx: &mut gpui::App) -> Entity<Self> {
        let view = cx.new(|cx| {
            let mut input = |hint: &str, masked: bool| {
                let hint = cx.text(hint);
                cx.new(|cx| InputState::new(window, cx).placeholder(hint).masked(masked))
            };
            let label = input("calendar.coex.accountLabelPlaceholder", false);
            let token = input("calendar.coex.accessTokenPlaceholder", true);
            let user = input("calendar.coex.username", false);
            let password = input("calendar.coex.password", true);
            let renewed = input("calendar.coex.newAccessToken", true);
            let mut this = Self {
                known: Loaded::Waiting,
                connection: None,
                label,
                token,
                user,
                password,
                renewed,
                chosen: HashMap::new(),
                write: false,
                busy: false,
                problem: None,
                note: None,
                again,
            };
            this.read(cx);
            // An account is finished in the browser, and seen here.
            cx.follow(&["calendar."], Self::read).detach();
            this
        });
        show(
            cx.text("calendar.coex.title"),
            620.,
            view.clone(),
            window,
            cx,
        );
        view
    }
    fn read(&mut self, cx: &mut Context<Self>) {
        cx.work(
            |api| -> Result<Known, CallError> {
                let offered = api.call::<ProviderList>(&ProviderListInput::default())?;
                let accounts = api.call::<ExternalAccountList>(&ExternalAccountListInput {})?;
                let mut choices = HashMap::new();
                for one in &accounts.accounts {
                    let google = one.provider_kind == "google" && one.can_write;
                    if google && one.meeting_calendar_id.is_none() {
                        let input = GoogleListInput {
                            account_id: one.id.clone(),
                        };
                        // Without them the account is still shown, and connected again from here.
                        let found = api.call::<GoogleList>(&input).unwrap_or_default();
                        let found = found.into_iter();
                        let found = found.map(|one| (Some(one.id), one.name.into())).collect();
                        choices.insert(one.id.clone(), found);
                    }
                }
                let connections = offered.connections.into_iter();
                Ok(Known {
                    accounts: accounts.accounts,
                    connections: connections.filter(|one| one.enabled).collect(),
                    choices,
                })
            },
            |this, answer, cx| {
                this.known.take(answer);
                let Some(known) = this.known.ready() else {
                    return;
                };
                let there = |id: &String| known.connections.iter().any(|one| one.id == *id);
                if !this.connection.as_ref().is_some_and(there) {
                    this.connection = known.connections.first().map(|one| one.id.clone());
                }
                cx.notify();
            },
        );
    }

    /// Does something to the accounts and says what came of it.
    fn act(
        &mut self,
        said: &str,
        work: impl FnOnce(&Api) -> Result<(), CallError> + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        self.busy = true;
        self.problem = None;
        self.note = None;
        let said = cx.text(said);
        cx.work(
            move |api| work(&api),
            move |this, answer, cx| {
                this.busy = false;
                match answer {
                    Ok(()) => {
                        this.note = Some(said);
                        cx.emit(CalendarsChanged);
                    }
                    Err(error) => this.problem = Some(cx.problem(&error)),
                }
                this.read(cx);
            },
        );
        cx.notify();
    }
    fn connect(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(connection) = self.connection_now().cloned() else {
            return;
        };
        if connection.google_oauth == Some(true) {
            let write = self.write && connection.org_write_allowed;
            return self.authorize(connection.id, None, write, window, cx);
        }
        let text = |input: &Entity<InputState>| {
            let text = input.read(cx).value().trim().to_owned();
            Some(text).filter(|text| !text.is_empty())
        };
        let Some(label) = text(&self.label) else {
            return self.label.update(cx, |label, cx| label.focus(window, cx));
        };
        let caldav = connection.kind == "caldav";
        let token = text(&self.token).filter(|_| !caldav);
        if !caldav && token.is_none() {
            return self.token.update(cx, |token, cx| token.focus(window, cx));
        }
        let input = ExternalAccountConnectInput {
            connection_id: connection.id,
            external_account_label: label,
            access_token: token,
            username: text(&self.user).filter(|_| caldav),
            password: text(&self.password).filter(|_| caldav),
            user_write_enabled: Some(self.write),
            sync_now: Some(true),
            verify: None,
        };
        // What was typed is not kept longer than it takes to send it.
        for input in [&self.label, &self.token, &self.user, &self.password] {
            input.update(cx, |input, cx| input.set_value("", window, cx));
        }
        self.act(
            "calendar.coex.connectedToast",
            move |api| api.call::<ExternalAccountConnect>(&input).map(|_| ()),
            cx,
        );
    }
    fn authorize(
        &mut self,
        connection: String,
        account: Option<String>,
        write: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.busy = true;
        self.problem = None;
        let input = GoogleAuthorizeInput {
            account_id: account,
            connection_id: connection,
            write,
        };
        cx.call_in::<GoogleAuthorize>(window, input, |this, answer, window, cx| {
            this.busy = false;
            match answer {
                Ok(answer) => {
                    this.note = Some(cx.text("calendar.goesOnInBrowser"));
                    open_link(&answer.url, window, cx);
                }
                Err(_) => this.problem = Some(cx.text("calendar.coex.oauth.failed")),
            }
        });
    }
    fn sync(&mut self, one: &Account, cx: &mut Context<Self>) {
        let (id, meetings) = (
            one.id.clone(),
            one.meeting_sync_enabled == Some(true) && one.can_write,
        );
        let said = if meetings {
            "calendar.coex.meetingsRefreshed"
        } else {
            "calendar.outsideRefreshed"
        };
        self.act(
            said,
            move |api| {
                if meetings {
                    api.call::<GoogleSync>(&GoogleSyncInput {
                        account_id: id.clone(),
                        ..Default::default()
                    })?;
                }
                let input = ExternalAccountSyncInput {
                    account_id: Some(id),
                    ..Default::default()
                };
                api.call::<ExternalAccountSync>(&input).map(|_| ())
            },
            cx,
        );
    }
    fn disconnect(&mut self, one: &Account, window: &mut Window, cx: &mut Context<Self>) {
        let (this, id) = (cx.entity(), one.id.clone());
        let label = one.external_account_label.as_str();
        confirm(
            cx.text_with("calendar.coex.disconnectNamed", &[("label", label.into())]),
            "",
            cx.text("calendar.coex.disconnect"),
            true,
            move |_, cx| {
                let input = ExternalAccountDisconnectInput { id: id.clone() };
                this.update(cx, |this, cx| {
                    this.act(
                        "calendar.coex.disconnectedToast",
                        move |api| api.call::<ExternalAccountDisconnect>(&input).map(|_| ()),
                        cx,
                    );
                });
            },
            window,
            cx,
        );
    }
    fn turn_write(&mut self, one: &Account, window: &mut Window, cx: &mut Context<Self>) {
        if one.auto_refresh == Some(true) && !one.user_write_enabled {
            let connection = one.connection_id.clone();
            return self.authorize(connection, Some(one.id.clone()), true, window, cx);
        }
        let input = ExternalAccountUpdateInput {
            id: one.id.clone(),
            user_write_enabled: Some(!one.user_write_enabled),
            ..Default::default()
        };
        self.act(
            "calendar.coex.writeUpdated",
            move |api| api.call::<ExternalAccountUpdate>(&input).map(|_| ()),
            cx,
        );
    }
    fn turn_meetings(&mut self, one: &Account, cx: &mut Context<Self>) {
        let input = GoogleSyncInput {
            account_id: one.id.clone(),
            calendar_id: self.chosen.get(&one.id).cloned().flatten(),
            enabled: Some(one.meeting_sync_enabled != Some(true)),
        };
        self.act(
            "calendar.coex.syncUpdated",
            move |api| api.call::<GoogleSync>(&input).map(|_| ()),
            cx,
        );
    }
    /// Gives an account a new token where the old one no longer holds.
    fn renew(&mut self, one: &Account, window: &mut Window, cx: &mut Context<Self>) {
        let token = self.renewed.read(cx).value().trim().to_owned();
        if token.is_empty() {
            return;
        }
        self.renewed
            .update(cx, |input, cx| input.set_value("", window, cx));
        let id = one.id.clone();
        let meetings = one.meeting_sync_enabled == Some(true) && one.org_write_allowed;
        self.act(
            "calendar.coex.connectedToast",
            move |api| {
                api.call::<ExternalAccountUpdate>(&ExternalAccountUpdateInput {
                    id: id.clone(),
                    access_token: Some(token),
                    status: Some("connected".into()),
                    ..Default::default()
                })?;
                if meetings {
                    api.call::<GoogleSync>(&GoogleSyncInput {
                        account_id: id.clone(),
                        ..Default::default()
                    })?;
                }
                let input = ExternalAccountSyncInput {
                    account_id: Some(id),
                    ..Default::default()
                };
                api.call::<ExternalAccountSync>(&input).map(|_| ())
            },
            cx,
        );
    }

    fn connection_now(&self) -> Option<&Connection> {
        let known = self.known.ready()?;
        let id = self.connection.as_ref()?;
        known.connections.iter().find(|one| one.id == *id)
    }

    fn draw_account(&self, one: &Account, known: &Known, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let label = one.external_account_label.clone();
        let named = [("label", label.as_str().into())];
        let google = one.provider_kind == "google";
        let lost = one.status == "reconnect_required";
        let oauth = known
            .connections
            .iter()
            .any(|it| it.id == one.connection_id && it.google_oauth == Some(true));
        let state = if one.last_synced_at.is_some() {
            let count = [("count", one.cached_busy_count.unwrap_or(0).into())];
            cx.text_with("calendar.coex.busySpanSummary", &count)
        } else {
            cx.text("calendar.coex.awaitingSync")
        };
        let pending = one.pending_meetings.filter(|count| *count > 0);
        let pending = pending.map(|count| {
            let count = [("count", count.into())];
            quiet(cx.text_with("calendar.coex.pendingMeetings", &count), cx)
        });
        let renewed = (one.auto_refresh == Some(true) && one.status == "connected").then(|| {
            let at = one.renewed_at.as_ref();
            let at = at.and_then(|at| at.parse::<Timestamp>().ok());
            let text = at.map_or_else(
                || cx.text("calendar.coex.oauth.active"),
                |at| {
                    let time = cx.clock().long(at.as_millisecond());
                    let time = [("time", time.as_str().into())];
                    cx.text_with("calendar.coex.oauth.renewed", &time)
                },
            );
            quiet(text, cx)
        });
        let (synced, gone, written, met, back) = (
            one.clone(),
            one.clone(),
            one.clone(),
            one.clone(),
            one.clone(),
        );
        let again = (google && lost).then(|| {
            if one.auto_refresh == Some(true) {
                let write = one.org_write_allowed && one.user_write_enabled;
                row().child(
                    Button::new(SharedString::from(format!("again {}", one.id)))
                        .primary()
                        .small()
                        .disabled(self.busy || !oauth)
                        .label(cx.text("calendar.coex.oauth.reconnect"))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            let id = Some(back.id.clone());
                            this.authorize(back.connection_id.clone(), id, write, window, cx);
                        }))
                        .named(format!("again {label}")),
                )
            } else {
                row()
                    .gap(px(8.))
                    .child(
                        div()
                            .relative()
                            .flex_1()
                            .child(Input::new(&self.renewed).mask_toggle())
                            .named("renewed-token"),
                    )
                    .child(
                        Button::new(SharedString::from(format!("again {}", one.id)))
                            .outline()
                            .small()
                            .disabled(self.busy)
                            .label(cx.text("calendar.coex.reconnectButton"))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.renew(&back, window, cx);
                            }))
                            .named(format!("again {label}")),
                    )
            }
        });
        let calendar =
            (google && (one.can_write || one.meeting_calendar_id.is_some())).then(|| {
                let (options, value) = match &one.meeting_calendar_id {
                    Some(id) => {
                        let name = one.meeting_calendar_name.clone().unwrap_or(id.clone());
                        (vec![(Some(id.clone()), name.into())], Some(id.clone()))
                    }
                    None => {
                        let mut all = vec![(None, cx.text("calendar.coex.chooseCalendar"))];
                        all.extend(known.choices.get(&one.id).cloned().unwrap_or_default());
                        (all, self.chosen.get(&one.id).cloned().flatten())
                    }
                };
                let (this, id) = (cx.entity(), one.id.clone());
                let choice = choice(
                    format!("google-calendar {}", one.id),
                    cx.text("calendar.coex.googleCalendar"),
                    options,
                    &value,
                    one.meeting_calendar_id.is_none(),
                    move |value, _, cx| {
                        this.update(cx, |this, cx| {
                            this.chosen.insert(id.clone(), value);
                            cx.notify();
                        });
                    },
                );
                field(cx.text("calendar.coex.googleCalendar"), choice, cx)
            });
        let picked = self.chosen.get(&one.id).cloned().flatten();
        let may_meet = one.meeting_sync_enabled == Some(true)
            || (one.can_write && (picked.is_some() || one.meeting_calendar_id.is_some()));
        let meetings = google.then(|| {
            Checkbox::new(SharedString::from(format!("meetings {}", one.id)))
                .checked(one.meeting_sync_enabled == Some(true))
                .disabled(self.busy || !may_meet)
                .label(cx.text("calendar.coex.privateMeetings"))
                .on_change(cx.listener(move |this, _: &bool, _, cx| this.turn_meetings(&met, cx)))
        });
        let held = one.auto_refresh == Some(true)
            && (self.busy || one.status != "connected" || !one.org_write_allowed);
        let write = Checkbox::new(SharedString::from(format!("write {}", one.id)))
            .checked(one.user_write_enabled)
            .disabled(held)
            .label(cx.text("calendar.coex.userWriteToggle"))
            .on_change(cx.listener(move |this, _: &bool, window, cx| {
                this.turn_write(&written, window, cx);
            }));
        let status = cx.text(&format!("calendar.coex.status.{}", one.status));
        let (ground, ink) = if one.status == "connected" {
            (paint.success_container, paint.on_success_container)
        } else {
            (paint.warning_container, paint.on_warning_container)
        };
        column()
            .relative()
            .gap(px(8.))
            .p(px(12.))
            .rounded(px(10.))
            .border_1()
            .border_color(paint.outline_variant)
            .child(
                row()
                    .gap(px(8.))
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .font_weight(FontWeight::MEDIUM)
                            .child(label.clone()),
                    )
                    .child(quiet(one.connection_name.clone(), cx).min_w_0().truncate())
                    .child(chip(status, ground, ink))
                    .child(div().flex_1())
                    .child(
                        icon_button(
                            SharedString::from(format!("sync {}", one.id)),
                            "refresh",
                            cx.text_with("calendar.coex.syncNamed", &named),
                        )
                        .small()
                        .disabled(self.busy || one.status != "connected")
                        .on_click(cx.listener(move |this, _, _, cx| this.sync(&synced, cx)))
                        .named(format!("sync {label}")),
                    )
                    .child(
                        icon_button(
                            SharedString::from(format!("disconnect {}", one.id)),
                            "delete",
                            cx.text_with("calendar.coex.disconnectNamed", &named),
                        )
                        .small()
                        .disabled(self.busy)
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.disconnect(&gone, window, cx);
                        }))
                        .named(format!("disconnect {label}")),
                    ),
            )
            .child(quiet(state, cx))
            .children(pending)
            .children(renewed)
            .children(again)
            .children(calendar)
            .children(meetings)
            .child(write)
            .children(
                (!one.org_write_allowed)
                    .then(|| quiet(cx.text("calendar.coex.orgWriteOffHint"), cx)),
            )
            .named(format!("account {label}"))
    }

    fn draw_new(&self, known: &Known, cx: &mut Context<Self>) -> AnyElement {
        let Some(connection) = self.connection_now() else {
            return quiet(cx.text("calendar.coex.noOrgProviders"), cx).into_any_element();
        };
        let this = cx.entity();
        let options = known.connections.iter().map(|one| {
            let kind = cx.text(&format!("calendar.coex.provider.{}", one.kind));
            let text = format!("{} ({kind})", one.display_name);
            (Some(one.id.clone()), text.into())
        });
        let provider = choice(
            "provider",
            cx.text("calendar.coex.providerSelect"),
            options.collect(),
            &self.connection,
            !self.busy,
            move |connection, _, cx| {
                this.update(cx, |this, cx| {
                    this.connection = connection;
                    cx.notify();
                });
            },
        );
        let oauth = connection.google_oauth == Some(true);
        let input = |name: &'static str, id: &str, input: &Entity<InputState>, masked: bool| {
            let input = Input::new(input).disabled(self.busy);
            let input = if masked { input.mask_toggle() } else { input };
            field(cx.text(id), div().relative().child(input).named(name), cx).flex_1()
        };
        let fields = (!oauth).then(|| {
            let secret = if connection.kind == "caldav" {
                row()
                    .items_start()
                    .gap(px(12.))
                    .child(input(
                        "outside-user",
                        "calendar.coex.username",
                        &self.user,
                        false,
                    ))
                    .child(input(
                        "outside-password",
                        "calendar.coex.password",
                        &self.password,
                        true,
                    ))
            } else {
                row().child(input(
                    "outside-token",
                    "calendar.coex.accessToken",
                    &self.token,
                    true,
                ))
            };
            column()
                .gap(px(12.))
                .child(input(
                    "outside-label",
                    "calendar.coex.accountLabel",
                    &self.label,
                    false,
                ))
                .child(secret)
        });
        let may_write = !oauth || connection.org_write_allowed;
        column()
            .gap(px(12.))
            .child(field(cx.text("calendar.coex.providerSelect"), provider, cx))
            .children(oauth.then(|| quiet(cx.text("calendar.coex.oauth.hint"), cx)))
            .children(fields)
            .child(
                Checkbox::new("outside-write")
                    .checked(self.write && may_write)
                    .disabled(!may_write)
                    .label(cx.text("calendar.coex.userWriteToggle"))
                    .on_change(cx.listener(|this, on: &bool, _, cx| {
                        this.write = *on;
                        cx.notify();
                    })),
            )
            .child(
                row().child(
                    Button::new("connect-outside")
                        .outline()
                        .loading(self.busy)
                        .label(cx.text(if oauth {
                            "calendar.coex.oauth.connect"
                        } else {
                            "calendar.coex.connectButton"
                        }))
                        .on_click(cx.listener(|this, _, window, cx| this.connect(window, cx)))
                        .named("connect-outside"),
                ),
            )
            .into_any_element()
    }
}

impl Render for Outside {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let head = |id: &str| div().font_weight(FontWeight::MEDIUM).child(cx.text(id));
        let (accounts_head, new_head) = (
            head("calendar.coex.connectedAccounts"),
            head("calendar.coex.connectNew"),
        );
        let body = match &self.known {
            Loaded::Waiting => waiting_rows(3).into_any_element(),
            Loaded::Failed(error) => {
                failed(error, cx.listener(|this, _, _, cx| this.read(cx)), cx).into_any_element()
            }
            Loaded::Ready(known) => {
                let mut accounts: Vec<_> = known.accounts.iter().collect();
                // The one a link leads to stands first.
                accounts.sort_by_key(|one| self.again.as_ref() != Some(&one.id));
                let none = accounts.is_empty();
                let accounts: Vec<_> = accounts
                    .into_iter()
                    .map(|one| self.draw_account(one, known, cx))
                    .collect();
                let new = self.draw_new(known, cx);
                column()
                    .gap(px(12.))
                    .child(accounts_head)
                    .children(none.then(|| quiet(cx.text("calendar.coex.noAccounts"), cx)))
                    .children(accounts)
                    .child(new_head.pt(px(8.)))
                    .child(new)
                    .into_any_element()
            }
        };
        let note = self
            .note
            .clone()
            .map(|text| div().relative().child(text).named("outside-note"));
        column()
            .id("outside")
            .relative()
            .max_h(window.viewport_size().height - px(240.))
            .gap(px(14.))
            .child(banner("lock", cx.text("calendar.coex.privacyNote"), cx).rounded(px(8.)))
            .children(problem_text(self.problem.as_ref(), cx))
            .children(note)
            .child(body)
            .named("outside")
            .overflow_y_scrollbar()
    }
}

impl Calendar {
    pub(crate) fn ask_outside(
        &mut self,
        again: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let view = Outside::show(again, window, cx);
        cx.subscribe(&view, |this, _, _: &CalendarsChanged, cx| this.read(cx))
            .detach();
    }
}
