//! Directory, Users: the members with their roles and states, the invitations that wait, and those who left.

use super::{person::Person, ways_in};
use crate::common::*;
use ows_api::{
    identity::{PasswordReport, PasswordReportInput},
    organization::{
        InvitationCreate, InvitationCreateInput, InvitationList, InvitationListInput,
        InvitationRevoke, InvitationRevokeInput, MemberErase, MemberEraseInput, MemberFormerList,
        MemberFormerListInput, MemberList, MemberListInput, MemberRehire, MemberRehireInput,
        MemberUpdate, MemberUpdateInput, SeatsGet, SeatsGetInput, SeatsGetOutput,
        invitation_list::Invitation, member_former_list::Member as Member2, member_list::Member,
    },
};
use std::{collections::BTreeSet, sync::Arc};

pub const ROLES: [&str; 4] = ["member", "admin", "owner", "guest"];

pub struct People {
    members: Entity<Records<Member>>,
    invitations: Entity<Records<Invitation>>,
    former: Entity<Records<Member2>>,
    settings: Entity<Settings>,
}
pub struct Standing {
    seats: Option<SeatsGetOutput>,
    /// Who has no way to sign in yet, where accounts are the workspace's own.
    pub waiting: Arc<BTreeSet<String>>,
}

impl Made for People {
    fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let members = members(window, cx);
        let invitations = invitations(window, cx);
        let former = former(window, cx);
        Self {
            members,
            invitations,
            former,
            settings: Settings::named(&["organization.departed.showAvatar"], window, cx),
        }
    }
}

fn members(window: &mut Window, cx: &mut Context<Board<People>>) -> Entity<Records<Member>> {
    let opened = on(cx, |board: &mut Board<People>, id: String, window, cx| {
        open_person(board, &id, window, cx);
    });
    let suspend = on(cx, |board: &mut Board<People>, people, window, cx| {
        set_state(board, people, "suspended", window, cx);
    });
    let restore = on(cx, |board: &mut Board<People>, people, window, cx| {
        set_state(board, people, "active", window, cx);
    });
    let me = Workspace::of(cx).me.user.id.clone();
    let others = move |person: &Member| person.user_id != me && person.role != "owner";
    let (first, second) = (others.clone(), others);
    let roles = choices("admin.organization.role.", ROLES, cx);
    let states = choices("admin.organization.state.", ["active", "suspended"], cx);
    let departments = Known::of(cx).departments.clone();
    cx.new(|cx| {
        Records::<Member>::new(
            |person| person.user_id.clone(),
            |api, _| {
                api.call::<MemberList>(&MemberListInput::default())
                    .map(Batch::from)
            },
            window,
            cx,
        )
        .column("admin.organization.name", |person, _| {
            person.name.clone().into()
        })
        .found_by(|person, _| {
            let words = [&person.email, &person.title, &person.reading];
            let words: Vec<_> = words.into_iter().flatten().cloned().collect();
            words.join(" ").into()
        })
        .drawn(|person, cx| {
            who(
                &person.user_id,
                &person.name,
                person.picture.as_ref(),
                person.email.as_ref().or(person.title.as_ref()),
                cx,
            )
        })
        .column(
            "admin.organization.departments.primaryDepartment",
            |person, cx| {
                let department = person.primary_department_id.as_ref();
                department
                    .map(|id| Known::department(id, cx))
                    .unwrap_or_default()
            },
        )
        .wide(200.)
        .column("admin.organization.role", |person, cx| {
            role(&person.role, cx)
        })
        .wide(110.)
        .column("admin.organization.status", |person, cx| {
            cx.text(&format!("admin.organization.state.{}", person.state))
        })
        .drawn(|person, cx| standing(&person.state, cx))
        .wide(100.)
        .column("admin.organization.joined", |person, cx| {
            day(Some(person.joined_at), cx)
        })
        .by(|person| person.joined_at)
        .wide(120.)
        .searched("admin.organization.users.searchPlaceholder", window, cx)
        .filtered("role", all_and("admin.people.anyRole", roles, cx))
        .filtered("state", all_and("admin.people.anyState", states, cx))
        .filtered(
            "department",
            all_and("admin.people.anyDepartment", departments, cx),
        )
        .filtered(
            "more",
            vec![
                (String::new(), cx.text("admin.people.everyone")),
                ("manager".into(), cx.text("admin.people.noManager")),
            ],
        )
        .fits(|person, query, _| {
            query.get("role").is_none_or(|role| role == person.role)
                && query.get("state").is_none_or(|state| state == person.state)
                && query
                    .get("department")
                    .is_none_or(|id| person.primary_department_id.as_ref() == Some(&id))
                && (query.get("more").is_none()
                    || person.manager_id.is_none()
                        && person.role != "guest"
                        && person.state == "active")
        })
        .act(
            "suspend",
            "lock",
            "admin.organization.users.suspend",
            suspend,
        )
        .may(move |person, _| person.state == "active" && first(person))
        .many()
        .act(
            "reactivate",
            "check_circle",
            "admin.organization.users.reactivate",
            restore,
        )
        .may(move |person, _| person.state == "suspended" && second(person))
        .many()
        .opens(move |person, window, cx| opened(person.user_id.clone(), window, cx))
        .ordered(0, false)
        .saves("people.csv")
        .follows(&["organization.member"], cx)
    })
}

