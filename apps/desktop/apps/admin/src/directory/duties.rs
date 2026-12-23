//! Directory, Organization roles: what people do for the organization, such as a finance partner or a legal reviewer,
//! who does it for which department, which two one person may not have together, and whom a department ends up with.

use crate::{common::*, known::path_words};
use ows_api::organization::{
    RoleConflictAdd, RoleConflictAddInput, RoleConflictList, RoleConflictListInput,
    RoleConflictRemove, RoleConflictRemoveInput, RoleCreate, RoleCreateInput, RoleDelete,
    RoleDeleteInput, RoleHolderAssign, RoleHolderAssignInput, RoleHolderList, RoleHolderListInput,
    RoleHolderRemove, RoleHolderRemoveInput, RoleImportCsv, RoleImportCsvInput,
    RoleImportCsvOutput, RoleList, RoleListInput, RoleResolve, RoleResolveInput, RoleResolveOutput,
    RoleUpdate, RoleUpdateInput,
    role_conflict_list::Conflict,
    role_create::ApprovalLimit as ApprovalLimit2,
    role_get::{ApprovalLimit, Role},
    role_holder_list::Holder,
};
use std::sync::Arc;

const FOLLOWS: &[&str] = &["organization.role"];

pub struct Duties {
    roles: Entity<Records<Role>>,
    holders: Entity<Records<Holder>>,
    conflicts: Entity<Records<Conflict>>,
}

fn money(limit: Option<&ApprovalLimit>) -> SharedString {
    limit
        .map(|limit| {
            let amount = limit.amount;
            let amount = if amount.fract() == 0. {
                ows_ui::texts::grouped(amount as i64)
            } else {
                format!("{amount:.2}")
            };
            format!("{} {amount}", limit.currency)
        })
        .unwrap_or_default()
        .into()
}
fn department(holder: &Holder, cx: &App) -> SharedString {
    match (&holder.department_id, &holder.department_path) {
        (None, _) => cx.text("admin.organization.orgRoles.rootDefault"),
        (Some(_), Some(path)) => path_words(path).into(),
        (Some(id), None) => Known::department(id, cx),
    }
}

