//! Account, Admin roles: who administers what, the roles made for it, and the four roles every member has one of.

use super::grants::Grants;
use crate::common::*;
use ows_api::{
    admin::{
        PrivilegesList, PrivilegesListInput, RoleAssignmentAssign, RoleAssignmentAssignInput,
        RoleAssignmentList, RoleAssignmentListInput, RoleAssignmentRevoke,
        RoleAssignmentRevokeInput, RoleCreate, RoleCreateInput, RoleDelete, RoleDeleteInput,
        RoleList, RoleListInput, RoleUpdate, RoleUpdateInput, privileges_list::Privilege,
        role_assignment_assign::Scope as AssignScope, role_assignment_list::Assignment,
        role_get::Role,
    },
    organization::{
        AdminscopeAssign, AdminscopeAssignInput, AdminscopeList, AdminscopeListInput,
        AdminscopeRevoke, AdminscopeRevokeInput, adminscope_assign::Scope as DelegationScope,
        adminscope_list::Scope as Delegation,
    },
};
use std::sync::Arc;

/// What a department's administrator can be given, as the workspace has it.
const DELEGATED: [&str; 13] = [
    "people.manage",
    "departments.manage",
    "departments.membership",
    "settings.department",
    "groups.department",
    "reports.read",
    "adminscopes.manage",
    "departments.connections",
    "departments.nodeGrants",
    "approvals.analytics.read",
    "approvals.templates.manage",
    "projects.policies.draft",
    "identity.sharedagents.manage",
];
const DELEGATES: &str = "adminscopes.manage";

pub struct Roles {
    holders: Entity<Records<Holding>>,
    roles: Entity<Records<Role>>,
}
/// Someone, or a group, who administers something: by a role, or what a department was handed over with.
#[derive(Clone)]
pub struct Holding {
    pub id: String,
    pub kind: String,
    pub holder: String,
    pub name: String,
    pub email: Option<String>,
    pub role: String,
    pub role_name: Option<String>,
    /// The departments and whether what is below them belongs to it. None is all of the organization.
    pub places: Option<Vec<(String, bool)>>,
    pub privileges: Vec<String>,
    pub by: String,
    pub at: f64,
    pub delegated: bool,
}
impl From<Assignment> for Holding {
    fn from(one: Assignment) -> Self {
        let places = one.scopes.into_iter();
        let places = places.map(|scope| (scope.department_id, scope.include_descendants));
        Self {
            name: one
                .principal_name
                .unwrap_or_else(|| one.principal_id.clone()),
            id: one.id,
            kind: one.principal_kind,
            holder: one.principal_id,
            email: one.principal_email,
            role: one.role_id,
            role_name: one.role_name,
            places: (one.scope_kind == "department").then(|| places.collect()),
            privileges: one.effective_privileges.unwrap_or_default(),
            by: one.created_by,
            at: one.created_at as f64,
            delegated: false,
        }
    }
}
impl From<Delegation> for Holding {
    fn from(one: Delegation) -> Self {
        let places = one.scopes.into_iter();
        let places = places.map(|scope| (scope.department_id, scope.include_descendants));
        Self {
            name: one
                .principal_name
                .unwrap_or_else(|| one.principal_id.clone()),
            id: one.id,
            kind: one.principal_kind,
            holder: one.principal_id,
            email: one.principal_email,
            role: one.role,
            role_name: None,
            places: Some(places.collect()),
            privileges: one.privileges,
            by: one.created_by,
            at: one.created_at as f64,
            delegated: true,
        }
    }
}
/// All of them. Which of the two lists the person may read depends on their own role; none at all is a refusal.
pub fn holdings(api: &Api) -> Answer<Vec<Holding>> {
    let delegations = api.call::<AdminscopeList>(&AdminscopeListInput::default());
    let assignments = api.call::<RoleAssignmentList>(&RoleAssignmentListInput::default());
    let mut all: Vec<Holding> = vec![];
    match (delegations, assignments) {
        (Err(error), Err(_)) => return Err(error),
        (delegations, assignments) => {
            if let Ok(answer) = delegations {
                all.extend(answer.scopes.into_iter().map(Holding::from));
            }
            if let Ok(answer) = assignments {
                let known: Vec<_> = all.iter().map(|one| one.id.clone()).collect();
                let new = answer.assignments.into_iter();
                let new = new.filter(|one| !known.contains(&one.id));
                all.extend(new.map(Holding::from));
            }
        }
    }
    Ok(all)
}

