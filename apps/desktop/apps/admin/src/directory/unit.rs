//! A department: who heads it, its groups, its Chat space, who administers it, its members, and the settings that hold
//! for it alone.

mod act;

use super::{
    person::Person,
    units::{Units, archive, create, is_in, path_of},
};
use crate::common::*;
use act::*;
use gpui::WeakEntity;
use ows_api::{
    admin::{RoleAssignmentList, RoleAssignmentListInput, role_assignment_list::Assignment},
    organization::{
        AdminscopeList, AdminscopeListInput, DepartmentGet, DepartmentGetInput, DepartmentList,
        DepartmentListInput, DepartmentMembers, DepartmentMembersInput, DepartmentMove,
        DepartmentMoveInput, DepartmentSpaceSet, DepartmentSpaceSetInput, DepartmentUpdate,
        DepartmentUpdateInput, GroupList, GroupListInput, GroupSettingsUpdate,
        GroupSettingsUpdateInput, MemberDepartmentsSet, MemberDepartmentsSetInput,
        adminscope_list::Scope as Delegation, department_get::Department,
        department_members::Member as Belonging,
    },
};

pub struct Unit {
    id: String,
    outer: WeakEntity<Board<Units>>,
    parts: Option<Inside>,
}
/// What reads for itself, made once the department is known.
struct Inside {
    members: Entity<Records<Belonging>>,
    policies: Entity<Settings>,
}
impl Unit {
    pub fn new(id: String, outer: WeakEntity<Board<Units>>) -> Self {
        Self {
            id,
            outer,
            parts: None,
        }
    }
}
pub struct Whole {
    unit: Department,
    all: Vec<Department>,
    assignments: Vec<Assignment>,
    delegations: Vec<Delegation>,
    /// Whether the person may see everyone who administers it.
    limited: bool,
    /// The address of its mailing list, where the person may see it.
    mail: Option<Option<String>>,
}

fn members(
    id: &str,
    outer: WeakEntity<Board<Units>>,
    window: &mut Window,
    cx: &mut Context<Board<Unit>>,
) -> Entity<Records<Belonging>> {
    let department = id.to_owned();
    let (place, here) = (cx.weak_entity(), id.to_owned());
    let opened = move |person: &Belonging, window: &mut Window, cx: &mut App| {
        let id = person.member_id.clone();
        let _ = outer.update(cx, |board, cx| {
            board.beside::<Person>(id.clone(), window, cx, |_, _| Person::new(id));
        });
    };
    let take_out = move |people: Vec<Belonging>, window: &mut Window, cx: &mut App| {
        let _ = place.update(cx, |board: &mut Board<Unit>, cx| {
            take_out(board, people, window, cx);
        });
    };
    cx.new(|cx| {
        Records::<Belonging>::new(
            |person| format!("{} {}", person.member_id, person.department_id),
            move |api, _| {
                let answer = api.call::<DepartmentMembers>(&DepartmentMembersInput {
                    id: department.clone(),
                    include_descendants: Some(true),
                })?;
                Ok(answer.members.into())
            },
            window,
            cx,
        )
        .column("admin.organization.name", |person, _| {
            person.name.clone().into()
        })
        .found_by(|person, _| {
            let words = [&person.email, &person.employee_id];
            let words: Vec<_> = words.into_iter().flatten().cloned().collect();
            words.join(" ").into()
        })
        .drawn(|person, cx| {
            let under = person.title.as_ref().or(person.email.as_ref());
            who(
                &person.member_id,
                &person.name,
                person.picture.as_ref(),
                under,
                cx,
            )
        })
        .column("admin.organization.departments.membership", |person, cx| {
            let kind = cx.text(if person.is_primary {
                "admin.organization.departments.primary"
            } else {
                "admin.organization.departments.secondary"
            });
            let department = Known::department(&person.department_id, cx);
            format!("{department} \u{b7} {kind}").into()
        })
        .wide(240.)
        .column("admin.organization.departments.manager", |person, cx| {
            person.manager_id.as_ref().map_or_else(
                || cx.text("admin.organization.departments.noManager"),
                |id| Known::person(id, cx),
            )
        })
        .wide(150.)
        .searched("admin.organization.users.searchPlaceholder", window, cx)
        .filtered(
            "below",
            vec![
                (
                    String::new(),
                    cx.text("admin.organization.departments.includeDescendants"),
                ),
                (
                    "no".into(),
                    cx.text("admin.organization.departments.groupDirect"),
                ),
            ],
        )
        .filtered(
            "manager",
            vec![
                (String::new(), cx.text("admin.people.everyone")),
                ("no".into(), cx.text("admin.people.noManager")),
            ],
        )
        .fits(move |person, query, _| {
            (query.get("below").is_none() || person.department_id == here)
                && (query.get("manager").is_none() || person.manager_id.is_none())
        })
        .act("take-out", "person_remove", "admin.units.takeOut", take_out)
        .may(|_, cx| Known::may("departments.membership", cx))
        .many()
        .opens(opened)
        .saves("department.csv")
        .says("group", "admin.organization.departments.noMembers", None)
        .follows(&["organization.member", "organization.department"], cx)
    })
}