/// The active members, for a page where an administrator helps one of them: a click opens what the console shows of them.
pub fn everyone<S: Sheet>(
    window: &mut Window,
    cx: &mut Context<Board<S>>,
) -> Entity<Records<Member>> {
    let opened = on(cx, |board: &mut Board<S>, id: String, window, cx| {
        board.beside::<Person>(id.clone(), window, cx, |_, _| Person::new(id));
    });
    cx.new(|cx| {
        Records::<Member>::new(
            |person| person.user_id.clone(),
            |api, _| {
                let mut people = api.call::<MemberList>(&MemberListInput::default())?;
                people.retain(|person| person.state == "active");
                Ok(people.into())
            },
            window,
            cx,
        )
        .column("admin.organization.name", |person, _| {
            person.name.clone().into()
        })
        .found_by(|person, _| person.email.clone().unwrap_or_default().into())
        .drawn(|person, cx| {
            let (picture, email) = (person.picture.as_ref(), person.email.as_ref());
            who(&person.user_id, &person.name, picture, email, cx)
        })
        .column("admin.organization.role", |person, cx| {
            role(&person.role, cx)
        })
        .wide(140.)
        .searched("admin.organization.users.searchPlaceholder", window, cx)
        .opens(move |person, window, cx| opened(person.user_id.clone(), window, cx))
        .ordered(0, false)
        .follows(&["organization.member"], cx)
    })
}

fn invitations(
    window: &mut Window,
    cx: &mut Context<Board<People>>,
) -> Entity<Records<Invitation>> {
    let revoke = on(
        cx,
        |board: &mut Board<People>, invitations: Vec<Invitation>, window, cx| {
            let count = invitations.len();
            let words = (
                counted("admin.people.revoke.title", count, cx),
                cx.text("admin.people.revoke.lead"),
                cx.text("admin.organization.invitations.revoke"),
            );
            board.sure(
                words,
                true,
                "admin.people.revoked",
                window,
                cx,
                move |api| {
                    for invitation in &invitations {
                        let id = invitation.id.clone();
                        api.call::<InvitationRevoke>(&InvitationRevokeInput { id })?;
                    }
                    Ok(())
                },
            );
        },
    );
    let link = on_one(
        cx,
        |board: &mut Board<People>, invitation: Invitation, window, cx| {
            renew(board, &invitation, window, cx);
        },
    );
    cx.new(|cx| {
        Records::<Invitation>::new(
            |invitation| invitation.id.clone(),
            |api, _| {
                api.call::<InvitationList>(&InvitationListInput::default())
                    .map(Batch::from)
            },
            window,
            cx,
        )
        .column("admin.organization.email", |invitation, _| {
            invitation.email.clone().into()
        })
        .column("admin.organization.role", |invitation, cx| {
            role(&invitation.role, cx)
        })
        .wide(120.)
        .column("admin.organization.invitations.sent", |invitation, cx| {
            when(Some(invitation.created_at), cx)
        })
        .by(|invitation| invitation.created_at)
        .wide(170.)
        .column("admin.organization.invitations.ends", |invitation, cx| {
            when(Some(invitation.expires_at), cx)
        })
        .by(|invitation| invitation.expires_at)
        .wide(170.)
        .searched("ui.search", window, cx)
        .act(
            "new-link",
            "link",
            "admin.organization.invitations.newLink",
            link,
        )
        .act(
            "revoke",
            "close",
            "admin.organization.invitations.revoke",
            revoke,
        )
        .many()
        .says("mail", "admin.organization.invitations.none", None)
        .follows(&["organization.invitation"], cx)
    })
}