/// A role's name: the workspace's own in the person's language, and any other as it was called.
pub fn role_text(id: &str, name: Option<&str>, part: &str, cx: &App) -> SharedString {
    let own = id.strip_prefix("prebuilt:").and_then(|id| {
        let text = format!("admin.organization.admin.role.{id}.{part}");
        cx.language().text_if(&text)
    });
    own.unwrap_or_else(|| name.unwrap_or(id).to_owned().into())
}
pub fn privilege_text(id: &str, name: Option<&str>, cx: &App) -> SharedString {
    let text = format!("admin.organization.admin.privilege.{id}.name");
    let known = cx.language().text_if(&text);
    known.unwrap_or_else(|| name.unwrap_or(id).to_owned().into())
}
pub fn holding_role(holding: &Holding, cx: &App) -> SharedString {
    if holding.role == "department_admin" {
        cx.text("admin.organization.grants.departmentAdmin")
    } else {
        role_text(&holding.role, holding.role_name.as_deref(), "name", cx)
    }
}
pub fn places(holding: &Holding, cx: &App) -> SharedString {
    let Some(places) = &holding.places else {
        return cx.text("admin.organization.adminroles.entireOrg");
    };
    let places = places.iter().map(|(id, below)| {
        let reach = cx.text(if *below {
            "admin.organization.adminscopes.andBelow"
        } else {
            "admin.organization.adminscopes.only"
        });
        format!("{} \u{b7} {reach}", Known::department(id, cx))
    });
    places.collect::<Vec<_>>().join(", ").into()
}

impl Made for Roles {
    fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let open_person = |holding: &Holding, window: &mut Window, cx: &mut App| {
            if holding.kind == "user" {
                let route = Route::of(["admin", "p", "console.roles", "person", &holding.holder]);
                open(route, window, cx);
            } else {
                open(
                    Route::of(["groups", &holding.holder, "members"]),
                    window,
                    cx,
                );
            }
        };
        let end = on_one(cx, revoke);
        let holders = cx.new(|cx| {
            Records::<Holding>::new(
                |one| one.id.clone(),
                |api, _| holdings(api).map(Batch::from),
                window,
                cx,
            )
            .column("admin.organization.adminscopes.principal", |one, _| {
                one.name.clone().into()
            })
            .found_by(|one, _| one.email.clone().unwrap_or_default().into())
            .drawn(|one, cx| {
                if one.kind == "user" {
                    let picture = Known::of(cx).people.get(&one.holder);
                    let picture = picture.and_then(|person| person.picture.as_ref());
                    who(&one.holder, &one.name, picture, one.email.as_ref(), cx)
                } else {
                    let kind = cx.text("admin.organization.groups.kind.group");
                    row()
                        .gap(px(10.))
                        .child(front("group", cx))
                        .child(two(one.name.clone(), kind, cx))
                        .into_any_element()
                }
            })
            .column("admin.organization.role", holding_role)
            .wide(210.)
            .column("admin.organization.adminroles.scope", places)
            .wide(230.)
            .column("admin.roles.since", |one, cx| day(Some(one.at), cx))
            .by(|one| one.at)
            .wide(110.)
            .searched("ui.search", window, cx)
            .act(
                "revoke",
                "close",
                "admin.organization.adminscopes.revoke",
                end,
            )
            .opens(open_person)
            .saves("administrators.csv")
            .says("shield", "admin.roles.none", None)
            .follows(&["admin.role.", "organization.adminscope"], cx)
        });
        let (change, delete) = (on_one(cx, edit_role), on_one(cx, delete_role));
        let roles = cx.new(|cx| {
            let own = |role: &Role, _: &App| !role.prebuilt;
            Records::<Role>::new(
                |role| role.id.clone(),
                |api, _| {
                    let answer = api.call::<RoleList>(&RoleListInput::default())?;
                    Ok(answer.roles.into())
                },
                window,
                cx,
            )
            .column("admin.organization.name", |role, cx| {
                role_text(&role.id, Some(&role.name), "name", cx)
            })
            .drawn(|role, cx| {
                let name = role_text(&role.id, Some(&role.name), "name", cx);
                let lead = role_text(&role.id, Some(&role.description), "description", cx);
                two(name, lead, cx)
            })
            .column("admin.roles.kind", |role, cx| {
                cx.text(if role.prebuilt {
                    "admin.organization.adminroles.prebuiltBadge"
                } else {
                    "admin.organization.adminroles.customBadge"
                })
            })
            .wide(110.)
            .column("admin.organization.adminroles.scope", |role, cx| {
                cx.text(if role.department_scopable {
                    "admin.organization.adminroles.scopeOrgOrDept"
                } else {
                    "admin.organization.adminroles.scopeOrgOnly"
                })
            })
            .wide(180.)
            .column("admin.organization.adminscopes.privileges", |role, cx| {
                if role.all_privileges == Some(true) {
                    cx.text("admin.organization.adminroles.allPrivileges")
                } else {
                    role.privileges.len().to_string().into()
                }
            })
            .by(|role| role.privileges.len() as f64)
            .wide(110.)
            .searched("ui.search", window, cx)
            .act("edit", "edit", "admin.organization.adminroles.edit", change)
            .may(own)
            .act(
                "delete",
                "delete",
                "admin.organization.adminroles.delete",
                delete,
            )
            .may(own)
            .opens(show_role)
            .follows(&["admin.role."], cx)
        });
        Self { holders, roles }
    }
}

