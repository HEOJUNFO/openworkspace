//! Security, how members sign in: the second step and security keys, passwords, how long a sign-in lasts, encrypted
//! connections, and the outside domains the organization trusts. The rules are settings; what stands beside them is
//! what an administrator looks at while deciding.

use crate::{common::*, directory::people::everyone};
use ows_api::{
    identity::{
        MemberPasskeyList, MemberPasskeyListInput, PasswordReport, PasswordReportInput,
        TransportGet, TransportGetInput, TransportGetOutput, password_report::Account,
    },
    organization::{
        GroupList, GroupListInput, MemberList, MemberListInput, TrusteddomainAdd,
        TrusteddomainAddInput, TrusteddomainList, TrusteddomainListInput, TrusteddomainRemove,
        TrusteddomainRemoveInput, member_list::Member, trusteddomain_list::Domain,
    },
};

const STEPS: &[&str] = &[
    "identity.secondStep",
    "identity.secondStepFrom",
    "identity.secondStepEnrollmentDays",
    "identity.securityKey",
];

/// The second step and security keys, for all and for groups, and help for someone who is locked out.
pub struct Authentication {
    settings: Entity<Settings>,
    groups: Entity<Records<Group>>,
    people: Entity<Records<Member>>,
}
#[derive(Clone)]
struct Group {
    id: String,
    name: String,
    description: String,
}
impl Made for Authentication {
    fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let opened = on(cx, |board: &mut Board<Self>, group: Group, window, cx| {
            board.beside::<Rules>(group.id.clone(), window, cx, |window, cx| {
                Rules::new(group.id, group.name, window, cx)
            });
        });
        let groups = cx.new(|cx| {
            Records::<Group>::new(
                |group| group.id.clone(),
                |api, _| {
                    let groups = api.call::<GroupList>(&GroupListInput::default())?;
                    let groups = groups.into_iter().map(|group| Group {
                        id: group.id,
                        name: group.name,
                        description: group.description.unwrap_or_default(),
                    });
                    Ok(groups.collect::<Vec<_>>().into())
                },
                window,
                cx,
            )
            .column("admin.identity.auth.group", |group, _| {
                group.name.clone().into()
            })
            .drawn(|group, cx| two(group.name.clone(), group.description.clone(), cx))
            .searched("ui.search", window, cx)
            .opens(move |group, window, cx| opened(group.clone(), window, cx))
            .ordered(0, false)
            .says("group", "admin.identity.auth.noGroups", None)
            .follows(&["organization.group"], cx)
        });
        Self {
            settings: Settings::named(STEPS, window, cx),
            groups,
            people: everyone(window, cx),
        }
    }
}
impl Sheet for Authentication {
    /// The administrators who could no longer sign in if a security key were required of everyone.
    type Read = Vec<String>;
    const FOLLOWS: &'static [&'static str] = &["identity.passkey", "organization.member"];

    fn read(&self, _: &Route, _: &App) -> Reading<Vec<String>> {
        reading(|api| {
            let people = api.call::<MemberList>(&MemberListInput::default())?;
            let administrators = people.into_iter().filter(|person| {
                person.state == "active" && matches!(person.role.as_str(), "owner" | "admin")
            });
            let mut without = vec![];
            for person in administrators {
                let passkeys = api.call::<MemberPasskeyList>(&MemberPasskeyListInput {
                    user_id: person.user_id,
                })?;
                if !passkeys.passkeys.iter().any(|passkey| passkey.security_key) {
                    without.push(person.name);
                }
            }
            Ok(without)
        })
    }
    fn title(&self, _: Option<&Vec<String>>, cx: &App) -> SharedString {
        cx.text("admin.page.identity.authentication")
    }
    fn tabs(&self, _: &Vec<String>) -> Vec<(&'static str, &'static str)> {
        vec![
            ("rules", "admin.signin.organization"),
            ("groups", "admin.identity.auth.groups"),
            ("help", "admin.identity.auth.help"),
        ]
    }
    fn draw(
        board: &Board<Self>,
        without: &Vec<String>,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        match board.tab() {
            "groups" => Body::Whole(
                column()
                    .size_full()
                    .gap(px(10.))
                    .child(quiet(cx.text("admin.identity.auth.groupsLead"), cx))
                    .child(div().flex_1().min_h_0().child(board.sheet.groups.clone()))
                    .into_any_element(),
            ),
            "help" => Body::Whole(
                column()
                    .size_full()
                    .gap(px(10.))
                    .child(quiet(cx.text("admin.identity.auth.helpLead"), cx))
                    .child(div().flex_1().min_h_0().child(board.sheet.people.clone()))
                    .into_any_element(),
            ),
            _ => {
                let lost = (!without.is_empty()).then(|| {
                    let words = cx.text_with(
                        "admin.identity.auth.keylessNotice",
                        &[
                            ("names", without.join(", ").into()),
                            ("count", without.len().into()),
                        ],
                    );
                    note("warning", words, Tone::Look, cx).into_any_element()
                });
                let mut parts: Parts = vec![
                    quiet(cx.text("admin.identity.auth.twoStepLead"), cx).into_any_element(),
                    board.sheet.settings.clone().into_any_element(),
                    quiet(cx.text("admin.identity.auth.keysLead"), cx).into_any_element(),
                ];
                parts.extend(lost);
                Body::Parts(parts)
            }
        }
    }
    fn again(&mut self, cx: &mut Context<Board<Self>>) {
        self.groups.update(cx, |list, cx| list.again(cx));
    }
}