impl Sheet for Unit {
    type Read = Whole;
    const FOLLOWS: &'static [&'static str] = &[
        "organization.department",
        "organization.member",
        "organization.adminscope",
        admin!("role."),
    ];

    fn read(&self, _: &Route, cx: &App) -> Reading<Whole> {
        let id = self.id.clone();
        let mail = Known::may("organization.groups.manage", cx);
        reading(move |api| {
            let unit = api.call::<DepartmentGet>(&DepartmentGetInput { id: id.clone() })?;
            let all = api.call::<DepartmentList>(&DepartmentListInput {
                include_archived: Some(true),
                ..Default::default()
            })?;
            let every = api.call::<RoleAssignmentList>(&RoleAssignmentListInput::default());
            let limited = every.is_err();
            let every = every.or_else(|_| {
                api.call::<RoleAssignmentList>(&RoleAssignmentListInput {
                    mine: Some(true),
                    ..Default::default()
                })
            });
            let delegations = api.call::<AdminscopeList>(&AdminscopeListInput {
                department_id: Some(id),
                ..Default::default()
            });
            let groups = mail.then(|| api.call::<GroupList>(&GroupListInput::default()));
            let group = groups.and_then(Result::ok).and_then(|groups| {
                groups
                    .into_iter()
                    .find(|group| Some(&group.id) == unit.group_id.as_ref())
            });
            Ok(Whole {
                all: all.departments,
                assignments: every.map(|every| every.assignments).unwrap_or_default(),
                delegations: delegations.map(|answer| answer.scopes).unwrap_or_default(),
                limited,
                mail: group.map(|group| group.email),
                unit,
            })
        })
    }
    fn title(&self, read: Option<&Whole>, cx: &App) -> SharedString {
        read.map_or_else(
            || Known::department(&self.id, cx),
            |read| read.unit.name.clone().into(),
        )
    }
    fn tabs(&self, _: &Whole) -> Vec<(&'static str, &'static str)> {
        vec![
            ("about", "admin.units.about"),
            ("members", "admin.organization.departments.members"),
            ("policies", "admin.organization.departments.policies"),
        ]
    }
    fn actions(board: &Board<Self>, read: &Whole, cx: &mut Context<Board<Self>>) -> Parts {
        let unit = read.unit.clone();
        if unit.state != "active" {
            return vec![];
        }
        if board.tab() == "members" {
            return Known::may("departments.membership", cx)
                .then(|| {
                    press("assign", "admin.organization.departments.assignMember", cx)
                        .small()
                        .on_click(cx.listener(move |board, _, window, cx| {
                            assign(board, &unit, window, cx);
                        }))
                        .into_any_element()
                })
                .into_iter()
                .collect();
        }
        if !Known::may("departments.manage", cx) || board.tab() != "about" {
            return vec![];
        }
        let small = |id, name, cx: &App| press(id, name, cx).small();
        let (first, second, third, fourth) = (unit.clone(), unit.clone(), unit.clone(), unit);
        let all = read.all.clone();
        vec![
            small("add-below", "admin.organization.departments.addSub", cx)
                .on_click(cx.listener(move |board, _, window, cx| {
                    create(board, Some(&first), window, cx);
                }))
                .into_any_element(),
            small("edit", "admin.organization.departments.edit", cx)
                .on_click(cx.listener(move |board, _, window, cx| edit(board, &second, window, cx)))
                .into_any_element(),
            small("move", "admin.organization.departments.move", cx)
                .on_click(cx.listener(move |board, _, window, cx| {
                    put_elsewhere(board, &third, &all, window, cx);
                }))
                .into_any_element(),
            small("archive", "admin.organization.departments.archive", cx)
                .on_click(cx.listener(move |board, _, window, cx| {
                    archive(board, &fourth, window, cx);
                }))
                .into_any_element(),
        ]
    }
    fn draw(
        board: &Board<Self>,
        read: &Whole,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let Some(parts) = &board.sheet.parts else {
            return Body::Parts(vec![]);
        };
        match board.tab() {
            "members" => return Body::Whole(parts.members.clone().into_any_element()),
            "policies" => {
                return Body::Parts(vec![
                    quiet(cx.text("admin.units.policies.lead"), cx).into_any_element(),
                    parts.policies.clone().into_any_element(),
                ]);
            }
            _ => {}
        }
        let unit = &read.unit;
        let mut parts = vec![draw_facts(unit, cx), draw_heads(unit, cx)];
        if unit.state == "active" {
            parts.push(draw_groups(read, cx));
            parts.push(draw_space(unit, cx));
            parts.push(draw_administrators(read, cx));
        }
        Body::Parts(parts)
    }
    fn went(board: &mut Board<Self>, window: &mut Window, cx: &mut Context<Board<Self>>) {
        if board.sheet.parts.is_none() {
            let id = board.sheet.id.clone();
            // The list asks its board for what is round it, and that is being changed now.
            let board = cx.weak_entity();
            window.defer(cx, move |window, cx| {
                let _ = board.update(cx, |board, cx| {
                    board.sheet.parts = Some(Inside {
                        members: members(&id, board.sheet.outer.clone(), window, cx),
                        policies: Settings::new(Scope::Department(id), |_| true, window, cx),
                    });
                    cx.notify();
                });
            });
        }
    }
    fn again(&mut self, cx: &mut Context<Board<Self>>) {
        if let Some(parts) = &self.parts {
            parts.members.update(cx, |list, cx| list.again(cx));
        }
    }
}

