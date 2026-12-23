//! A member, beside the list of them: what the directory says of them, their role, their ways in, where they are signed
//! in, and what they look after. Everything an administrator does for one person is done here.

use super::{
    people::{People, ROLES, role, standing},
    ways_in::{draw_sessions, draw_ways_in},
};
use crate::common::*;
use ows_api::{
    drive::{AdminOwnerTransfer, AdminOwnerTransferInput},
    identity::{
        AccountActivationList, AccountActivationListInput, MemberPasskeyList,
        MemberPasskeyListInput, PasswordReport, PasswordReportInput, SessionList, SessionListInput,
        SessionListOutput, account_activation_list::Activation, member_passkey_list::Passkey,
    },
    organization::{
        DirectoryAttributeList, DirectoryAttributeListInput, DirectoryProfileUpdate,
        DirectoryProfileUpdateInput, MemberDepartmentsSet, MemberDepartmentsSetInput, MemberList,
        MemberListInput, MemberOffboard, MemberOffboardInput, MemberProfileUpdate,
        MemberProfileUpdateInput, MemberRemove, MemberRemoveInput, MemberUpdate, MemberUpdateInput,
        directory_settings_get::CustomAttribute, member_list::Member,
    },
};
use std::{
    collections::{BTreeMap, BTreeSet},
    rc::Rc,
};

pub struct Person {
    id: String,
}
impl Person {
    pub fn new(id: String) -> Self {
        Self { id }
    }
}
pub struct Whole {
    pub person: Member,
    pub attributes: Vec<CustomAttribute>,
    pub sessions: Option<SessionListOutput>,
    pub passkeys: Vec<Passkey>,
    /// How their account of the workspace's own stands. None where a sign-in service keeps it.
    pub account: Option<ows_api::identity::password_report::Account>,
    pub activations: Vec<Activation>,
}

impl Sheet for Person {
    type Read = Whole;
    const FOLLOWS: &'static [&'static str] = &["organization.member", "identity.", "drive.owner"];

    fn read(&self, _: &Route, cx: &App) -> Reading<Whole> {
        let (id, lost) = (
            self.id.clone(),
            cx.text("admin.organization.grants.unavailable"),
        );
        reading(move |api| {
            let everyone = api.call::<MemberList>(&MemberListInput {
                responsibilities_for: Some(id.clone()),
                ..Default::default()
            });
            // Who may not see what someone looks after still sees them.
            let everyone =
                everyone.or_else(|_| api.call::<MemberList>(&MemberListInput::default()))?;
            let person = everyone.into_iter().find(|person| person.user_id == id);
            let person = person.ok_or_else(|| gone(lost))?;
            let user = id.clone();
            let report = api.call::<PasswordReport>(&PasswordReportInput::default());
            let accounts = report.map(|report| report.accounts).unwrap_or_default();
            Ok(Whole {
                person,
                attributes: api
                    .call::<DirectoryAttributeList>(&DirectoryAttributeListInput::default())
                    .unwrap_or_default(),
                sessions: api.call::<SessionList>(&SessionListInput { user }).ok(),
                passkeys: api
                    .call::<MemberPasskeyList>(&MemberPasskeyListInput {
                        user_id: id.clone(),
                    })
                    .map(|answer| answer.passkeys)
                    .unwrap_or_default(),
                account: accounts.into_iter().find(|account| account.user_id == id),
                activations: api
                    .call::<AccountActivationList>(&AccountActivationListInput {
                        user_id: Some(id.clone()),
                        status: Some("pending".into()),
                    })
                    .map(|answer| answer.activations)
                    .unwrap_or_default(),
            })
        })
    }
    fn title(&self, read: Option<&Whole>, cx: &App) -> SharedString {
        read.map_or_else(
            || Known::person(&self.id, cx),
            |read| read.person.name.clone().into(),
        )
    }
    fn draw(_: &Board<Self>, read: &Whole, _: &mut Window, cx: &mut Context<Board<Self>>) -> Body {
        let person = &read.person;
        let me = &Workspace::of(cx).me;
        let myself = me.user.id == person.user_id;
        let owner = me.workspace.as_ref().is_some_and(|one| one.role == "owner");
        // Owners are left to the owners, and administrators to whoever administers all of it.
        let mine = Known::may("people.manage", cx)
            && !myself
            && (person.role != "owner" || owner)
            && (person.role != "admin" || Known::is_whole(cx));
        let mut parts = vec![draw_face(person, myself, cx)];
        parts.push(draw_membership(person, mine, cx));
        parts.push(draw_profile(read, cx));
        if person.role != "guest" {
            parts.push(draw_place(person, cx));
        }
        parts.push(draw_ways_in(read, mine, cx));
        parts.extend(draw_sessions(read, cx));
        parts.extend(draw_duties(person, cx));
        if mine {
            parts.push(draw_leaving(person, cx));
        }
        Body::Parts(parts)
    }
}

