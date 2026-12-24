//! How a member gets in: their password, second step and passkeys, the help they get when they cannot, and where they
//! are signed in. A part of what the console shows of a person.

use super::{
    people::People,
    person::{Person, Whole},
};
use crate::common::*;
use ows_api::{
    identity::{
        AccountActivationBatch, AccountActivationBatchInput, AccountActivationBatchOutput,
        AccountActivationRevoke, AccountActivationRevokeInput, AccountRecoverylink,
        AccountRecoverylinkInput, MemberPasskeyRemove, MemberPasskeyRemoveInput, SecondstepReset,
        SecondstepResetInput, SessionEnd, SessionEndInput, account_activation_batch::Item,
        member_passkey_list::Passkey, session_list::Session,
    },
    organization::member_list::Member,
};
use std::{collections::BTreeSet, rc::Rc};

/// How they sign in, and the help they get when they cannot.
pub fn draw_ways_in(read: &Whole, mine: bool, cx: &mut Context<Board<Person>>) -> AnyElement {
    let person = &read.person;
    let mut actions: Parts = vec![];
    let mut rows: Parts = vec![];
    let sample = person.source == "starter-team";
    if let Some(account) = &read.account {
        let yes = |on: bool| cx.text(if on { "admin.on" } else { "admin.off" });
        rows.push(
            facts(
                vec![
                    (cx.text("admin.people.password"), yes(account.password)),
                    (cx.text("admin.people.secondStep"), yes(account.second_step)),
                    (
                        cx.text("admin.people.passkeys"),
                        account.passkeys.to_string().into(),
                    ),
                ],
                cx,
            )
            .into_any_element(),
        );
        let waiting = !account.password && account.passkeys == 0;
        let shared = person.clone();
        if mine && !sample && waiting {
            actions.push(
                press("activate", "admin.organization.users.activationCode", cx)
                    .small()
                    .on_click(cx.listener(move |board, _, window, cx| {
                        activate(board, vec![shared.clone()], window, cx);
                    }))
                    .into_any_element(),
            );
        } else if mine && !sample {
            let second = account.second_step;
            actions.push(
                press("recover", "admin.organization.users.recoveryLink", cx)
                    .small()
                    .on_click(cx.listener(move |board, _, window, cx| {
                        recover(board, &shared, window, cx);
                    }))
                    .into_any_element(),
            );
            if second {
                let shared = person.clone();
                actions.push(
                    press("reset-second", "admin.people.secondStep.reset", cx)
                        .small()
                        .on_click(cx.listener(move |board, _, window, cx| {
                            reset_second(board, &shared, window, cx);
                        }))
                        .into_any_element(),
                );
            }
        }
    } else {
        rows.push(quiet(cx.text("admin.people.external"), cx).into_any_element());
    }
    for passkey in &read.passkeys {
        rows.push(draw_passkey(person, passkey, mine, cx));
    }
    for activation in &read.activations {
        let id = activation.id.clone();
        let ends = when(Some(activation.expires_at), cx).to_string();
        let ends = with(
            "admin.organization.users.activationExpires",
            "date",
            ends,
            cx,
        );
        let revoke = Button::new(SharedString::from(format!("revoke {id}")))
            .outline()
            .small()
            .label(cx.text("admin.organization.invitations.revoke"))
            .on_click(cx.listener(move |board, _, window, cx| {
                let id = id.clone();
                board.act("admin.people.revoked", window, cx, move |api| {
                    api.call::<AccountActivationRevoke>(&AccountActivationRevokeInput { id })
                });
            }))
            .named("revoke-activation");
        rows.push(
            line(
                Some(front("lock", cx)),
                cx.text("admin.organization.users.activationCode"),
                [ends],
                vec![revoke.into_any_element()],
                cx,
            )
            .into_any_element(),
        );
    }
    block(cx.text("admin.people.waysIn"), None, actions, cx)
        .child(lines(rows, cx))
        .into_any_element()
}