fn former(window: &mut Window, cx: &mut Context<Board<People>>) -> Entity<Records<Member2>> {
    let restore = on_one(cx, rehire);
    let erase = on_one(cx, erase);
    cx.new(|cx| {
        Records::<Member2>::new(
            |person| person.user_id.clone(),
            |api, query| {
                let offset = query
                    .after
                    .as_ref()
                    .and_then(|at| at.parse().ok())
                    .unwrap_or(0);
                let answer = api.call::<MemberFormerList>(&MemberFormerListInput {
                    query: query.words(),
                    limit: Some(100),
                    offset: Some(offset),
                })?;
                let read = offset + answer.members.len() as i64;
                Ok(Batch {
                    next: (read < answer.total).then(|| read.to_string()),
                    rows: answer.members,
                })
            },
            window,
            cx,
        )
        .column("admin.organization.name", |person, cx| {
            if person.erased {
                cx.text("admin.organization.former.deletedUser")
            } else {
                person.name.clone().into()
            }
        })
        .drawn(|person, cx| {
            let gone = cx.text("admin.organization.former.deletedUser").to_string();
            let name = if person.erased { &gone } else { &person.name };
            let email = person.email.as_ref();
            who(&person.user_id, name, person.picture.as_ref(), email, cx)
        })
        .column("admin.organization.former.departmentTitle", |person, _| {
            let parts = [&person.department_path, &person.title];
            let parts: Vec<_> = parts.into_iter().flatten().cloned().collect();
            parts.join(" \u{b7} ").into()
        })
        .wide(260.)
        .column("admin.organization.former.departedOn", |person, cx| {
            day(person.departed_at, cx)
        })
        .by(|person| person.departed_at.unwrap_or_default())
        .wide(130.)
        .asked("admin.organization.former.searchPlaceholder", window, cx)
        .act(
            "rehire",
            "undo",
            "admin.organization.former.restore",
            restore,
        )
        .may(|person, _| !person.erased)
        .act("erase", "delete", "admin.organization.former.erase", erase)
        .may(|person, _| !person.erased)
        .says("person", "admin.organization.former.none", None)
        .follows(&["organization.member"], cx)
    })
}

pub fn role(role: &str, cx: &App) -> SharedString {
    cx.text(&format!("admin.organization.role.{role}"))
}
pub fn standing(state: &str, cx: &App) -> AnyElement {
    let tone = match state {
        "active" => Tone::Good,
        "suspended" => Tone::Look,
        _ => Tone::Plain,
    };
    chip_in(
        cx.text(&format!("admin.organization.state.{state}")),
        tone,
        cx,
    )
}

fn open_person(
    board: &mut Board<People>,
    id: &str,
    window: &mut Window,
    cx: &mut Context<Board<People>>,
) {
    let id = id.to_owned();
    let marked = id.clone();
    let list = board.sheet.members.clone();
    list.update(cx, |list, cx| list.mark(Some(marked), cx));
    board.beside::<Person>(id.clone(), window, cx, |_, _| Person::new(id));
}

/// Suspending keeps someone out at once: that is asked first. Letting them in again is not.
fn set_state(
    board: &mut Board<People>,
    people: Vec<Member>,
    state: &'static str,
    window: &mut Window,
    cx: &mut Context<Board<People>>,
) {
    let count = people.len();
    let ids: Vec<_> = people.into_iter().map(|person| person.user_id).collect();
    let list = board.sheet.members.clone();
    list.update(cx, |list, cx| list.choose_none(cx));
    let work = move |api: &Api| {
        for user_id in &ids {
            api.call::<MemberUpdate>(&MemberUpdateInput {
                user_id: user_id.clone(),
                role: None,
                state: Some(state.into()),
            })?;
        }
        Ok(())
    };
    if state == "active" {
        return board.act("admin.people.reactivated", window, cx, move |api| work(api));
    }
    let words = (
        counted("admin.people.suspend.title", count, cx),
        cx.text("admin.people.suspend.lead"),
        cx.text("admin.organization.users.suspend"),
    );
    board.sure(words, true, "admin.people.suspended", window, cx, work);
}