fn draw_face(person: &Member, myself: bool, cx: &App) -> AnyElement {
    let picture = person.picture.clone();
    let you = myself.then(|| state(cx.text("admin.organization.you"), Tone::Plain, cx));
    row()
        .gap(px(14.))
        .child(ows_ui::people::person(
            &person.user_id,
            person.name.clone(),
            picture,
            56.,
            cx,
        ))
        .child(
            column()
                .min_w_0()
                .gap(px(2.))
                .children(person.title.clone())
                .children(person.email.clone().map(|email| quiet(email, cx)))
                .child(
                    row()
                        .gap(px(6.))
                        .child(standing(&person.state, cx))
                        .children(you),
                ),
        )
        .into_any_element()
}

fn draw_membership(person: &Member, mine: bool, cx: &mut Context<Board<Person>>) -> AnyElement {
    let mut actions: Parts = vec![];
    if mine {
        let shared = person.clone();
        actions.push(
            press("change-role", "admin.settings.change", cx)
                .small()
                .on_click(cx.listener(move |board, _, window, cx| {
                    change_role(board, &shared, window, cx);
                }))
                .into_any_element(),
        );
    }
    let joined = day(Some(person.joined_at), cx);
    block(cx.text("admin.people.membership"), None, actions, cx)
        .child(facts(
            vec![
                (cx.text("admin.organization.role"), role(&person.role, cx)),
                (cx.text("admin.organization.joined"), joined),
            ],
            cx,
        ))
        .into_any_element()
}

fn change_role(
    board: &mut Board<Person>,
    person: &Member,
    window: &mut Window,
    cx: &mut Context<Board<Person>>,
) {
    let me = Workspace::of(cx).me.workspace.as_ref();
    let owner = me.is_some_and(|organization| organization.role == "owner");
    let whole = Known::is_whole(cx);
    // Example people hold no power over real ones.
    let sample = person.source == "starter-team";
    let roles: Vec<_> = ROLES
        .into_iter()
        .filter(|role| match *role {
            "owner" => owner && !sample,
            "admin" => whole && !sample,
            _ => true,
        })
        .map(|role| {
            let lead = cx.text(&format!("admin.people.role.{role}"));
            Choice::from((role, super::people::role(role, cx))).with(lead)
        })
        .collect();
    let form = Form::new(window, cx, |form| {
        form.open("role", "admin.organization.role", &person.role, roles);
    });
    let ask = Ask::new(
        with("admin.organization.roleOf", "name", &person.name, cx),
        cx.text("admin.save"),
    );
    let user_id = person.user_id.clone();
    board.ask(ask, form, "ui.saved", window, cx, move |api, given| {
        api.call::<MemberUpdate>(&MemberUpdateInput {
            user_id: user_id.clone(),
            role: given.some("role"),
            state: None,
        })
    });
}