impl Made for Duties {
    fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let (change, delete) = (on_one(cx, edit), on_one(cx, delete));
        let roles = cx.new(|cx| {
            Records::<Role>::new(
                |role| role.id.clone(),
                |api, _| {
                    Ok(api
                        .call::<RoleList>(&RoleListInput::default())?
                        .roles
                        .into())
                },
                window,
                cx,
            )
            .column("admin.organization.name", |role, _| {
                role.name.clone().into()
            })
            .drawn(|role, cx| two(role.name.clone(), role.description.clone(), cx))
            .column("admin.organization.orgRoles.approvalLimit", |role, _| {
                money(role.approval_limit.as_ref())
            })
            .wide(150.)
            .column("admin.organization.orgRoles.holdersCount", |role, _| {
                role.holder_count.unwrap_or_default().to_string().into()
            })
            .by(|role| role.holder_count.unwrap_or_default() as f64)
            .wide(120.)
            .searched("ui.search", window, cx)
            .act("edit", "edit", "admin.organization.orgRoles.edit", change)
            .act(
                "delete",
                "delete",
                "admin.organization.orgRoles.delete",
                delete,
            )
            .says("badge", "admin.organization.orgRoles.none", None)
            .follows(FOLLOWS, cx)
        });
        let end = on_one(cx, end);
        let holders = cx.new(|cx| {
            Records::<Holder>::new(
                |holder| holder.id.clone(),
                |api, _| {
                    let answer = api.call::<RoleHolderList>(&RoleHolderListInput::default())?;
                    Ok(answer.holders.into())
                },
                window,
                cx,
            )
            .column("admin.organization.orgRoles.holderPerson", |holder, _| {
                holder
                    .user_name
                    .as_ref()
                    .unwrap_or(&holder.user_id)
                    .clone()
                    .into()
            })
            .drawn(|holder, cx| {
                let name = holder.user_name.as_ref().unwrap_or(&holder.user_id);
                let known = Known::of(cx).people.get(&holder.user_id);
                let picture = known.and_then(|person| person.picture.as_ref());
                who(
                    &holder.user_id,
                    name,
                    picture,
                    holder.user_email.as_ref(),
                    cx,
                )
            })
            .column("admin.organization.role", |holder, _| {
                holder
                    .role_name
                    .as_ref()
                    .unwrap_or(&holder.role_id)
                    .clone()
                    .into()
            })
            .wide(190.)
            .column("admin.organization.orgRoles.department", department)
            .wide(190.)
            .column(
                "admin.organization.orgRoles.inheritanceScope",
                |holder, cx| {
                    cx.text(if holder.scope == "department_only" {
                        "admin.organization.orgRoles.scopeOnly"
                    } else {
                        "admin.organization.orgRoles.scopeAndBelow"
                    })
                },
            )
            .wide(160.)
            .searched("ui.search", window, cx)
            .act(
                "take",
                "close",
                "admin.organization.orgRoles.removeHolder",
                end,
            )
            .saves("role-holders.csv")
            .says("badge", "admin.organization.orgRoles.holdersNone", None)
            .follows(FOLLOWS, cx)
        });
        let allow = on_one(cx, allow);
        let conflicts = cx.new(|cx| {
            Records::<Conflict>::new(
                |conflict| conflict.id.clone(),
                |api, _| {
                    let answer = api.call::<RoleConflictList>(&RoleConflictListInput::default())?;
                    Ok(answer.conflicts.into())
                },
                window,
                cx,
            )
            .column("admin.organization.orgRoles.sodRoleA", |one, _| {
                one.role_aname
                    .as_ref()
                    .unwrap_or(&one.role_aid)
                    .clone()
                    .into()
            })
            .column("admin.organization.orgRoles.sodRoleB", |one, _| {
                one.role_bname
                    .as_ref()
                    .unwrap_or(&one.role_bid)
                    .clone()
                    .into()
            })
            .wide(200.)
            .column("admin.organization.orgRoles.sodReason", |one, _| {
                one.reason.clone().into()
            })
            .wide(300.)
            .act(
                "allow",
                "close",
                "admin.organization.orgRoles.removeHolder",
                allow,
            )
            .says(
                "badge",
                "admin.organization.orgRoles.sodNone",
                Some("admin.organization.orgRoles.sodLead"),
            )
            .follows(FOLLOWS, cx)
        });
        Self {
            roles,
            holders,
            conflicts,
        }
    }
}

