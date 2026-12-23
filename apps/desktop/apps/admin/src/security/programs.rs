//! Security, App access control: the programs people gave access to their accounts, and the accounts the organization
//! gives programs of its own.

use super::activity::{Activity, Doer};
use crate::common::*;
use ows_api::{
    Capability,
    authorization::{GrantList, GrantListInput},
    drive::{AdminFileGet, AdminFileGetInput},
    identity::{
        ClientList, ClientListInput, ClientPolicy, ClientPolicyInput, ServiceaccountCreate,
        ServiceaccountCreateInput, ServiceaccountList, ServiceaccountListInput,
        ServiceaccountRevoke, ServiceaccountRevokeInput, ServiceaccountRotate,
        ServiceaccountRotateInput, ServiceaccountRotateOutput, ServiceaccountUpdate,
        ServiceaccountUpdateInput,
        app_list::Rules,
        client_list::Client,
        client_policy::{Audience, Rules as NewRules},
        serviceaccount_list::Account,
    },
};

pub struct Programs {
    clients: Entity<Records<Client>>,
    accounts: Entity<Records<Account>>,
}

const SCOPES: [(&str, &str); 3] = [
    ("read", "admin.identity.sa.scopeRead"),
    ("write", "admin.identity.sa.scopeWrite"),
    ("administer", "admin.identity.sa.scopeAdminister"),
];
fn scopes_of(account: &Account, cx: &App) -> SharedString {
    let names = SCOPES
        .iter()
        .filter(|(scope, _)| account.scopes.iter().any(|one| one == scope))
        .map(|(_, name)| cx.text(name).to_string());
    let names = names.collect::<Vec<_>>().join(" \u{b7} ");
    if names.is_empty() {
        cx.text("admin.identity.sa.noScopes")
    } else {
        names.into()
    }
}
fn policy(client: &Client, cx: &App) -> SharedString {
    cx.text(match client.policy.as_deref() {
        Some("trusted") => "admin.identity.apps.trusted",
        Some("blocked") => "admin.identity.apps.blocked",
        _ => "admin.identity.apps.unrestricted",
    })
}
/// What a program is held to, in a line.
fn rules_of(rules: Option<&Rules>, cx: &App) -> SharedString {
    let mut parts: Vec<SharedString> = vec![];
    if let Some(rules) = rules {
        if rules.read_only == Some(true) {
            parts.push(cx.text("admin.identity.apps.ruleReadOnly"));
        }
        let several = [
            ("admin.identity.apps.ruleToolsets", &rules.allowed_toolsets),
            (
                "admin.identity.apps.ruleBlockedLabels",
                &rules.blocked_sensitivity_labels,
            ),
        ];
        for (text, list) in several {
            if let Some(list) = list.as_ref().filter(|list| !list.is_empty()) {
                parts.push(with(text, "list", list.join(", "), cx));
            }
        }
        if let Some(audience) = rules
            .audience
            .as_ref()
            .filter(|one| one.everyone != Some(true))
        {
            let count = [&audience.users, &audience.groups, &audience.departments];
            let count = count.into_iter().flatten().map(Vec::len).sum();
            if count > 0 {
                parts.push(counted("admin.identity.apps.ruleAudienceScoped", count, cx));
            }
        }
    }
    if parts.is_empty() {
        cx.text("admin.identity.apps.rulesNone")
    } else {
        let parts: Vec<_> = parts.iter().map(SharedString::as_str).collect();
        parts.join(" \u{b7} ").into()
    }
}

impl Made for Programs {
    fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        Self {
            clients: clients(window, cx),
            accounts: accounts(window, cx),
        }
    }
}

