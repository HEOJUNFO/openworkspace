//! Giving administration to people and groups, whole or for a department, and taking it back.

use super::*;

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
pub(super) fn recipient(form: &mut Making<'_, '_>, fixed: Option<&str>) {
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
pub(super) fn chosen(given: &Given, fixed: Option<&String>) -> (String, String) {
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