/// What one group is asked for beyond the organization.
struct Rules {
    name: String,
    settings: Entity<Settings>,
}
impl Rules {
    fn new(id: String, name: String, window: &mut Window, cx: &mut App) -> Self {
        let keep = |setting: &ows_api::admin::setting_list::Setting| {
            matches!(
                setting.key.as_str(),
                "identity.secondStep" | "identity.securityKey" | "identity.secondStepApplies"
            )
        };
        Self {
            name,
            settings: Settings::new(Scope::Group(id), keep, window, cx),
        }
    }
}
impl Sheet for Rules {
    type Read = ();

    fn read(&self, _: &Route, _: &App) -> Reading<()> {
        nothing()
    }
    fn title(&self, _: Option<&()>, _: &App) -> SharedString {
        self.name.clone().into()
    }
    fn draw(board: &Board<Self>, (): &(), _: &mut Window, cx: &mut Context<Board<Self>>) -> Body {
        Body::Parts(vec![
            quiet(cx.text("admin.identity.auth.groupsLead"), cx).into_any_element(),
            board.sheet.settings.clone().into_any_element(),
        ])
    }
}

/// The rules of workspace passwords, and how each member's stands against them.
pub struct Passwords {
    settings: Entity<Settings>,
    accounts: Entity<Records<Account>>,
}
const PASSWORDS: &[&str] = &[
    "identity.passwordMinLength",
    "identity.passwordMaxLength",
    "identity.passwordStrong",
    "identity.passwordReuse",
    "identity.passwordHistory",
    "identity.passwordExpiryDays",
    "identity.passwordEnforceNextSignIn",
];
fn on_or_off(on: bool, cx: &App) -> SharedString {
    cx.text(if on {
        "admin.identity.passwords.on"
    } else {
        "admin.identity.passwords.off"
    })
}
impl Made for Passwords {
    fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let opened = on(cx, |board: &mut Board<Self>, id: String, window, cx| {
            use crate::directory::person::Person;
            board.beside::<Person>(id.clone(), window, cx, |_, _| Person::new(id));
        });
        let accounts = cx.new(|cx| {
            Records::<Account>::new(
                |account| account.user_id.clone(),
                |api, _| {
                    let report = api.call::<PasswordReport>(&PasswordReportInput::default())?;
                    Ok(report.accounts.into())
                },
                window,
                cx,
            )
            .column("admin.identity.passwords.member", |one, _| {
                one.name.clone().into()
            })
            .found_by(|one, _| one.email.clone().into())
            .drawn(|one, cx| {
                let known = Known::of(cx).people.get(&one.user_id);
                let picture = known.and_then(|person| person.picture.as_ref());
                who(&one.user_id, &one.name, picture, Some(&one.email), cx)
            })
            .column("admin.identity.passwords.lengthColumn", |one, cx| {
                if one.password {
                    let length = one.length.as_deref().unwrap_or("unknown");
                    cx.text(&format!("admin.identity.passwords.length.{length}"))
                } else {
                    cx.text("admin.identity.passwords.noPassword")
                }
            })
            .drawn(|one, cx| {
                let short = one.password && one.length.as_deref() == Some("short");
                let length = one.length.as_deref().unwrap_or("unknown");
                let words = if one.password {
                    cx.text(&format!("admin.identity.passwords.length.{length}"))
                } else {
                    cx.text("admin.identity.passwords.noPassword")
                };
                chip_in(words, if short { Tone::Look } else { Tone::Plain }, cx)
            })
            .wide(150.)
            .column("admin.identity.passwords.changed", |one, cx| {
                day(one.changed_at, cx)
            })
            .by(|one| one.changed_at.unwrap_or_default())
            .wide(120.)
            .column("admin.identity.passwords.expiredColumn", |one, cx| {
                cx.text(if one.expired {
                    "admin.identity.passwords.yes"
                } else {
                    "admin.identity.passwords.no"
                })
            })
            .wide(80.)
            .column("admin.identity.auth.twoStep", |one, cx| {
                on_or_off(one.second_step, cx)
            })
            .wide(110.)
            .column("admin.identity.auth.keys", |one, cx| {
                on_or_off(one.security_key, cx)
            })
            .wide(110.)
            .searched("admin.organization.users.searchPlaceholder", window, cx)
            .opens(move |one, window, cx| opened(one.user_id.clone(), window, cx))
            .saves("passwords.csv")
            .says("password", "admin.identity.passwords.none", None)
            .follows(&["identity."], cx)
        });
        Self {
            settings: Settings::named(PASSWORDS, window, cx),
            accounts,
        }
    }
}
impl Sheet for Passwords {
    type Read = ();