fn clients(window: &mut Window, cx: &mut Context<Board<Programs>>) -> Entity<Records<Client>> {
    let rules = on_one(cx, ask_rules);
    let set = |policy: Option<&'static str>, cx: &Context<Board<Programs>>| {
        on_one(cx, move |board, client: Client, window, cx| {
            set_policy(board, client, policy, window, cx);
        })
    };
    let (trust, free) = (set(Some("trusted"), cx), set(None, cx));
    let blocks = set(Some("blocked"), cx);
    let is = |client: &Client, policy: &str| client.policy.as_deref() == Some(policy);
    cx.new(|cx| {
        Records::<Client>::new(
            |client| client.id.clone(),
            |api, _| Ok(api.call::<ClientList>(&ClientListInput::default())?.into()),
            window,
            cx,
        )
        .column("admin.identity.apps.app", |one, _| one.name.clone().into())
        .drawn(|one, cx| two(one.name.clone(), one.uri.clone().unwrap_or_default(), cx))
        .column("admin.identity.apps.rules", |one, cx| {
            rules_of(one.rules.as_ref(), cx)
        })
        .wide(220.)
        .column("admin.identity.apps.policy", policy)
        .drawn(move |one, cx| {
            let tone = match one.policy.as_deref() {
                Some("trusted") => Tone::Good,
                Some("blocked") => Tone::Bad,
                _ => Tone::Plain,
            };
            chip_in(policy(one, cx), tone, cx)
        })
        .wide(120.)
        .column("admin.identity.apps.people", |one, _| {
            one.people.to_string().into()
        })
        .by(|one| one.people)
        .wide(80.)
        .column("admin.identity.apps.registered", |one, cx| {
            day(Some(one.registered_at), cx)
        })
        .by(|one| one.registered_at)
        .wide(120.)
        .searched("ui.search", window, cx)
        .act("rules", "tune", "admin.identity.apps.editRules", rules)
        .act("trust", "check_circle", "admin.programs.trust", trust)
        .may(move |one, _| !is(one, "trusted"))
        .act("free", "undo", "admin.programs.free", free)
        .may(|one, _| one.policy.is_some())
        .act("block", "block", "admin.programs.block", blocks)
        .may(move |one, _| !is(one, "blocked"))
        .says(
            "apps",
            "admin.identity.apps.none",
            Some("admin.identity.apps.lead"),
        )
        .follows(&["identity."], cx)
    })
}
fn set_policy(
    board: &mut Board<Programs>,
    client: Client,
    policy: Option<&'static str>,
    window: &mut Window,
    cx: &mut Context<Board<Programs>>,
) {
    let name = client.name.clone();
    let work = move |api: &Api| {
        // Nothing takes the organization's word back, which the typed call would leave out.
        let input = serde_json::json!({ "id": client.id, "policy": policy });
        api.call_value(ClientPolicy::ID, &input)
    };
    if policy != Some("blocked") {
        return board.act("ui.saved", window, cx, work);
    }
    let words = (
        with("admin.programs.block.title", "name", &name, cx),
        cx.text("admin.programs.block.lead"),
        cx.text("admin.programs.block"),
    );
    board.sure(words, true, "ui.saved", window, cx, work);
}
fn ask_rules(
    board: &mut Board<Programs>,
    client: Client,
    window: &mut Window,
    cx: &mut Context<Board<Programs>>,
) {
    let rules = client.rules.clone().unwrap_or_default();
    let audience = rules.audience.clone().unwrap_or_default();
    let some = |list: &Option<Vec<String>>| list.clone().unwrap_or_default();
    let (users, groups) = (some(&audience.users), some(&audience.groups));
    let departments = some(&audience.departments);
    let all = users.is_empty() && groups.is_empty() && departments.is_empty();
    let people = Known::colleagues("", cx);
    let known = Known::of(cx);
    let (every_group, every_department) = (known.groups.clone(), known.departments.clone());
    let form = Form::new(window, cx, |form| {
        let reach = [
            ("everyone", "admin.identity.apps.audienceEveryone"),
            ("some", "admin.identity.apps.audienceRestricted"),
        ];
        let reach = reach.map(|(value, name)| Choice::from((value, form.app().text(name))));
        let tools = some(&rules.allowed_toolsets).join(", ");
        let labels = some(&rules.blocked_sensitivity_labels).join(", ");
        let whom = if all { "everyone" } else { "some" };
        form.yes(
            "read",
            "admin.identity.apps.readOnlyLabel",
            rules.read_only == Some(true),
        )
        .help("admin.identity.apps.readOnlyHint")
        .line("tools", "admin.identity.apps.allowedToolsetsLabel", &tools)
        .hint("drive, office")
        .help("admin.identity.apps.allowedToolsetsHint")
        .line("labels", "admin.identity.apps.blockedLabelsLabel", &labels)
        .help("admin.identity.apps.blockedLabelsHint")
        .open(
            "reach",
            "admin.identity.apps.audienceLabel",
            whom,
            reach.into(),
        )
        .ticks("groups", "admin.programs.groups", groups, every_group)
        .when("reach", &["some"])
        .ticks(
            "departments",
            "admin.programs.departments",
            departments,
            every_department,
        )
        .when("reach", &["some"])
        .ticks("users", "admin.programs.people", users, people)
        .when("reach", &["some"]);
    });
    let title = with(
        "admin.identity.apps.rulesDialogTitle",
        "app",
        &client.name,
        cx,
    );
    let ask = Ask::new(title, cx.text("admin.identity.apps.saveRules")).width(560.);
    board.ask(ask, form, "ui.saved", window, cx, move |api, given| {
        let some = |list: Vec<String>| Some(list).filter(|list| !list.is_empty());
        let audience = Audience {
            everyone: None,
            users: some(given.many("users")),
            groups: some(given.many("groups")),
            departments: some(given.many("departments")),
        };
        let rules = NewRules {
            audience: Some(audience).filter(|audience| *audience != Audience::default()),
            allowed_toolsets: some(given.apart("tools")),
            read_only: given.yes("read").then_some(true),
            blocked_sensitivity_labels: some(given.apart("labels")),
        };
        api.call::<ClientPolicy>(&ClientPolicyInput {
            id: client.id.clone(),
            policy: None,
            rules: Some(Some(rules).filter(|rules| *rules != NewRules::default())),
        })
    });
}