fn draw_facts(unit: &Department, cx: &App) -> AnyElement {
    let count = unit.direct_member_count.unwrap_or_default() as usize;
    let archived = unit.state != "active";
    block(cx.text("admin.units.department"), None, vec![], cx)
        .children(archived.then(|| {
            let words = cx.text("admin.organization.departments.archived");
            row().child(state(words, Tone::Plain, cx))
        }))
        .child(facts(
            vec![
                (cx.text("admin.units.path"), path_of(unit).into()),
                (
                    cx.text("admin.units.code"),
                    unit.code.clone().unwrap_or_default().into(),
                ),
                (
                    cx.text("admin.organization.departments.members"),
                    counted("admin.organization.departments.directCount", count, cx),
                ),
            ],
            cx,
        ))
        .into_any_element()
}

fn draw_heads(unit: &Department, cx: &mut Context<Board<Unit>>) -> AnyElement {
    let mut actions: Parts = vec![];
    if unit.state == "active" && Known::may("departments.manage", cx) {
        let unit = unit.clone();
        actions.push(
            press("heads", "admin.organization.departments.manageHeads", cx)
                .small()
                .on_click(cx.listener(move |board, _, window, cx| {
                    change_heads(board, &unit, window, cx);
                }))
                .into_any_element(),
        );
    }
    let heads: Parts = unit
        .heads
        .iter()
        .flatten()
        .map(|head| {
            let name = head.name.clone().unwrap_or_else(|| head.member_id.clone());
            who(
                &head.member_id,
                &name,
                head.picture.as_ref(),
                head.email.as_ref(),
                cx,
            )
        })
        .collect();
    let none = heads.is_empty();
    block(
        cx.text("admin.organization.departments.heads"),
        None,
        actions,
        cx,
    )
    .child(column().gap(px(10.)).children(heads))
    .children(none.then(|| quiet(cx.text("admin.organization.departments.noHeads"), cx)))
    .into_any_element()
}