fn invite(board: &mut Board<People>, window: &mut Window, cx: &mut Context<Board<People>>) {
    let owner = Workspace::of(cx).me.workspace.as_ref();
    let owner = owner.is_some_and(|organization| organization.role == "owner");
    let whole = Known::is_whole(cx);
    let roles: Vec<_> = choices("admin.organization.role.", ROLES, cx)
        .into_iter()
        .filter(|role| match role.value.as_str() {
            "owner" => owner,
            "admin" => whole,
            _ => true,
        })
        .collect();
    let departments = Known::of(cx).departments.clone();
    let form = Form::new(window, cx, |form| {
        form.line("email", "admin.organization.email", "")
            .needed()
            .one("role", "admin.organization.role", "member", roles);
        if !departments.is_empty() {
            form.pick(
                "department",
                "admin.organization.departments.primaryDepartment",
                "",
                departments,
            )
            .needed()
            .when("role", &["member", "admin", "owner"]);
        }
        form.yes("link", "admin.organization.users.inviteByLink", true)
            .help("admin.people.invite.link");
    });
    board.ask_then(
        asking(
            "admin.organization.users.invite",
            "admin.organization.users.send",
            cx,
        ),
        form,
        window,
        cx,
        |api, given| {
            api.call::<InvitationCreate>(&InvitationCreateInput {
                email: given.text("email"),
                role: given.some("role"),
                link: given.yes("link").then_some(true),
                destination: None,
                primary_department_id: given.some("department"),
            })
        },
        |_, invitation, window, cx| shown(invitation.link, &invitation.email, window, cx),
    );
}
/// An invitation's link is shown this once; without one, an e-mail went out.
fn shown(link: Option<String>, email: &str, window: &mut Window, cx: &mut App) {
    match link {
        Some(link) => secret(
            cx.text("admin.organization.users.inviteLinkTitle"),
            cx.text("admin.organization.users.inviteLinkLead"),
            link,
            window,
            cx,
        ),
        None => {
            let said = with(
                "admin.organization.users.inviteCreatedNotice",
                "email",
                email,
                cx,
            );
            toast(said, window, cx);
        }
    }
}
fn renew(
    board: &mut Board<People>,
    invitation: &Invitation,
    window: &mut Window,
    cx: &mut Context<Board<People>>,
) {
    let input = InvitationCreateInput {
        email: invitation.email.clone(),
        role: Some(invitation.role.clone()),
        link: Some(true),
        destination: None,
        primary_department_id: invitation.primary_department_id.clone(),
    };
    let work = move |api: &Api| api.call::<InvitationCreate>(&input);
    board.act_then(window, cx, work, |_, invitation, window, cx| {
        shown(invitation.link, &invitation.email, window, cx);
    });
}