    fn read(&self, _: &Route, _: &App) -> Reading<()> {
        nothing()
    }
    fn title(&self, _: Option<&()>, cx: &App) -> SharedString {
        cx.text("admin.page.identity.passwords")
    }
    fn tabs(&self, (): &()) -> Vec<(&'static str, &'static str)> {
        vec![
            ("rules", "admin.identity.passwords.policy"),
            ("report", "admin.identity.passwords.report"),
        ]
    }
    fn draw(board: &Board<Self>, (): &(), _: &mut Window, cx: &mut Context<Board<Self>>) -> Body {
        if board.tab() == "report" {
            return Body::Whole(board.sheet.accounts.clone().into_any_element());
        }
        Body::Parts(vec![
            quiet(cx.text("admin.identity.passwords.policyLead"), cx).into_any_element(),
            board.sheet.settings.clone().into_any_element(),
        ])
    }
}

/// How long a sign-in lasts, and where members are signed in.
pub struct Sessions {
    settings: Entity<Settings>,
    people: Entity<Records<Member>>,
}
const SESSIONS: &[&str] = &[
    "identity.sessionMaxHours",
    "identity.appSessionMaxHours",
    "identity.appSessionScope",
    "identity.appSessionTrustedExempt",
];
impl Made for Sessions {
    fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        Self {
            settings: Settings::named(SESSIONS, window, cx),
            people: everyone(window, cx),
        }
    }
}
impl Sheet for Sessions {
    type Read = ();

    fn read(&self, _: &Route, _: &App) -> Reading<()> {
        nothing()
    }
    fn title(&self, _: Option<&()>, cx: &App) -> SharedString {
        cx.text("admin.page.identity.sessions")
    }
    fn tabs(&self, (): &()) -> Vec<(&'static str, &'static str)> {
        vec![
            ("rules", "admin.sessions.length"),
            ("people", "admin.identity.sessions.members.title"),
        ]
    }
    fn draw(board: &Board<Self>, (): &(), _: &mut Window, cx: &mut Context<Board<Self>>) -> Body {
        if board.tab() == "people" {
            return Body::Whole(
                column()
                    .size_full()
                    .gap(px(10.))
                    .child(quiet(cx.text("admin.identity.sessions.members.lead"), cx))
                    .child(div().flex_1().min_h_0().child(board.sheet.people.clone()))
                    .into_any_element(),
            );
        }
        Body::Parts(vec![
            quiet(cx.text("admin.identity.sessions.web.lead"), cx).into_any_element(),
            quiet(cx.text("admin.identity.sessions.apps.lead"), cx).into_any_element(),
            board.sheet.settings.clone().into_any_element(),
        ])
    }
}

/// Whether what arrives has to be encrypted, and how this very request arrived.
pub struct Transport {
    settings: Entity<Settings>,
}
impl Made for Transport {
    fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        Self {
            settings: Settings::named(&["identity.requireEncryptedConnections"], window, cx),
        }
    }
}
impl Sheet for Transport {
    type Read = TransportGetOutput;
    const FOLLOWS: &'static [&'static str] = &["admin.setting."];

    fn read(&self, _: &Route, _: &App) -> Reading<TransportGetOutput> {
        reading(|api| api.call::<TransportGet>(&TransportGetInput::default()))
    }
    fn title(&self, _: Option<&TransportGetOutput>, cx: &App) -> SharedString {
        cx.text("admin.page.identity.transport")
    }
    fn draw(
        board: &Board<Self>,
        found: &TransportGetOutput,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let open = (!found.current_request.encrypted).then(|| {
            let words = cx.text("admin.identity.transport.httpWarning");
            note("warning", words, Tone::Look, cx).into_any_element()
        });
        let via = format!("admin.identity.transport.via.{}", found.current_request.via);
        let proxies = if found.trusted_proxies.is_empty() {
            cx.text("admin.identity.transport.noProxies")
        } else {
            found.trusted_proxies.join(", ").into()
        };
        let mut parts: Parts =
            vec![quiet(cx.text("admin.identity.transport.policyLead"), cx).into_any_element()];
        parts.extend(open);
        parts.push(board.sheet.settings.clone().into_any_element());
        let rows = vec![
            (cx.text("admin.identity.transport.current"), cx.text(&via)),
            (cx.text("admin.identity.transport.proxies"), proxies),
        ];
        let lead = cx.text("admin.identity.transport.postureLead");
        parts.push(
            block(
                cx.text("admin.identity.transport.posture"),
                Some(lead),
                vec![],
                cx,
            )
            .child(facts(rows, cx))
            .into_any_element(),
        );
        Body::Parts(parts)
    }
}