/// What a role lets its holder do.
fn show_role(role: &Role, window: &mut Window, cx: &mut App) {
    let title = role_text(&role.id, Some(&role.name), "name", cx);
    let role = Arc::new(role.clone());
    tell(
        title,
        560.,
        move |_, cx| {
            let lead = role_text(&role.id, Some(&role.description), "description", cx);
            let all = role.all_privileges == Some(true);
            let all = all.then(|| cx.text("admin.organization.adminroles.allPrivileges"));
            let names = role.privileges.iter().filter(|id| *id != "*").map(|id| {
                row()
                    .gap(px(8.))
                    .py(px(3.))
                    .child(symbol("check").size(px(16.)))
                    .child(privilege_text(id, None, cx))
            });
            column()
                .gap(px(8.))
                .child(quiet(lead, cx))
                .children(all.map(|all| row().child(state(all, Tone::Good, cx))))
                .children(names)
                .into_any_element()
        },
        window,
        cx,
    );
}

pub fn revoke<S: Sheet>(
    board: &mut Board<S>,
    one: Holding,
    window: &mut Window,
    cx: &mut Context<Board<S>>,
) {
    let (title, lead) = if one.delegated {
        (
            "admin.organization.adminscopes.revokeTitle",
            "admin.organization.adminscopes.revokeLead",
        )
    } else {
        (
            "admin.organization.adminroles.assignments.revokeTitle",
            "admin.organization.adminroles.assignments.revokeLead",
        )
    };
    let words = (
        with(title, "name", &one.name, cx),
        cx.text(lead),
        cx.text("admin.organization.adminscopes.revoke"),
    );
    board.sure(
        words,
        true,
        "admin.people.revoked",
        window,
        cx,
        move |api| {
            let id = one.id.clone();
            if one.delegated {
                api.call::<AdminscopeRevoke>(&AdminscopeRevokeInput { id })
                    .map(|_| ())
            } else {
                api.call::<RoleAssignmentRevoke>(&RoleAssignmentRevokeInput { id })
                    .map(|_| ())
            }
        },
    );
}