fn draw_profile(read: &Whole, cx: &mut Context<Board<Person>>) -> AnyElement {
    let person = &read.person;
    let shared = Rc::new((person.clone(), read.attributes.clone()));
    let edit = press("profile", "admin.settings.change", cx)
        .small()
        .on_click(cx.listener(move |board, _, window, cx| {
            edit_profile(board, &shared.0, &shared.1, window, cx);
        }));
    let text = |text: &Option<String>| SharedString::from(text.clone().unwrap_or_default());
    let mut all = vec![
        (
            cx.text("admin.organization.users.reading"),
            text(&person.reading),
        ),
        (
            cx.text("admin.organization.dirAdmin.field.phone"),
            text(&person.phone),
        ),
        (
            cx.text("admin.organization.dirAdmin.field.location"),
            text(&person.location),
        ),
        (
            cx.text("admin.people.employeeId"),
            text(&person.employee_id),
        ),
        (
            cx.text("admin.people.costCenter"),
            text(&person.cost_center),
        ),
        (
            cx.text("admin.people.employeeType"),
            text(&person.employee_type),
        ),
    ];
    for attribute in &read.attributes {
        let own = person.custom_attributes.as_ref();
        let value = own.and_then(|own| own.get(&attribute.key)).map(|value| {
            value
                .as_str()
                .map_or_else(|| value.to_string(), str::to_owned)
        });
        all.push((
            attribute.label.clone().into(),
            value.unwrap_or_default().into(),
        ));
    }
    let nothing = all.iter().all(|(_, fact)| fact.is_empty());
    let hidden = person.hidden_from_directory == Some(true);
    block(
        cx.text("admin.organization.users.directoryProfile"),
        None,
        vec![edit.into_any_element()],
        cx,
    )
    .child(facts(all, cx))
    .children(nothing.then(|| quiet(cx.text("admin.people.profile.none"), cx)))
    .children(hidden.then(|| {
        note(
            "visibility",
            cx.text("admin.people.hidden"),
            Tone::Plain,
            cx,
        )
    }))
    .into_any_element()
}

fn edit_profile(
    board: &mut Board<Person>,
    person: &Member,
    attributes: &[CustomAttribute],
    window: &mut Window,
    cx: &mut Context<Board<Person>>,
) {
    let of = |text: &Option<String>| text.clone().unwrap_or_default();
    // The fields of a form are named for good; an organization's own have their place in the list.
    let own: Vec<_> = ATTRIBUTES
        .into_iter()
        .zip(attributes.iter().cloned())
        .collect();
    let shown = own.clone();
    let form = Form::new(window, cx, |form| {
        form.line("title", "admin.people.title", &of(&person.title))
            .line(
                "reading",
                "admin.organization.users.reading",
                &of(&person.reading),
            )
            .help("admin.organization.users.readingLead")
            .line(
                "phone",
                "admin.organization.dirAdmin.field.phone",
                &of(&person.phone),
            )
            .line(
                "location",
                "admin.organization.dirAdmin.field.location",
                &of(&person.location),
            )
            .line(
                "employee",
                "admin.people.employeeId",
                &of(&person.employee_id),
            )
            .line(
                "center",
                "admin.people.costCenter",
                &of(&person.cost_center),
            )
            .line(
                "type",
                "admin.people.employeeType",
                &of(&person.employee_type),
            );
        for (name, attribute) in shown {
            let value = person.custom_attributes.as_ref();
            let value = value.and_then(|own| own.get(&attribute.key));
            let text = value.map(|value| {
                value
                    .as_str()
                    .map_or_else(|| value.to_string(), str::to_owned)
            });
            if attribute.value_type == "boolean" {
                form.yes(name, "", text.as_deref() == Some("true"));
            } else {
                form.line(name, "", &text.unwrap_or_default());
            }
            form.called(attribute.label.clone());
        }
        form.yes(
            "hidden",
            "admin.organization.users.hideFromDirectory",
            person.hidden_from_directory == Some(true),
        );
    });
    let title = with(
        "admin.organization.users.directoryProfileOf",
        "name",
        &person.name,
        cx,
    );
    let user = person.user_id.clone();
    let ask = Ask::new(title, cx.text("admin.save")).width(520.);
    board.ask(ask, form, "ui.saved", window, cx, move |api, given| {
        let custom: BTreeMap<String, Value> = own
            .iter()
            .map(|(name, attribute)| {
                let value = match attribute.value_type.as_str() {
                    "boolean" => given.yes(name).into(),
                    "number" => given.number(name).map_or(Value::Null, Value::from),
                    _ => given.some(name).map_or(Value::Null, Value::from),
                };
                (attribute.key.clone(), value)
            })
            .collect();
        api.call::<DirectoryProfileUpdate>(&DirectoryProfileUpdateInput {
            user_id: Some(user.clone()),
            reading: Some(given.some("reading")),
            title: Some(given.some("title")),
            phone: Some(given.some("phone")),
            location: Some(given.some("location")),
            hidden_from_directory: Some(given.yes("hidden")),
            custom_attributes: (!custom.is_empty()).then_some(custom),
        })?;
        api.call::<MemberProfileUpdate>(&MemberProfileUpdateInput {
            user_id: user.clone(),
            employee_id: Some(given.some("employee")),
            cost_center: Some(given.some("center")),
            employee_type: Some(given.some("type")),
            ..Default::default()
        })
    });
}
const ATTRIBUTES: [&str; 12] = [
    "own1", "own2", "own3", "own4", "own5", "own6", "own7", "own8", "own9", "own10", "own11",
    "own12",
];