fn edit(
    board: &mut Board<Duties>,
    role: Role,
    window: &mut Window,
    cx: &mut Context<Board<Duties>>,
) {
    ask_role(board, Some(role), window, cx);
}
fn ask_role(
    board: &mut Board<Duties>,
    role: Option<Role>,
    window: &mut Window,
    cx: &mut Context<Board<Duties>>,
) {
    let before = role.clone().unwrap_or_default();
    let limit = before.approval_limit.as_ref();
    let form = Form::new(window, cx, |form| {
        let hint = form
            .app()
            .text("admin.organization.orgRoles.namePlaceholder");
        form.line("name", "admin.organization.name", &before.name)
            .needed()
            .hint(hint)
            .line(
                "description",
                "admin.organization.description",
                &before.description,
            )
            .number(
                "amount",
                "admin.organization.orgRoles.limitAmount",
                limit.map(|limit| limit.amount),
            )
            .help("admin.organization.orgRoles.limitHint")
            .line(
                "currency",
                "admin.organization.orgRoles.limitCurrency",
                limit.map_or("USD", |limit| &limit.currency),
            );
    });
    let title = match &role {
        Some(role) => with(
            "admin.organization.orgRoles.editTitle",
            "name",
            &role.name,
            cx,
        ),
        None => cx.text("admin.organization.orgRoles.create"),
    };
    let ask = Ask::new(title, cx.text("admin.save"));
    board.ask(ask, form, "ui.saved", window, cx, move |api, given| {
        let limit = given.number("amount").map(|amount| ApprovalLimit2 {
            amount,
            currency: given.text("currency").to_uppercase(),
        });
        let description = Some(given.text("description"));
        match &role {
            Some(role) => api.call::<RoleUpdate>(&RoleUpdateInput {
                id: role.id.clone(),
                name: given.some("name"),
                description,
                approval_limit: Some(limit),
                expected_version: Some(role.version),
                ..Default::default()
            }),
            None => api.call::<RoleCreate>(&RoleCreateInput {
                name: given.text("name"),
                description,
                approval_limit: limit.map(Some),
                ..Default::default()
            }),
        }
    });
}
fn delete(
    board: &mut Board<Duties>,
    role: Role,
    window: &mut Window,
    cx: &mut Context<Board<Duties>>,
) {
    let words = (
        with(
            "admin.organization.orgRoles.deleteTitle",
            "name",
            &role.name,
            cx,
        ),
        cx.text("admin.organization.orgRoles.deleteLead"),
        cx.text("admin.organization.orgRoles.delete"),
    );
    board.sure(words, true, "admin.deleted", window, cx, move |api| {
        let id = role.id.clone();
        api.call::<RoleDelete>(&RoleDeleteInput { id })
    });
}
fn end(
    board: &mut Board<Duties>,
    holder: Holder,
    window: &mut Window,
    cx: &mut Context<Board<Duties>>,
) {
    let name = holder.user_name.as_ref().unwrap_or(&holder.user_id);
    let words = (
        with(
            "admin.organization.orgRoles.removeHolderTitle",
            "name",
            name,
            cx,
        ),
        cx.text("admin.organization.orgRoles.removeHolderLead"),
        cx.text("admin.organization.orgRoles.removeHolder"),
    );
    board.sure(words, true, "ui.saved", window, cx, move |api| {
        let id = holder.id.clone();
        api.call::<RoleHolderRemove>(&RoleHolderRemoveInput { id })
    });
}
fn allow(
    board: &mut Board<Duties>,
    conflict: Conflict,
    window: &mut Window,
    cx: &mut Context<Board<Duties>>,
) {
    let words = (
        cx.text("admin.organization.orgRoles.sodRemoveTitle"),
        cx.text("admin.organization.orgRoles.sodRemoveLead"),
        cx.text("admin.organization.orgRoles.removeHolder"),
    );
    board.sure(words, true, "ui.saved", window, cx, move |api| {
        let id = conflict.id.clone();
        api.call::<RoleConflictRemove>(&RoleConflictRemoveInput { id })
    });
}