/// Whom it is given to: a person or a group. `fixed` is someone who is known beforehand.
fn recipient(form: &mut Making<'_, '_>, fixed: Option<&str>) {
    if let Some(id) = fixed {
        let name = Known::person(id, form.app());
        form.note_of(name);
        return;
    }
    let kinds = choices(
        "admin.organization.groups.kind.",
        ["user", "group"],
        form.app(),
    );
    let people = Known::colleagues("", form.app());
    let groups = Known::of(form.app()).standard_groups.clone();
    form.one("kind", "admin.organization.groups.kind", "user", kinds)
        .pick(
            "person",
            "admin.organization.adminscopes.principal",
            "",
            people,
        )
        .needed()
        .when("kind", &["user"])
        .pick(
            "group",
            "admin.organization.adminscopes.principal",
            "",
            groups,
        )
        .needed()
        .help("admin.organization.adminscopes.eligibleGroups")
        .when("kind", &["group"]);
}
fn chosen(given: &Given, fixed: Option<&String>) -> (String, String) {
    match fixed {
        Some(id) => ("user".into(), id.clone()),
        None if given.text("kind") == "group" => ("group".into(), given.text("group")),
        None => ("user".into(), given.text("person")),
    }
}

pub fn assign<S: Sheet>(
    board: &mut Board<S>,
    fixed: Option<String>,
    window: &mut Window,
    cx: &mut Context<Board<S>>,
) {
    let work = |api: &Api| api.call::<RoleList>(&RoleListInput::default());
    board.act_then(window, cx, work, move |board, answer, window, cx| {
        let roles = answer.roles.iter().map(|role| {
            let lead = role_text(&role.id, Some(&role.description), "description", cx);
            Choice::from((
                role.id.clone(),
                role_text(&role.id, Some(&role.name), "name", cx),
            ))
            .with(lead)
        });
        let roles: Vec<_> = roles.collect();
        let departments = Known::of(cx).departments.clone();
        let form = Form::new(window, cx, |form| {
            recipient(form, fixed.as_deref());
            let scopes = [
                ("organization", "admin.organization.adminroles.entireOrg"),
                (
                    "department",
                    "admin.organization.adminroles.specificDepartment",
                ),
            ];
            let scopes = scopes.map(|(scope, name)| Choice::from((scope, form.app().text(name))));
            let first = if Known::is_whole(form.app()) {
                "organization"
            } else {
                "department"
            };
            form.pick("role", "admin.organization.role", "", roles)
                .needed()
                .one(
                    "scope",
                    "admin.organization.adminroles.scope",
                    first,
                    scopes.into(),
                )
                .help("admin.roles.scope.lead")
                .pick(
                    "department",
                    "admin.organization.adminscopes.department",
                    "",
                    departments,
                )
                .needed()
                .when("scope", &["department"])
                .yes(
                    "below",
                    "admin.organization.departments.includeDescendants",
                    true,
                )
                .when("scope", &["department"]);
        });
        let ask = asking(
            "admin.organization.adminroles.assignments.assign",
            "admin.roles.give",
            cx,
        );
        let fixed = fixed.clone();
        board.ask(
            ask,
            form,
            "admin.roles.given",
            window,
            cx,
            move |api, given| {
                let (principal_kind, principal_id) = chosen(given, fixed.as_ref());
                let scope_kind = given.text("scope");
                let scopes = (scope_kind == "department").then(|| {
                    vec![AssignScope {
                        department_id: given.text("department"),
                        include_descendants: given.yes("below"),
                    }]
                });
                api.call::<RoleAssignmentAssign>(&RoleAssignmentAssignInput {
                    role_id: given.text("role"),
                    principal_kind,
                    principal_id,
                    scope_kind,
                    scopes,
                    ..Default::default()
                })
            },
        );
    });
}