fn rehire(
    board: &mut Board<People>,
    person: Member2,
    window: &mut Window,
    cx: &mut Context<Board<People>>,
) {
    let roles = choices("admin.organization.role.", ["member", "admin", "guest"], cx);
    let before = if person.role == "owner" {
        "member"
    } else {
        &person.role
    }
    .to_owned();
    let form = Form::new(window, cx, |form| {
        form.note("admin.organization.former.restoreLead").one(
            "role",
            "admin.organization.role",
            &before,
            roles,
        );
    });
    let title = with(
        "admin.organization.former.restoreTitle",
        "name",
        &person.name,
        cx,
    );
    let ask = Ask::new(title, cx.text("admin.organization.former.restore"));
    let said = "admin.people.restored";
    board.ask(ask, form, said, window, cx, move |api, given| {
        api.call::<MemberRehire>(&MemberRehireInput {
            user_id: person.user_id.clone(),
            role: given.some("role"),
        })
    });
}
fn erase(
    board: &mut Board<People>,
    person: Member2,
    window: &mut Window,
    cx: &mut Context<Board<People>>,
) {
    let agreed = cx.text("admin.organization.former.eraseConfirm");
    let form = Form::new(window, cx, |form| {
        form.note("admin.organization.former.eraseLead")
            .ticks(
                "sure",
                "admin.people.erase.sure",
                [],
                vec![("yes", agreed).into()],
            )
            .needed();
    });
    let title = with(
        "admin.organization.former.eraseTitle",
        "name",
        &person.name,
        cx,
    );
    let ask = asking_twice(title, "admin.organization.former.erase", cx);
    board.ask(
        ask,
        form,
        "admin.people.erased",
        window,
        cx,
        move |api, _| {
            api.call::<MemberErase>(&MemberEraseInput {
                user_id: person.user_id.clone(),
                confirm: true,
            })
        },
    );
}
impl Sheet for People {
    type Read = Standing;
    const FOLLOWS: &'static [&'static str] = &["organization.", "identity.account"];

    fn read(&self, _: &Route, _: &App) -> Reading<Standing> {
        reading(|api| {
            let report = api.call::<PasswordReport>(&PasswordReportInput::default());
            let accounts = report.map(|report| report.accounts).unwrap_or_default();
            let waiting = accounts
                .into_iter()
                .filter(|account| !account.password && account.passkeys == 0)
                .map(|account| account.user_id)
                .collect();
            Ok(Standing {
                seats: api.call::<SeatsGet>(&SeatsGetInput::default()).ok(),
                waiting: Arc::new(waiting),
            })
        })
    }
    fn title(&self, _: Option<&Standing>, cx: &App) -> SharedString {
        cx.text("admin.page.organization.users")
    }
    fn tabs(&self, _: &Standing) -> Vec<(&'static str, &'static str)> {
        vec![
            ("active", "admin.people.members"),
            ("invitations", "admin.organization.invitations.title"),
            ("former", "admin.organization.former.title"),
        ]
    }
    fn actions(_: &Board<Self>, read: &Standing, cx: &mut Context<Board<Self>>) -> Parts {
        let mut parts: Parts = vec![];
        if let Some(seats) = &read.seats {
            let given = [
                ("active", seats.active_seats.into()),
                ("limit", seats.limit.into()),
                ("percent", seats.utilization_percent.into()),
            ];
            let used = cx.text_with("admin.organization.seats.usage", &given);
            parts.push(quiet(used, cx).into_any_element());
        }
        if !read.waiting.is_empty() {
            let waiting = read.waiting.clone();
            parts.push(
                press(
                    "activate-all",
                    "admin.organization.users.issueBatchActivation",
                    cx,
                )
                .on_click(cx.listener(move |board, _, window, cx| {
                    ways_in::activate_all(board, &waiting, window, cx);
                }))
                .into_any_element(),
            );
        }
        parts.push(
            press("import", "admin.organization.csv.title", cx)
                .on_click(|_, window, cx| go("organization.csvImport", window, cx))
                .into_any_element(),
        );
        parts.push(
            press_first("invite", "admin.organization.users.invite", cx)
                .on_click(cx.listener(|board, _, window, cx| invite(board, window, cx)))
                .into_any_element(),
        );
        parts
    }
    fn draw(
        board: &Board<Self>,
        _: &Standing,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let sheet = &board.sheet;
        Body::Whole(match board.tab() {
            "invitations" => sheet.invitations.clone().into_any_element(),
            "former" => column()
                .size_full()
                .child(
                    div()
                        .flex_none()
                        .px(px(16.))
                        .children(managed(&sheet.settings, cx)),
                )
                .child(div().flex_1().min_h_0().child(sheet.former.clone()))
                .into_any_element(),
            _ => sheet.members.clone().into_any_element(),
        })
    }
    fn went(board: &mut Board<Self>, window: &mut Window, cx: &mut Context<Board<Self>>) {
        if let Some(id) = board.at.get("user").map(str::to_owned) {
            open_person(board, &id, window, cx);
        } else if board.is_beside().is_none() {
            let list = board.sheet.members.clone();
            list.update(cx, |list, cx| list.mark(None, cx));
        }
    }
    fn again(&mut self, cx: &mut Context<Board<Self>>) {
        self.members.update(cx, |list, cx| list.again(cx));
        self.invitations.update(cx, |list, cx| list.again(cx));
        self.former.update(cx, |list, cx| list.again(cx));
    }
}