fn roles(board: &Board<Duties>, cx: &App) -> Vec<Choice> {
    let rows = board.sheet.roles.read(cx).rows();
    rows.iter()
        .map(|role| Choice::from((role.id.clone(), role.name.clone())))
        .collect()
}
fn assign(board: &mut Board<Duties>, window: &mut Window, cx: &mut Context<Board<Duties>>) {
    let roles = roles(board, cx);
    let people = Known::colleagues("", cx);
    let departments = Known::of(cx).departments.clone();
    let form = Form::new(window, cx, |form| {
        let below = [
            (
                "department_and_below",
                "admin.organization.orgRoles.scopeAndBelow",
            ),
            ("department_only", "admin.organization.orgRoles.scopeOnly"),
        ];
        let below = below.map(|(scope, name)| Choice::from((scope, form.app().text(name))));
        form.pick("role", "admin.organization.role", "", roles)
            .needed()
            .pick(
                "person",
                "admin.organization.orgRoles.holderPerson",
                "",
                people,
            )
            .needed()
            .pick(
                "department",
                "admin.organization.orgRoles.department",
                "",
                departments,
            )
            .help("admin.duties.root")
            .one(
                "scope",
                "admin.organization.orgRoles.inheritanceScope",
                "department_and_below",
                below.into(),
            );
    });
    let ask = asking("admin.organization.orgRoles.assignHolder", "admin.save", cx);
    board.ask(ask, form, "ui.saved", window, cx, |api, given| {
        let department = given.some("department");
        api.call::<RoleHolderAssign>(&RoleHolderAssignInput {
            role_id: given.text("role"),
            user_id: given.text("person"),
            scope: department.as_ref().and(given.some("scope")),
            department_id: Some(department),
        })
    });
}
fn forbid(board: &mut Board<Duties>, window: &mut Window, cx: &mut Context<Board<Duties>>) {
    let roles = roles(board, cx);
    let form = Form::new(window, cx, |form| {
        let hint = form
            .app()
            .text("admin.organization.orgRoles.sodReasonPlaceholder");
        form.note("admin.organization.orgRoles.sodLead")
            .pick(
                "first",
                "admin.organization.orgRoles.sodRoleA",
                "",
                roles.clone(),
            )
            .needed()
            .pick("second", "admin.organization.orgRoles.sodRoleB", "", roles)
            .needed()
            .line("reason", "admin.organization.orgRoles.sodReason", "")
            .hint(hint);
    });
    let ask = asking("admin.organization.orgRoles.sodAdd", "admin.save", cx);
    board.ask(ask, form, "ui.saved", window, cx, |api, given| {
        api.call::<RoleConflictAdd>(&RoleConflictAddInput {
            role_aid: given.text("first"),
            role_bid: given.text("second"),
            reason: given.some("reason"),
        })
    });
}
/// Whom a role comes down to in a department.
fn resolve(board: &mut Board<Duties>, window: &mut Window, cx: &mut Context<Board<Duties>>) {
    let roles = roles(board, cx);
    let departments = Known::of(cx).departments.clone();
    let form = Form::new(window, cx, |form| {
        form.note("admin.organization.orgRoles.resolveLead")
            .pick("role", "admin.organization.role", "", roles)
            .needed()
            .pick(
                "department",
                "admin.organization.orgRoles.department",
                "",
                departments,
            )
            .help("admin.duties.root");
    });
    let ask = asking(
        "admin.organization.orgRoles.resolveTitle",
        "admin.organization.orgRoles.resolveAction",
        cx,
    );
    let work = |api: &Api, given: &Given| {
        api.call::<RoleResolve>(&RoleResolveInput {
            role_id: given.text("role"),
            department_id: Some(given.some("department")),
            user_id: None,
        })
    };
    board.ask_then(ask, form, window, cx, work, |_, found, window, cx| {
        show_resolved(found, window, cx);
    });
}
fn show_resolved(found: RoleResolveOutput, window: &mut Window, cx: &mut App) {
    let source = format!("admin.organization.orgRoles.source.{}", found.source);
    let path = found.matched_department_path.as_deref().map(path_words);
    let root = cx
        .text("admin.organization.orgRoles.rootDefault")
        .to_string();
    let title = cx.text_with(
        "admin.organization.orgRoles.resolveResult",
        &[
            ("role", (&found.role.name).into()),
            ("source", cx.text(&source).to_string().into()),
            ("path", path.unwrap_or(root).into()),
        ],
    );
    let found = Arc::new(found);
    tell(
        title,
        480.,
        move |_, cx| {
            let none = found.holders.is_empty();
            let people = found.holders.iter().map(|person| {
                let known = Known::of(cx).people.get(&person.user_id);
                let picture = known.and_then(|known| known.picture.as_ref());
                who(
                    &person.user_id,
                    &person.name,
                    picture,
                    person.email.as_ref(),
                    cx,
                )
            });
            column()
                .gap(px(10.))
                .children(people)
                .children(
                    none.then(|| quiet(cx.text("admin.organization.orgRoles.resolveNone"), cx)),
                )
                .into_any_element()
        },
        window,
        cx,
    );
}