fn draw_groups(read: &Whole, cx: &mut Context<Board<Unit>>) -> AnyElement {
    let unit = &read.unit;
    let kinds = [
        (
            &unit.group_id,
            "admin.organization.departments.groupSubtree",
        ),
        (
            &unit.direct_group_id,
            "admin.organization.departments.groupDirect",
        ),
    ];
    let mut rows: Parts = vec![];
    for (id, name) in kinds {
        let Some(id) = id.clone() else { continue };
        let show = Button::new(SharedString::from(format!("group {id}")))
            .outline()
            .small()
            .label(cx.text("admin.open"))
            .on_click(move |_, window, cx| {
                let route = Route::of(["admin", "p", "organization.groups", &id]);
                open(route, window, cx);
            });
        let under = cx.text("admin.organization.departments.autoSyncedBadge");
        rows.push(
            line(
                Some(front("group", cx)),
                cx.text(name),
                [under],
                vec![show.into_any_element()],
                cx,
            )
            .into_any_element(),
        );
    }
    if let (Some(address), Some(group)) = (&read.mail, &unit.group_id) {
        let (address, group) = (address.clone().unwrap_or_default(), group.clone());
        let off = cx.text("admin.off");
        let shown = if address.is_empty() {
            off
        } else {
            address.clone().into()
        };
        let change = press("department-mail", "admin.settings.change", cx)
            .small()
            .on_click(cx.listener(move |board, _, window, cx| {
                change_mail(board, group.clone(), &address, window, cx);
            }));
        rows.push(
            line(
                Some(front("mail", cx)),
                cx.text("admin.organization.groups.departmentMail"),
                [shown],
                vec![change.into_any_element()],
                cx,
            )
            .into_any_element(),
        );
    }
    let lead = cx.text("admin.organization.departments.autoGroupsLead");
    block(
        cx.text("admin.organization.departments.autoGroups"),
        Some(lead),
        vec![],
        cx,
    )
    .child(lines(rows, cx))
    .into_any_element()
}

fn draw_space(unit: &Department, cx: &mut Context<Board<Unit>>) -> AnyElement {
    let linked = unit.chat_space_id.is_some();
    let mut actions: Parts = vec![];
    if Known::may("groups.department", cx) {
        let (first, second) = (unit.clone(), unit.clone());
        actions.push(
            press(
                "space",
                if linked {
                    "admin.organization.departments.chatSpaceSync"
                } else {
                    "admin.organization.departments.chatSpaceEnable"
                },
                cx,
            )
            .small()
            .on_click(cx.listener(move |board, _, window, cx| {
                link_space(board, &first, window, cx);
            }))
            .into_any_element(),
        );
        if linked {
            actions.push(
                press(
                    "space-off",
                    "admin.organization.departments.chatSpaceDisable",
                    cx,
                )
                .small()
                .on_click(cx.listener(move |board, _, window, cx| {
                    unlink_space(board, &second, window, cx);
                }))
                .into_any_element(),
            );
        }
    }
    let shown = unit.chat_space_id.clone().map(|id| {
        Button::new("space-open")
            .link()
            .label(cx.text("admin.organization.departments.chatSpaceActive"))
            .on_click(move |_, window, cx| open(Route::of(["chat", "c", &id]), window, cx))
    });
    let lead = cx.text("admin.organization.departments.chatSpaceLead");
    block(
        cx.text("admin.organization.departments.chatSpace"),
        Some(lead),
        actions,
        cx,
    )
    .children(shown.map(|shown| row().child(shown)))
    .children((!linked).then(|| quiet(cx.text("admin.organization.departments.chatSpaceOff"), cx)))
    .into_any_element()
}