fn draw_passkey(
    person: &Member,
    passkey: &Passkey,
    mine: bool,
    cx: &mut Context<Board<Person>>,
) -> AnyElement {
    let mut back: Parts = vec![];
    if mine {
        let (user_id, id) = (person.user_id.clone(), passkey.id.clone());
        let words = (
            cx.text("admin.people.passkey.remove.title"),
            with("admin.people.passkey.remove.lead", "name", &person.name, cx),
            cx.text("admin.remove"),
        );
        back.push(
            icon_button(
                SharedString::from(format!("passkey {id}")),
                "delete",
                cx.text("admin.remove"),
            )
            .on_click(cx.listener(move |board, _, window, cx| {
                let input = MemberPasskeyRemoveInput {
                    user_id: user_id.clone(),
                    id: id.clone(),
                };
                board.sure(words.clone(), true, "ui.saved", window, cx, move |api| {
                    api.call::<MemberPasskeyRemove>(&input)
                });
            }))
            .named("remove-passkey")
            .into_any_element(),
        );
    }
    let added = when(Some(passkey.created_at), cx);
    line(
        Some(front("lock", cx)),
        passkey.name.clone(),
        [added],
        back,
        cx,
    )
    .into_any_element()
}

fn recover(
    board: &mut Board<Person>,
    person: &Member,
    window: &mut Window,
    cx: &mut Context<Board<Person>>,
) {
    let (name, user_id) = (person.name.clone(), person.user_id.clone());
    let work =
        move |api: &Api| api.call::<AccountRecoverylink>(&AccountRecoverylinkInput { user_id });
    board.act_then(window, cx, work, move |_, answer, window, cx| {
        secret(
            with("admin.organization.users.recoveryTitle", "name", name, cx),
            cx.text("admin.organization.users.recoveryLead"),
            answer.link,
            window,
            cx,
        );
    });
}
fn reset_second(
    board: &mut Board<Person>,
    person: &Member,
    window: &mut Window,
    cx: &mut Context<Board<Person>>,
) {
    let words = (
        with(
            "admin.people.secondStep.reset.title",
            "name",
            &person.name,
            cx,
        ),
        cx.text("admin.people.secondStep.reset.lead"),
        cx.text("admin.people.secondStep.reset"),
    );
    let user_id = person.user_id.clone();
    board.sure(words, true, "ui.saved", window, cx, move |api| {
        let user_id = user_id.clone();
        api.call::<SecondstepReset>(&SecondstepResetInput { user_id })
    });
}

/// Makes codes with which people take their accounts, and shows them this once.
pub fn activate<S: Sheet>(
    board: &mut Board<S>,
    people: Vec<Member>,
    window: &mut Window,
    cx: &mut Context<Board<S>>,
) {
    let days = [24, 72, 168, 720].map(|hours: i64| {
        let id = format!("admin.people.activation.hours{hours}");
        Choice::from((hours.to_string(), cx.text(&id)))
    });
    let known = people.iter().all(|person| person.employee_id.is_some());
    let form = Form::new(window, cx, |form| {
        form.note("admin.organization.activation.memberLead").one(
            "hours",
            "admin.organization.activation.expiryLabel",
            "72",
            days.into(),
        );
        if known {
            form.yes("employee", "admin.people.activation.employeeId", false);
        }
        form.yes("mail", "admin.people.activation.mail", false)
            .help("admin.people.activation.mailLead");
    });
    let ask = asking(
        "admin.organization.users.issueBatchActivation",
        "admin.people.activation.make",
        cx,
    );
    let people = Rc::new(people);
    let items: Vec<_> = people
        .iter()
        .filter_map(|person| {
            Some(Item {
                user_id: person.user_id.clone(),
                email: person.email.clone()?,
                require_employee_id: None,
            })
        })
        .collect();
    board.ask_then(
        ask,
        form,
        window,
        cx,
        move |api, given| {
            api.call::<AccountActivationBatch>(&AccountActivationBatchInput {
                items: items.clone(),
                expires_in_hours: given.whole("hours"),
                require_employee_id: Some(given.yes("employee")),
                send_email: Some(given.yes("mail")),
            })
        },
        |_, answer, window, cx| show_codes(answer, window, cx),
    );
}
fn show_codes(answer: AccountActivationBatchOutput, window: &mut Window, cx: &mut App) {
    let answer = Rc::new(answer);
    tell(
        cx.text("admin.organization.users.issueBatchActivation"),
        620.,
        move |_, cx| {
            let sent = answer.email_delivery.as_ref().filter(|sent| sent.requested);
            let sent = sent.map(|sent| {
                let (id, tone) = if !sent.mail_configured {
                    ("admin.people.activation.noMail", Tone::Look)
                } else if sent.failed > 0 {
                    ("admin.organization.activation.emailFailed", Tone::Bad)
                } else {
                    ("admin.organization.activation.emailSentCount", Tone::Good)
                };
                let count = if sent.failed > 0 {
                    sent.failed
                } else {
                    sent.sent
                };
                note("mail", counted(id, count as usize, cx), tone, cx)
            });
            let codes = answer.issued.iter().map(|issued| {
                column()
                    .gap(px(6.))
                    .child(
                        div()
                            .font_weight(FontWeight::MEDIUM)
                            .child(issued.email.clone()),
                    )
                    .child(copied_secret("copy-code", issued.code.clone(), cx))
                    .child(copied_secret("copy-link", issued.link.clone(), cx))
            });
            column()
                .gap(px(14.))
                .child(note(
                    "lock",
                    cx.text("admin.people.activation.once"),
                    Tone::Look,
                    cx,
                ))
                .children(sent)
                .children(codes)
                .into_any_element()
        },
        window,
        cx,
    );
}
/// The same for everyone who has no way to sign in yet.
pub fn activate_all(
    board: &mut Board<People>,
    waiting: &BTreeSet<String>,
    window: &mut Window,
    cx: &mut Context<Board<People>>,
) {
    let known = Known::of(cx).people.clone();
    let people = known.values().filter(|person| {
        waiting.contains(&person.user_id)
            && person.source != "starter-team"
            && person.email.is_some()
            && person.state == "active"
    });
    activate(board, people.cloned().collect(), window, cx);
}