fn accounts(window: &mut Window, cx: &mut Context<Board<Programs>>) -> Entity<Records<Account>> {
    let edit = on_one(cx, |board, one, window, cx| {
        ask_account(board, Some(one), window, cx)
    });
    let (stop, start) = (on_one(cx, turn), on_one(cx, turn));
    let (rotate, revoke) = (on_one(cx, rotate), on_one(cx, revoke));
    let watch = on_one(
        cx,
        |board: &mut Board<Programs>, one: Account, window, cx| {
            let doer = Doer::Service(one.id.clone());
            board.beside::<Activity>(one.id, window, cx, move |window, cx| {
                Activity::new(doer, one.name, window, cx)
            });
        },
    );
    let reach = on_one(cx, show_reach);
    cx.new(|cx| {
        Records::<Account>::new(
            |account| account.id.clone(),
            |api, _| {
                let input = ServiceaccountListInput::default();
                Ok(api.call::<ServiceaccountList>(&input)?.accounts.into())
            },
            window,
            cx,
        )
        .column("admin.identity.sa.name", |one, _| one.name.clone().into())
        .drawn(|one, cx| two(one.name.clone(), one.purpose.clone(), cx))
        .column("admin.identity.sa.responsible", |one, _| {
            one.responsible.name.clone().into()
        })
        .wide(140.)
        .column("admin.identity.sa.may", scopes_of)
        .wide(130.)
        .column("admin.identity.sa.credentials", credential)
        .wide(170.)
        .column("admin.identity.sa.lastCalled", |one, cx| {
            one.used_at.map_or_else(
                || cx.text("admin.identity.sa.never"),
                |at| when(Some(at), cx),
            )
        })
        .by(|one| one.used_at.unwrap_or_default())
        .wide(140.)
        .column("admin.identity.sa.state", |one, cx| {
            cx.text(&format!("admin.identity.sa.{}", one.state))
        })
        .drawn(|one, cx| {
            let tone = if one.state == "active" {
                Tone::Good
            } else {
                Tone::Plain
            };
            chip_in(
                cx.text(&format!("admin.identity.sa.{}", one.state)),
                tone,
                cx,
            )
        })
        .wide(90.)
        .searched("ui.search", window, cx)
        .act(
            "activity",
            "history",
            "admin.identity.agents.sa.activity",
            watch,
        )
        .act("reach", "visibility", "admin.programs.reach", reach)
        .act("edit", "edit", "admin.identity.sa.edit", edit)
        .act("rotate", "key", "admin.identity.sa.rotate", rotate)
        .act("revoke", "close", "admin.identity.sa.revoke", revoke)
        .may(|one, _| !one.credentials.is_empty())
        .act("disable", "block", "admin.identity.sa.disable", stop)
        .may(|one, _| one.state == "active")
        .act("enable", "check_circle", "admin.identity.sa.enable", start)
        .may(|one, _| one.state != "active")
        .says(
            "smart_toy",
            "admin.identity.sa.none",
            Some("admin.identity.sa.lead"),
        )
        .follows(&["identity."], cx)
    })
}
fn credential(account: &Account, cx: &App) -> SharedString {
    let Some(last) = account.credentials.last() else {
        return cx.text("admin.identity.sa.never");
    };
    let kind = cx.text(if last.kind == "key" {
        "admin.identity.sa.key"
    } else {
        "admin.identity.sa.secret"
    });
    format!("{kind} \u{b7} {}", day(Some(last.created_at), cx)).into()
}
fn turn(
    board: &mut Board<Programs>,
    one: Account,
    window: &mut Window,
    cx: &mut Context<Board<Programs>>,
) {
    let (name, stops) = (one.name.clone(), one.state == "active");
    let work = move |api: &Api| {
        let state = if stops { "disabled" } else { "active" };
        api.call::<ServiceaccountUpdate>(&ServiceaccountUpdateInput {
            id: one.id.clone(),
            expected_version: one.version,
            state: Some(state.into()),
            ..Default::default()
        })
    };
    if !stops {
        return board.act("ui.saved", window, cx, work);
    }
    let words = (
        with("admin.programs.disable.title", "name", &name, cx),
        cx.text("admin.programs.disable.lead"),
        cx.text("admin.identity.sa.disable"),
    );
    board.sure(words, true, "ui.saved", window, cx, work);
}
fn revoke(
    board: &mut Board<Programs>,
    one: Account,
    window: &mut Window,
    cx: &mut Context<Board<Programs>>,
) {
    let words = (
        with("admin.identity.sa.revokeTitle", "name", &one.name, cx),
        with("admin.identity.sa.revokeNotice", "name", &one.name, cx),
        cx.text("admin.identity.sa.revoke"),
    );
    board.sure(words, true, "ui.saved", window, cx, move |api| {
        api.call::<ServiceaccountRevoke>(&ServiceaccountRevokeInput {
            id: one.id.clone(),
            credential: None,
        })
    });
}