/// Where someone stands in the organization: their manager and their departments.
fn draw_place(person: &Member, cx: &mut Context<Board<Person>>) -> AnyElement {
    let shared = person.clone();
    let edit = press("place", "admin.settings.change", cx)
        .small()
        .on_click(cx.listener(move |board, _, window, cx| {
            edit_place(board, &shared, window, cx);
        }));
    let none = cx.text("admin.organization.departments.noManager");
    let manager = person.manager_id.as_ref();
    let manager = manager.map_or(none, |id| Known::person(id, cx));
    let primary = person.primary_department_id.as_ref();
    let primary = primary
        .map(|id| Known::department(id, cx))
        .unwrap_or_default();
    let others = person.secondary_department_ids.iter().flatten();
    let others: Vec<_> = others
        .map(|id| Known::department(id, cx).to_string())
        .collect();
    block(
        cx.text("admin.people.place"),
        None,
        vec![edit.into_any_element()],
        cx,
    )
    .child(facts(
        vec![
            (cx.text("admin.organization.departments.manager"), manager),
            (
                cx.text("admin.organization.departments.primaryDepartment"),
                primary,
            ),
            (
                cx.text("admin.people.otherDepartments"),
                others.join(", ").into(),
            ),
        ],
        cx,
    ))
    .into_any_element()
}

fn edit_place(
    board: &mut Board<Person>,
    person: &Member,
    window: &mut Window,
    cx: &mut Context<Board<Person>>,
) {
    let people = Known::colleagues(&person.user_id, cx);
    let departments = Known::of(cx).departments.clone();
    let has_departments = !departments.is_empty();
    let form = Form::new(window, cx, |form| {
        let manager = person.manager_id.clone().unwrap_or_default();
        form.pick(
            "manager",
            "admin.organization.departments.manager",
            &manager,
            people,
        );
        if has_departments {
            let primary = person.primary_department_id.clone().unwrap_or_default();
            let others = person.secondary_department_ids.clone().unwrap_or_default();
            form.pick(
                "primary",
                "admin.organization.departments.primaryDepartment",
                &primary,
                departments.clone(),
            )
            .ticks(
                "others",
                "admin.people.otherDepartments",
                others,
                departments,
            );
        }
    });
    let ask = Ask::new(person.name.clone(), cx.text("admin.save")).width(520.);
    let user = person.user_id.clone();
    board.ask(ask, form, "ui.saved", window, cx, move |api, given| {
        api.call::<MemberProfileUpdate>(&MemberProfileUpdateInput {
            user_id: user.clone(),
            manager_id: Some(given.some("manager")),
            ..Default::default()
        })?;
        if has_departments {
            let primary = given.some("primary");
            let mut others = given.many("others");
            others.retain(|id| Some(id) != primary.as_ref());
            api.call::<MemberDepartmentsSet>(&MemberDepartmentsSetInput {
                user_id: user.clone(),
                primary_department_id: primary,
                secondary_department_ids: Some(others),
            })?;
        }
        Ok(())
    });
}