/// Where they are signed in. An administrator signs them out of one device, or of the organization.
pub fn draw_sessions(read: &Whole, cx: &mut Context<Board<Person>>) -> Option<AnyElement> {
    let sessions = read.sessions.as_ref()?;
    let person = &read.person;
    let mut actions: Parts = vec![];
    if !sessions.sessions.is_empty() || sessions.apps > 0 {
        let user = person.user_id.clone();
        let words = (
            with(
                "admin.identity.sessions.members.allTitle",
                "name",
                &person.name,
                cx,
            ),
            with(
                "admin.identity.sessions.members.allNotice",
                "name",
                &person.name,
                cx,
            ),
            cx.text("admin.identity.sessions.members.signOut"),
        );
        actions.push(
            press(
                "sign-out-all",
                "admin.identity.sessions.members.signOutAll",
                cx,
            )
            .small()
            .on_click(cx.listener(move |board, _, window, cx| {
                let input = SessionEndInput {
                    user: user.clone(),
                    session: None,
                    all: Some(true),
                };
                board.sure(
                    words.clone(),
                    true,
                    "admin.people.signedOut",
                    window,
                    cx,
                    move |api| api.call::<SessionEnd>(&input),
                );
            }))
            .into_any_element(),
        );
    }
    let rows: Parts = sessions
        .sessions
        .iter()
        .map(|session| draw_session(&person.user_id, session, cx))
        .collect();
    let none = rows.is_empty();
    let lead = counted(
        "admin.identity.sessions.members.apps",
        sessions.apps as usize,
        cx,
    );
    Some(
        block(
            cx.text("admin.identity.sessions.members.title"),
            Some(lead),
            actions,
            cx,
        )
        .child(lines(rows, cx))
        .children(none.then(|| {
            let name = person.name.clone();
            quiet(
                with("admin.identity.sessions.members.none", "name", name, cx),
                cx,
            )
        }))
        .into_any_element(),
    )
}
fn draw_session(user: &str, session: &Session, cx: &mut Context<Board<Person>>) -> AnyElement {
    let device = match (&session.browser, &session.system) {
        (Some(browser), Some(system)) => cx.text_with(
            "admin.identity.sessions.deviceOn",
            &[("browser", browser.into()), ("system", system.into())],
        ),
        (Some(one), _) | (_, Some(one)) => one.clone().into(),
        _ => cx.text("admin.identity.sessions.deviceUnknown"),
    };
    let used = session.last_used_at.unwrap_or(session.signed_in_at);
    let used = with(
        "admin.people.lastUsed",
        "date",
        when(Some(used), cx).to_string(),
        cx,
    );
    let input = SessionEndInput {
        user: user.to_owned(),
        session: Some(session.id.clone()),
        all: None,
    };
    let end = Button::new(SharedString::from(format!("end {}", session.id)))
        .outline()
        .small()
        .label(cx.text("admin.identity.sessions.members.signOut"))
        .on_click(cx.listener(move |board, _, window, cx| {
            let input = input.clone();
            board.act("admin.people.signedOut", window, cx, move |api| {
                api.call::<SessionEnd>(&input)
            });
        }))
        .named("end-session");
    line(
        Some(front("computer", cx)),
        device,
        [used],
        vec![end.into_any_element()],
        cx,
    )
    .into_any_element()
}