/// The outside domains members may share with, invite from and write to.
pub struct Domains {
    settings: Entity<Settings>,
    domains: Entity<Records<Domain>>,
}
impl Made for Domains {
    fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let remove = on_one(cx, remove_domain);
        let domains = cx.new(|cx| {
            Records::<Domain>::new(
                |domain| domain.domain.clone(),
                |api, _| {
                    let answer =
                        api.call::<TrusteddomainList>(&TrusteddomainListInput::default())?;
                    Ok(answer.domains.into())
                },
                window,
                cx,
            )
            .column("admin.organization.trustedDomains.domain", |one, _| {
                one.domain.clone().into()
            })
            .column("admin.organization.trustedDomains.note", |one, _| {
                one.note.clone().unwrap_or_default().into()
            })
            .wide(260.)
            .column("admin.organization.trustedDomains.added", |one, cx| {
                day(Some(one.added_at), cx)
            })
            .by(|one| one.added_at)
            .wide(130.)
            .act(
                "remove",
                "delete",
                "admin.organization.trustedDomains.remove",
                remove,
            )
            .searched("ui.search", window, cx)
            .says("domain", "admin.organization.trustedDomains.none", None)
            .follows(&["organization.trusteddomain"], cx)
        });
        Self {
            settings: Settings::named(&["organization.trustedDomainsOnly"], window, cx),
            domains,
        }
    }
}
fn remove_domain(
    board: &mut Board<Domains>,
    one: Domain,
    window: &mut Window,
    cx: &mut Context<Board<Domains>>,
) {
    let words = (
        with(
            "admin.organization.trustedDomains.removeTitle",
            "domain",
            &one.domain,
            cx,
        ),
        cx.text("admin.organization.trustedDomains.removeLead"),
        cx.text("admin.organization.trustedDomains.remove"),
    );
    board.sure(words, true, "ui.saved", window, cx, move |api| {
        let domain = one.domain.clone();
        api.call::<TrusteddomainRemove>(&TrusteddomainRemoveInput { domain })
    });
}
impl Sheet for Domains {
    type Read = ();

    fn read(&self, _: &Route, _: &App) -> Reading<()> {
        nothing()
    }
    fn title(&self, _: Option<&()>, cx: &App) -> SharedString {
        cx.text("admin.page.organization.trustedDomains")
    }
    fn actions(_: &Board<Self>, (): &(), cx: &mut Context<Board<Self>>) -> Parts {
        let add = cx.listener(|board: &mut Board<Self>, _, window, cx| {
            let form = Form::new(window, cx, |form| {
                form.note("admin.organization.trustedDomains.addLead")
                    .line("domain", "admin.organization.trustedDomains.domain", "")
                    .needed()
                    .hint("partner.example")
                    .line("note", "admin.organization.trustedDomains.note", "");
            });
            let title = "admin.organization.trustedDomains.add";
            let ask = asking(title, title, cx);
            board.ask(ask, form, "ui.saved", window, cx, |api, given| {
                api.call::<TrusteddomainAdd>(&TrusteddomainAddInput {
                    domain: given.text("domain"),
                    note: given.some("note"),
                })
            });
        });
        vec![
            press_first("add", "admin.organization.trustedDomains.add", cx)
                .on_click(add)
                .into_any_element(),
        ]
    }
    fn draw(board: &Board<Self>, (): &(), _: &mut Window, cx: &mut Context<Board<Self>>) -> Body {
        Body::Whole(
            column()
                .size_full()
                .gap(px(14.))
                .child(quiet(
                    cx.text("admin.organization.trustedDomains.policyLead"),
                    cx,
                ))
                .child(board.sheet.settings.clone())
                .child(div().flex_1().min_h_0().child(board.sheet.domains.clone()))
                .into_any_element(),
        )
    }
    fn again(&mut self, cx: &mut Context<Board<Self>>) {
        self.domains.update(cx, |list, cx| list.again(cx));
    }
}