fn draw_administrators(read: &Whole, cx: &mut Context<Board<Unit>>) -> AnyElement {
    let unit = &read.unit;
    let mut actions: Parts = vec![];
    if Known::may("adminscopes.manage", cx) {
        let id = unit.id.clone();
        actions.push(
            press("delegate", "admin.organization.adminscopes.assign", cx)
                .small()
                .on_click(move |_, window, cx| {
                    let route = Route::of(["admin", "p", "console.roles", "department", &id]);
                    open(route, window, cx);
                })
                .into_any_element(),
        );
    }
    // Where a scope covers this department: itself, or one over it that takes in what is below.
    let covers = |department: &str, below: bool| -> Option<SharedString> {
        if department == unit.id {
            return Some(cx.text(if below {
                "admin.organization.adminscopes.subtree"
            } else {
                "admin.organization.adminscopes.single"
            }));
        }
        let root = read.all.iter().find(|other| other.id == department)?;
        (below && root.state == "active" && is_in(&unit.path, &root.path)).then(|| {
            with(
                "admin.organization.departments.adminInheritedFrom",
                "path",
                path_of(root),
                cx,
            )
        })
    };
    let mut rows: Parts = vec![];
    let mut seen = vec![];
    for one in read
        .assignments
        .iter()
        .filter(|one| one.scope_kind == "department")
    {
        let place = one
            .scopes
            .iter()
            .find_map(|scope| covers(&scope.department_id, scope.include_descendants));
        let Some(place) = place else { continue };
        seen.push(one.id.clone());
        let name = one.principal_name.as_ref().unwrap_or(&one.principal_id);
        let role = one.role_name.clone().unwrap_or_else(|| one.role_id.clone());
        let icon = if one.principal_kind == "user" {
            "person"
        } else {
            "group"
        };
        rows.push(
            line(
                Some(front(icon, cx)),
                name.clone(),
                [role.into(), place],
                vec![],
                cx,
            )
            .into_any_element(),
        );
    }
    for one in read
        .delegations
        .iter()
        .filter(|one| !seen.contains(&one.id))
    {
        let place = one
            .scopes
            .iter()
            .find_map(|scope| covers(&scope.department_id, scope.include_descendants));
        let Some(place) = place else { continue };
        let name = one.principal_name.as_ref().unwrap_or(&one.principal_id);
        let role = cx.text("admin.organization.grants.departmentAdmin");
        let icon = if one.principal_kind == "user" {
            "person"
        } else {
            "group"
        };
        rows.push(
            line(
                Some(front(icon, cx)),
                name.clone(),
                [role, place],
                vec![],
                cx,
            )
            .into_any_element(),
        );
    }
    let none = rows.is_empty() && !read.limited;
    let lead = cx.text("admin.organization.departments.adminsHelp");
    block(
        cx.text("admin.organization.departments.adminsHeading"),
        Some(lead),
        actions,
        cx,
    )
    .children(read.limited.then(|| {
        let words = cx.text("admin.organization.departments.adminsLimited");
        note("info", words, Tone::Plain, cx)
    }))
    .child(lines(rows, cx))
    .children(none.then(|| quiet(cx.text("admin.organization.departments.noAdmins"), cx)))
    .into_any_element()
}