/// What they look after, that someone else has to take before they go.
fn draw_duties(person: &Member, cx: &mut Context<Board<Person>>) -> Option<AnyElement> {
    let duties = person.responsibilities.as_ref()?;
    let link = |id: String, name: String, under: SharedString, route: Route, cx: &App| {
        line(Some(front("assignment_ind", cx)), name, [under], vec![], cx)
            .id(SharedString::from(format!("duty {id}")))
            .cursor_pointer()
            .on_click(move |_, window, cx| open(route.clone(), window, cx))
            .into_any_element()
    };
    let page = |page: &str| Route::of(["admin", "p", page]);
    let mut rows: Parts = vec![];
    if duties.organization_head {
        let name = cx.text("admin.organization.account.heads").to_string();
        rows.push(link(
            "head".into(),
            name,
            "".into(),
            page("organization.account"),
            cx,
        ));
    }
    for department in &duties.departments {
        let under = cx.text("admin.organization.departments.heads");
        let mut route = page("organization.units");
        route.path.push(department.id.clone());
        rows.push(link(
            department.id.clone(),
            department.name.clone(),
            under,
            route,
            cx,
        ));
    }
    for group in &duties.groups {
        let mut under = cx
            .text(&format!("admin.organization.groups.role.{}", group.role))
            .to_string();
        if group.last_owner {
            under += " \u{b7} ";
            under += &cx.text("admin.organization.users.lastOwner");
        }
        let route = Route::of(["groups", &group.id, "members"]);
        rows.push(link(
            group.id.clone(),
            group.name.clone(),
            under.into(),
            route,
            cx,
        ));
    }
    for asset in duties.assets.iter().flatten() {
        let under = cx.text(if asset.role == "responsible" {
            "admin.organization.users.serviceOwner"
        } else {
            "admin.organization.users.serviceMaintainer"
        });
        let route = page("identity.sharedagents");
        rows.push(link(asset.id.clone(), asset.name.clone(), under, route, cx));
    }
    let count = duties.admin_assignments.as_ref().map_or(0, Vec::len);
    if count > 0 {
        let name = counted("admin.organization.grants.review", count, cx).to_string();
        let mut route = page("console.roles");
        route
            .path
            .extend(["person".to_owned(), person.user_id.clone()]);
        rows.push(link("grants".into(), name, "".into(), route, cx));
    }
    (!rows.is_empty()).then(|| {
        block(
            cx.text("admin.organization.users.handover"),
            None,
            vec![],
            cx,
        )
        .child(lines(rows, cx))
        .into_any_element()
    })
}