/// Hands a department over: to whom, and with which of the permissions there are for one.
pub fn delegate<S: Sheet>(
    board: &mut Board<S>,
    fixed: Option<String>,
    department: Option<String>,
    window: &mut Window,
    cx: &mut Context<Board<S>>,
) {
    let departments = Known::of(cx).departments.clone();
    let offered = DELEGATED.into_iter().filter(|id| *id != DELEGATES);
    let offered: Vec<_> = offered
        .filter(|id| Known::may(id, cx))
        .map(|id| {
            let text = format!("admin.organization.adminscopes.priv.{id}");
            Choice::from((id, cx.text(&text)))
        })
        .collect();
    let form = Form::new(window, cx, |form| {
        recipient(form, fixed.as_deref());
        let department = department.as_deref().unwrap_or_default();
        form.pick(
            "department",
            "admin.organization.adminscopes.department",
            department,
            departments,
        )
        .needed()
        .yes(
            "below",
            "admin.organization.departments.includeDescendants",
            true,
        )
        .ticks(
            "privileges",
            "admin.organization.adminscopes.permissions",
            ["people.manage", "departments.membership"].map(str::to_owned),
            offered,
        )
        .needed()
        .yes(DELEGATES, "admin.organization.grants.allow", false)
        .help("admin.organization.grants.delegateHint")
        .line("label", "admin.organization.grants.label", "");
    });
    let ask = asking(
        "admin.organization.adminscopes.assign",
        "admin.roles.give",
        cx,
    );
    board.ask(
        ask,
        form,
        "admin.roles.given",
        window,
        cx,
        move |api, given| {
            let (principal_kind, principal_id) = chosen(given, fixed.as_ref());
            let mut privileges = given.many("privileges");
            if given.yes(DELEGATES) {
                privileges.push(DELEGATES.into());
            }
            api.call::<AdminscopeAssign>(&AdminscopeAssignInput {
                principal_kind,
                principal_id,
                role: Some(
                    given
                        .some("label")
                        .unwrap_or_else(|| "department_admin".into()),
                ),
                scopes: vec![DelegationScope {
                    department_id: given.text("department"),
                    include_descendants: Some(given.yes("below")),
                }],
                privileges,
                ..Default::default()
            })
        },
    );
}

fn edit_role(
    board: &mut Board<Roles>,
    role: Role,
    window: &mut Window,
    cx: &mut Context<Board<Roles>>,
) {
    ask_role(board, Some(role), window, cx);
}
fn ask_role(
    board: &mut Board<Roles>,
    role: Option<Role>,
    window: &mut Window,
    cx: &mut Context<Board<Roles>>,
) {
    let work = |api: &Api| api.call::<PrivilegesList>(&PrivilegesListInput::default());
    board.act_then(window, cx, work, move |board, answer, window, cx| {
        let mut privileges = answer.privileges;
        privileges.sort_by(|a, b| a.module.cmp(&b.module));
        let privileges: Vec<_> = privileges
            .into_iter()
            .map(|privilege| privilege_choice(&privilege, cx))
            .collect();
        let before = role.clone().unwrap_or_default();
        let form = Form::new(window, cx, |form| {
            form.line("name", "admin.organization.name", &before.name)
                .needed()
                .line(
                    "description",
                    "admin.organization.description",
                    &before.description,
                )
                .ticks(
                    "privileges",
                    "admin.organization.adminscopes.privileges",
                    before.privileges.clone(),
                    privileges,
                )
                .needed();
        });
        let title = match &role {
            Some(role) => with(
                "admin.organization.adminroles.editTitle",
                "name",
                &role.name,
                cx,
            ),
            None => cx.text("admin.organization.adminroles.create"),
        };
        let ask = Ask::new(title, cx.text("admin.save")).width(620.);
        let role = role.clone();
        board.ask(ask, form, "ui.saved", window, cx, move |api, given| {
            let privileges = given.many("privileges");
            let description = Some(given.text("description"));
            match &role {
                Some(role) => api.call::<RoleUpdate>(&RoleUpdateInput {
                    id: role.id.clone(),
                    name: given.some("name"),
                    description,
                    privileges: Some(privileges),
                    expected_version: Some(role.version),
                }),
                None => api.call::<RoleCreate>(&RoleCreateInput {
                    name: given.text("name"),
                    description,
                    privileges,
                }),
            }
        });
    });
}
fn privilege_choice(privilege: &Privilege, cx: &App) -> Choice {
    let module = format!(
        "admin.organization.admin.privilegeModule.{}",
        privilege.module
    );
    let module = cx.language().text_if(&module);
    let module = module.unwrap_or_else(|| privilege.module.clone().into());
    let lead = format!(
        "admin.organization.admin.privilege.{}.description",
        privilege.id
    );
    let lead = cx.language().text_if(&lead);
    let lead = lead.unwrap_or_else(|| privilege.description.clone().into());
    let name = privilege_text(&privilege.id, Some(&privilege.name), cx);
    Choice::from((privilege.id.clone(), name)).with(format!("{module} \u{b7} {lead}"))
}
fn delete_role(
    board: &mut Board<Roles>,
    role: Role,
    window: &mut Window,
    cx: &mut Context<Board<Roles>>,
) {
    let words = (
        with(
            "admin.organization.adminroles.deleteTitle",
            "name",
            &role.name,
            cx,
        ),
        cx.text("admin.organization.adminroles.deleteLead"),
        cx.text("admin.organization.adminroles.delete"),
    );
    board.sure(words, true, "admin.deleted", window, cx, move |api| {
        let id = role.id.clone();
        api.call::<RoleDelete>(&RoleDeleteInput { id })
    });
}