/// Asks for a table of role holders, shows what it would do, and applies it where the person agrees.
fn import(board: &mut Board<Duties>, window: &mut Window, cx: &mut Context<Board<Duties>>) {
    let form = Form::new(window, cx, |form| {
        form.note("admin.organization.orgRoles.csvLead")
            .file("file", "admin.organization.csv.uploadFile")
            .lines("text", "admin.organization.orgRoles.csvLabel", "")
            .hint("role,email,department_path,scope\nFinance partner,alice@example.com,/Sales,department_and_below");
    });
    let ask = asking(
        "admin.organization.orgRoles.csvTitle",
        "admin.organization.orgRoles.csvPreview",
        cx,
    )
    .width(560.);
    let work = |api: &Api, given: &Given| {
        let csv = super::import::table_of(given)?;
        let input = RoleImportCsvInput {
            csv: csv.clone(),
            dry_run: Some(true),
        };
        Ok((csv, api.call::<RoleImportCsv>(&input)?))
    };
    board.ask_then(
        ask,
        form,
        window,
        cx,
        work,
        |board, (csv, found), window, cx| {
            preview(board, csv, found, window, cx);
        },
    );
}
fn preview(
    board: &mut Board<Duties>,
    csv: String,
    found: RoleImportCsvOutput,
    window: &mut Window,
    cx: &mut Context<Board<Duties>>,
) {
    let summary = cx.text_with(
        "admin.organization.orgRoles.csvSummary",
        &[
            ("total", found.total_rows.into()),
            ("assigned", found.assigned.into()),
            ("unchanged", found.unchanged.into()),
            ("errors", found.errors.into()),
        ],
    );
    let rows: Vec<_> = found
        .rows
        .iter()
        .map(|row| {
            let action = if row.action == "assign" {
                cx.text("admin.organization.orgRoles.importAssign")
            } else {
                cx.text(&format!("admin.organization.csv.action.{}", row.action))
            };
            let said = row.error.clone().unwrap_or_else(|| action.into());
            format!(
                "{}. {} \u{b7} {} \u{b7} {} \u{b7} {said}",
                row.row, row.role, row.email, row.department_path
            )
        })
        .collect();
    let may = found.errors == 0 && found.assigned > 0;
    if !may {
        let words = Arc::new((summary, rows));
        return tell(
            cx.text("admin.organization.orgRoles.csvTitle"),
            620.,
            move |_, cx| {
                column()
                    .gap(px(6.))
                    .child(note("error", words.0.clone(), Tone::Look, cx))
                    .children(words.1.iter().map(|row| quiet(row.clone(), cx)))
                    .into_any_element()
            },
            window,
            cx,
        );
    }
    let form = Form::new(window, cx, |form| {
        form.note_of(summary);
        for row in rows {
            form.note_of(row);
        }
    });
    let ask = asking(
        "admin.organization.orgRoles.csvTitle",
        "admin.organization.orgRoles.csvApply",
        cx,
    )
    .width(620.);
    board.ask(ask, form, "ui.saved", window, cx, move |api, _| {
        api.call::<RoleImportCsv>(&RoleImportCsvInput {
            csv: csv.clone(),
            dry_run: Some(false),
        })
    });
}

impl Sheet for Duties {
    type Read = ();

    fn read(&self, _: &Route, _: &App) -> Reading<()> {
        nothing()
    }
    fn title(&self, _: Option<&()>, cx: &App) -> SharedString {
        cx.text("admin.page.organization.orgRoles")
    }
    fn tabs(&self, (): &()) -> Vec<(&'static str, &'static str)> {
        vec![
            ("roles", "admin.organization.orgRoles.definitionsTitle"),
            ("holders", "admin.organization.orgRoles.holdersTitle"),
            ("conflicts", "admin.organization.orgRoles.sodTitle"),
        ]
    }
    fn actions(board: &Board<Self>, (): &(), cx: &mut Context<Board<Self>>) -> Parts {
        match board.tab() {
            "holders" => vec![
                press("resolve", "admin.organization.orgRoles.resolveTitle", cx)
                    .on_click(cx.listener(|board, _, window, cx| resolve(board, window, cx)))
                    .into_any_element(),
                press("import", "admin.organization.orgRoles.csvImport", cx)
                    .on_click(cx.listener(|board, _, window, cx| import(board, window, cx)))
                    .into_any_element(),
                press_first("assign", "admin.organization.orgRoles.assignHolder", cx)
                    .on_click(cx.listener(|board, _, window, cx| assign(board, window, cx)))
                    .into_any_element(),
            ],
            "conflicts" => vec![
                press_first("forbid", "admin.organization.orgRoles.sodAdd", cx)
                    .on_click(cx.listener(|board, _, window, cx| forbid(board, window, cx)))
                    .into_any_element(),
            ],
            _ => vec![
                press_first("create", "admin.organization.orgRoles.create", cx)
                    .on_click(cx.listener(|board, _, window, cx| ask_role(board, None, window, cx)))
                    .into_any_element(),
            ],
        }
    }
    fn draw(board: &Board<Self>, (): &(), _: &mut Window, _: &mut Context<Board<Self>>) -> Body {
        Body::Whole(match board.tab() {
            "holders" => board.sheet.holders.clone().into_any_element(),
            "conflicts" => board.sheet.conflicts.clone().into_any_element(),
            _ => board.sheet.roles.clone().into_any_element(),
        })
    }
    fn again(&mut self, cx: &mut Context<Board<Self>>) {
        self.roles.update(cx, |list, cx| list.again(cx));
        self.holders.update(cx, |list, cx| list.again(cx));
        self.conflicts.update(cx, |list, cx| list.again(cx));
    }
}