/// Going: for a while, for good, or as if they had never belonged here.
fn draw_leaving(person: &Member, cx: &mut Context<Board<Person>>) -> AnyElement {
    let active = person.state == "active";
    let (first, second, third) = (person.clone(), person.clone(), person.clone());
    let suspend = press(
        "suspend-one",
        if active {
            "admin.organization.users.suspend"
        } else {
            "admin.organization.users.reactivate"
        },
        cx,
    )
    .on_click(cx.listener(move |board, _, window, cx| {
        let input = MemberUpdateInput {
            user_id: first.user_id.clone(),
            role: None,
            state: Some(if active { "suspended" } else { "active" }.into()),
        };
        let work = move |api: &Api| api.call::<MemberUpdate>(&input);
        if !active {
            return board.act("admin.people.reactivated", window, cx, work);
        }
        let words = (
            counted("admin.people.suspend.title", 1, cx),
            cx.text("admin.people.suspend.lead"),
            cx.text("admin.organization.users.suspend"),
        );
        board.sure(words, true, "admin.people.suspended", window, cx, work);
    }));
    let depart = press("depart", "admin.organization.users.markDeparted", cx)
        .on_click(cx.listener(move |board, _, window, cx| depart(board, &second, window, cx)));
    let remove = press("remove", "admin.organization.users.remove", cx)
        .on_click(cx.listener(move |board, _, window, cx| remove(board, &third, window, cx)));
    block(cx.text("admin.people.leaving"), None, vec![], cx)
        .child(
            row()
                .flex_wrap()
                .gap(px(8.))
                .child(suspend)
                .child(depart)
                .child(remove),
        )
        .into_any_element()
}

fn depart(
    board: &mut Board<Person>,
    person: &Member,
    window: &mut Window,
    cx: &mut Context<Board<Person>>,
) {
    let form = Form::new(window, cx, |form| {
        form.note("admin.organization.users.offboardLead").line(
            "reason",
            "admin.organization.users.offboardReason",
            "",
        );
    });
    let title = with(
        "admin.organization.users.offboardTitle",
        "name",
        &person.name,
        cx,
    );
    let ask = asking_twice(title, "admin.organization.users.markDeparted", cx);
    let user_id = person.user_id.clone();
    let work = move |api: &Api, given: &Given| {
        api.call::<MemberOffboard>(&MemberOffboardInput {
            user_id: user_id.clone(),
            reason: given.some("reason"),
        })
    };
    board.ask_then(ask, form, window, cx, work, |board, _, window, cx| {
        toast(cx.text("admin.people.departed"), window, cx);
        board.close(window, cx);
    });
}

fn remove(
    board: &mut Board<Person>,
    person: &Member,
    window: &mut Window,
    cx: &mut Context<Board<Person>>,
) {
    let hands_over = Known::may("drive.sharing.manage", cx);
    let people = Known::colleagues(&person.user_id, cx);
    let form = Form::new(window, cx, |form| {
        form.note("admin.organization.users.removeLead");
        if hands_over {
            form.yes("transfer", "admin.organization.users.transferDrive", true)
                .pick("to", "admin.organization.users.transferTo", "", people)
                .needed()
                .help("admin.organization.users.transferLead")
                .when("transfer", &["true"]);
        } else {
            form.note("admin.organization.users.transferNotYours");
        }
    });
    let title = with(
        "admin.organization.users.removeTitle",
        "name",
        &person.name,
        cx,
    );
    let ask = asking_twice(title, "admin.organization.users.remove", cx);
    let user = person.user_id.clone();
    let work = move |api: &Api, given: &Given| {
        let mut handed = None;
        if given.yes("transfer") {
            handed = Some(api.call::<AdminOwnerTransfer>(&AdminOwnerTransferInput {
                from: user.clone(),
                to: given.text("to"),
            })?);
        }
        let user_id = user.clone();
        api.call::<MemberRemove>(&MemberRemoveInput { user_id })?;
        Ok(handed)
    };
    board.ask_then(ask, form, window, cx, work, |board, handed, window, cx| {
        let said = match handed {
            Some(handed) => cx.text_with(
                "admin.organization.users.transferred",
                &[
                    ("files", handed.files.len().into()),
                    ("drives", handed.drives.len().into()),
                ],
            ),
            None => cx.text("admin.people.removed"),
        };
        toast(said, window, cx);
        board.close(window, cx);
    });
}