impl Sheet for Roles {
    type Read = ();
    const FOLLOWS: &'static [&'static str] = &["organization.member"];

    fn read(&self, _: &Route, _: &App) -> Reading<()> {
        nothing()
    }
    fn title(&self, _: Option<&()>, cx: &App) -> SharedString {
        cx.text("admin.page.console.roles")
    }
    fn tabs(&self, (): &()) -> Vec<(&'static str, &'static str)> {
        vec![
            ("holders", "admin.roles.holders"),
            ("roles", "admin.organization.adminroles.title"),
            ("members", "admin.roles.everyone"),
        ]
    }
    fn actions(board: &Board<Self>, (): &(), cx: &mut Context<Board<Self>>) -> Parts {
        match board.tab() {
            "roles" => vec![
                press_first("create", "admin.organization.adminroles.create", cx)
                    .on_click(cx.listener(|board, _, window, cx| ask_role(board, None, window, cx)))
                    .into_any_element(),
            ],
            "members" => vec![],
            _ => vec![
                press("delegate", "admin.organization.adminscopes.assign", cx)
                    .on_click(cx.listener(|board, _, window, cx| {
                        delegate(board, None, None, window, cx);
                    }))
                    .into_any_element(),
                press_first(
                    "assign",
                    "admin.organization.adminroles.assignments.assign",
                    cx,
                )
                .on_click(cx.listener(|board, _, window, cx| assign(board, None, window, cx)))
                .into_any_element(),
            ],
        }
    }
    fn draw(board: &Board<Self>, (): &(), _: &mut Window, cx: &mut Context<Board<Self>>) -> Body {
        match board.tab() {
            "roles" => Body::Whole(board.sheet.roles.clone().into_any_element()),
            "members" => Body::Parts(draw_members(cx)),
            _ => Body::Whole(board.sheet.holders.clone().into_any_element()),
        }
    }
    /// `person/<id>` shows what someone holds, and `department/<id>` hands one over.
    fn went(board: &mut Board<Self>, window: &mut Window, cx: &mut Context<Board<Self>>) {
        let asked = board.at.part(1).map(str::to_owned);
        match (board.at.part(0), asked) {
            (Some("person"), Some(id)) if board.is_beside() != Some(id.as_str()) => {
                board.beside::<Grants>(id.clone(), window, cx, |_, _| Grants::new(id));
            }
            (Some("department"), Some(id)) => {
                board.at = Route::default();
                delegate(board, None, Some(id), window, cx);
            }
            _ => {}
        }
    }
    fn again(&mut self, cx: &mut Context<Board<Self>>) {
        self.holders.update(cx, |list, cx| list.again(cx));
        self.roles.update(cx, |list, cx| list.again(cx));
    }
}

/// The role of every member: what it may do, and who has it.
fn draw_members(cx: &App) -> Parts {
    let people = &Known::of(cx).people;
    ["owner", "admin", "member", "guest"]
        .into_iter()
        .map(|role| {
            let holders: Vec<_> = people
                .values()
                .filter(|person| person.role == role && person.state == "active")
                .collect();
            let count = counted("admin.organization.roles.count", holders.len(), cx);
            let few = matches!(role, "owner" | "admin");
            let faces = holders.into_iter().filter(|_| few).map(|person| {
                let picture = person.picture.as_ref();
                who(
                    &person.user_id,
                    &person.name,
                    picture,
                    person.email.as_ref(),
                    cx,
                )
            });
            let title = cx.text(&format!("admin.organization.role.{role}"));
            let lead = cx.text(&format!("admin.organization.roles.{role}"));
            block(
                title,
                Some(lead),
                vec![quiet(count, cx).into_any_element()],
                cx,
            )
            .children(faces)
            .into_any_element()
        })
        .collect()
}