/// The kind of credential a program signs in with, for a new account and for a new credential.
fn ask_credential(form: &mut Making<'_, '_>) {
    let kinds = [
        (
            "secret",
            "admin.identity.sa.secret",
            "admin.identity.sa.secretNote",
        ),
        ("key", "admin.identity.sa.key", "admin.identity.sa.keyNote"),
    ];
    let kinds = kinds.map(|(kind, name, lead)| {
        Choice::from((kind, form.app().text(name))).with(form.app().text(lead))
    });
    form.open(
        "credential",
        "admin.identity.sa.credential",
        "secret",
        kinds.into(),
    )
    .lines("key", "admin.identity.sa.publicKey", "")
    .needed()
    .hint(r#"{"kty":"OKP","crv":"Ed25519","x":"..."}"#)
    .when("credential", &["key"]);
}
fn key_of(given: &Given) -> Answer<Option<Value>> {
    if given.text("credential") != "key" {
        return Ok(None);
    }
    let key = serde_json::from_str(&given.text("key"));
    // What is no JSON goes as it is, and the workspace says in the person's language what is wrong with it.
    Ok(Some(
        key.unwrap_or_else(|_| Value::String(given.text("key"))),
    ))
}
fn show_issued(made: ServiceaccountRotateOutput, window: &mut Window, cx: &mut App) {
    let title = with(
        "admin.identity.sa.issuedTitle",
        "name",
        &made.account.name,
        cx,
    );
    let mut words = cx
        .text(if made.credential.secret.is_some() {
            "admin.identity.sa.secretOnce"
        } else {
            "admin.identity.sa.keyRegistered"
        })
        .to_string();
    if let Some(until) = made.previous_valid_until {
        let until = when(Some(until), cx);
        words += " ";
        words += &with("admin.identity.sa.previousUntil", "date", until, cx);
    }
    let values = vec![
        ("copy-id", "admin.identity.sa.clientId", made.account.id),
        (
            "copy-secret",
            "admin.identity.sa.clientSecret",
            made.credential.secret.unwrap_or_default(),
        ),
        (
            "copy-address",
            "admin.identity.sa.tokenEndpoint",
            made.token_endpoint,
        ),
    ];
    handed(title, words, values, window, cx);
}
fn ask_account(
    board: &mut Board<Programs>,
    one: Option<Account>,
    window: &mut Window,
    cx: &mut Context<Board<Programs>>,
) {
    let before = one.clone().unwrap_or(Account {
        scopes: vec!["read".into(), "write".into()],
        ..Default::default()
    });
    let people = Known::colleagues("", cx);
    let form = Form::new(window, cx, |form| {
        let scopes = SCOPES.map(|(scope, name)| {
            let choice = Choice::from((scope, form.app().text(name)));
            if scope == "administer" {
                choice.with(form.app().text("admin.identity.sa.administerNote"))
            } else {
                choice
            }
        });
        form.line("name", "admin.identity.sa.name", &before.name)
            .needed()
            .lines("purpose", "admin.identity.sa.purpose", &before.purpose)
            .needed()
            .pick(
                "responsible",
                "admin.identity.sa.responsible",
                &before.responsible.id,
                people,
            )
            .needed()
            .ticks(
                "scopes",
                "admin.identity.sa.may",
                before.scopes.clone(),
                scopes.into(),
            );
        if one.is_none() {
            ask_credential(form);
        }
        form.note("admin.identity.sa.reachNote");
    });
    let (title, action) = match &one {
        Some(one) => (
            with("admin.identity.sa.editTitle", "name", &one.name, cx),
            "admin.save",
        ),
        None => (
            cx.text("admin.identity.sa.create"),
            "admin.identity.sa.create",
        ),
    };
    let ask = Ask::new(title, cx.text(action)).width(560.);
    let work = move |api: &Api, given: &Given| match &one {
        Some(one) => api
            .call::<ServiceaccountUpdate>(&ServiceaccountUpdateInput {
                id: one.id.clone(),
                expected_version: one.version,
                name: given.some("name"),
                purpose: given.some("purpose"),
                responsible: given.some("responsible"),
                scopes: Some(given.many("scopes")),
                ..Default::default()
            })
            .map(|_| None),
        None => {
            let made = api.call::<ServiceaccountCreate>(&ServiceaccountCreateInput {
                name: given.text("name"),
                purpose: given.text("purpose"),
                responsible: given.text("responsible"),
                scopes: Some(given.many("scopes")),
                public_key: key_of(given)?,
            })?;
            Ok(Some(ServiceaccountRotateOutput {
                account: made.account,
                credential: made.credential,
                token_endpoint: made.token_endpoint,
                previous_valid_until: None,
            }))
        }
    };
    board.ask_then(ask, form, window, cx, work, |board, made, window, cx| {
        board.touched(cx);
        toast(cx.text("ui.saved"), window, cx);
        if let Some(made) = made {
            show_issued(made, window, cx);
        }
    });
}
fn rotate(
    board: &mut Board<Programs>,
    one: Account,
    window: &mut Window,
    cx: &mut Context<Board<Programs>>,
) {
    let until = one
        .credentials
        .iter()
        .filter_map(|credential| credential.expires_at);
    let until = until.fold(None, |last: Option<f64>, at| {
        Some(last.map_or(at, |last| last.max(at)))
    });
    let form = Form::new(window, cx, |form| {
        form.note("admin.identity.sa.rotateLead");
        if until.is_some() {
            let date = when(until, form.app());
            let words = with("admin.identity.sa.rotateAlready", "date", date, form.app());
            form.note_of(words);
        }
        let overlaps = [
            ("longest", "admin.identity.sa.overlapLongest"),
            ("3600", "admin.identity.sa.overlapHour"),
            ("0", "admin.identity.sa.overlapNone"),
        ];
        let overlaps = overlaps.map(|(value, name)| Choice::from((value, form.app().text(name))));
        form.open(
            "overlap",
            "admin.identity.sa.overlap",
            "longest",
            overlaps.into(),
        );
        ask_credential(form);
    });
    let title = with("admin.identity.sa.rotateTitle", "name", &one.name, cx);
    let ask = Ask::new(title, cx.text("admin.identity.sa.rotate")).width(560.);
    let work = move |api: &Api, given: &Given| {
        api.call::<ServiceaccountRotate>(&ServiceaccountRotateInput {
            id: one.id.clone(),
            overlap_seconds: given.whole("overlap"),
            public_key: key_of(given)?,
        })
    };
    board.ask_then(ask, form, window, cx, work, |board, made, window, cx| {
        board.touched(cx);
        show_issued(made, window, cx);
    });
}
/// What an account was given a role on by name.
fn show_reach(
    board: &mut Board<Programs>,
    one: Account,
    window: &mut Window,
    cx: &mut Context<Board<Programs>>,
) {
    let title = with("admin.identity.sa.reachTitle", "name", &one.name, cx);
    let work = move |api: &Api| {
        let subject = ows_api::authorization::grant_list::Subject {
            kind: "user".into(),
            id: one.id,
        };
        let input = GrantListInput { subject };
        let grants = api
            .call::<GrantList>(&input)?
            .grants
            .into_iter()
            .map(|grant| {
                let file = (grant.r#type == "drive.file").then(|| {
                    let id = grant.id.clone();
                    api.call::<AdminFileGet>(&AdminFileGetInput { id }).ok()
                });
                let name = file.flatten().map(|file| file.file.name);
                (name.unwrap_or(grant.id), grant.r#type, grant.role)
            });
        Ok(grants.collect::<Vec<_>>())
    };
    board.act_then(window, cx, work, move |_, grants, window, cx| {
        tell(
            title.clone(),
            520.,
            move |_, cx| {
                let none = grants.is_empty();
                let rows: Parts = grants
                    .iter()
                    .map(|(name, kind, role)| {
                        let role = cx.text(&format!("admin.identity.sa.role.{role}"));
                        let role = state(role, Tone::Plain, cx).into_any_element();
                        let kind = SharedString::from(kind.clone());
                        line(None, name.clone(), [kind], vec![role], cx).into_any_element()
                    })
                    .collect();
                column()
                    .gap(px(10.))
                    .child(lead("admin.identity.sa.reachLead", cx))
                    .children(none.then(|| lead("admin.identity.sa.reachNone", cx)))
                    .child(lines(rows, cx))
                    .into_any_element()
            },
            window,
            cx,
        );
    });
}

impl Sheet for Programs {
    type Read = ();

    fn read(&self, _: &Route, _: &App) -> Reading<()> {
        nothing()
    }
    fn title(&self, _: Option<&()>, cx: &App) -> SharedString {
        cx.text("admin.page.security.apps")
    }
    fn tabs(&self, (): &()) -> Vec<(&'static str, &'static str)> {
        vec![
            ("apps", "admin.identity.apps.people.title"),
            ("accounts", "admin.identity.sa.title"),
        ]
    }
    fn actions(board: &Board<Self>, (): &(), cx: &mut Context<Board<Self>>) -> Parts {
        if board.tab() != "accounts" {
            return vec![];
        }
        vec![first(
            "create",
            "admin.identity.sa.create",
            cx,
            |board, window, cx| {
                ask_account(board, None, window, cx);
            },
        )]
    }
    fn draw(board: &Board<Self>, (): &(), _: &mut Window, cx: &mut Context<Board<Self>>) -> Body {
        if board.tab() == "accounts" {
            let above = vec![lead("admin.identity.sa.lead", cx)];
            filling(above, board.sheet.accounts.clone())
        } else {
            let above = vec![lead("admin.identity.apps.lead", cx)];
            filling(above, board.sheet.clients.clone())
        }
    }
    fn again(&mut self, cx: &mut Context<Board<Self>>) {
        self.clients.update(cx, |list, cx| list.again(cx));
        self.accounts.update(cx, |list, cx| list.again(cx));
    }
}
