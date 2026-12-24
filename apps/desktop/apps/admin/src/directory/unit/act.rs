//! What is done to a department: its name and place, its heads, its space and its mail.

use super::*;

/// They stay in the organization and in their other departments.
pub(super) fn take_out(
    board: &mut Board<Unit>,
    people: Vec<Belonging>,
    window: &mut Window,
    cx: &mut Context<Board<Unit>>,
) {
    let known = Known::of(cx).people.clone();
    let inputs: Vec<_> = people
        .iter()
        .filter_map(|person| {
            let member = known.get(&person.member_id)?;
            let mut others = member.secondary_department_ids.clone().unwrap_or_default();
            others.retain(|id| *id != person.department_id);
            let mut primary = member.primary_department_id.clone();
            if person.is_primary {
                primary = (!others.is_empty()).then(|| others.remove(0));
            }
            Some(MemberDepartmentsSetInput {
                user_id: person.member_id.clone(),
                primary_department_id: primary,
                secondary_department_ids: Some(others),
            })
        })
        .collect();
    let words = (
        counted("admin.units.takeOut.title", people.len(), cx),
        cx.text("admin.units.takeOut.lead"),
        cx.text("admin.units.takeOut"),
    );
    if let Some(parts) = &board.sheet.parts {
        parts.members.update(cx, |list, cx| list.choose_none(cx));
    }
    board.sure(words, true, "ui.saved", window, cx, move |api| {
        for input in &inputs {
            api.call::<MemberDepartmentsSet>(input)?;
        }
        Ok(())
    });
}
pub(super) fn assign(
    board: &mut Board<Unit>,
    unit: &Department,
    window: &mut Window,
    cx: &mut Context<Board<Unit>>,
) {
    let people = Known::colleagues("", cx);
    let form = Form::new(window, cx, |form| {
        let kinds = choices("admin.units.assign.", ["primary", "secondary"], form.app());
        form.pick(
            "member",
            "admin.organization.departments.member",
            "",
            people,
        )
        .needed()
        .open(
            "kind",
            "admin.organization.departments.membership",
            "primary",
            kinds,
        );
    });
    let id = unit.id.clone();
    let known = Known::of(cx).people.clone();
    let before: std::collections::BTreeMap<_, _> = known
        .values()
        .map(|person| {
            let others = person.secondary_department_ids.clone().unwrap_or_default();
            (
                person.user_id.clone(),
                (person.primary_department_id.clone(), others),
            )
        })
        .collect();
    let ask = asking(
        "admin.organization.departments.assignMember",
        "admin.save",
        cx,
    );
    board.ask(ask, form, "ui.saved", window, cx, move |api, given| {
        let user_id = given.text("member");
        let (mut primary, mut others) = before.get(&user_id).cloned().unwrap_or_default();
        others.retain(|other| *other != id);
        if given.text("kind") == "primary" || primary.is_none() {
            primary = Some(id.clone());
        } else if primary.as_ref() != Some(&id) {
            others.push(id.clone());
        }
        api.call::<MemberDepartmentsSet>(&MemberDepartmentsSetInput {
            user_id,
            primary_department_id: primary,
            secondary_department_ids: Some(others),
        })
    });
}
pub(super) fn edit(
    board: &mut Board<Unit>,
    unit: &Department,
    window: &mut Window,
    cx: &mut Context<Board<Unit>>,
) {
    let form = Form::new(window, cx, |form| {
        let code = form
            .app()
            .text("admin.organization.departments.codePlaceholder");
        form.line("name", "admin.organization.name", &unit.name)
            .needed()
            .line(
                "code",
                "admin.organization.departments.code",
                unit.code.as_deref().unwrap_or_default(),
            )
            .hint(code)
            .number(
                "order",
                "admin.organization.departments.sortOrder",
                Some(unit.sort_order),
            )
            .help("admin.units.order");
    });
    let title = with(
        "admin.organization.departments.editTitle",
        "name",
        &unit.name,
        cx,
    );
    let (id, version) = (unit.id.clone(), unit.version);
    let ask = Ask::new(title, cx.text("admin.save"));
    board.ask(ask, form, "ui.saved", window, cx, move |api, given| {
        api.call::<DepartmentUpdate>(&DepartmentUpdateInput {
            id: id.clone(),
            name: given.some("name"),
            code: Some(given.some("code")),
            sort_order: given.whole("order"),
            expected_version: Some(version),
            ..Default::default()
        })
    });
}
/// The same as dragging it in the tree, for whoever does not.
pub(super) fn put_elsewhere(
    board: &mut Board<Unit>,
    unit: &Department,
    all: &[Department],
    window: &mut Window,
    cx: &mut Context<Board<Unit>>,
) {
    let places: Vec<_> = all
        .iter()
        .filter(|other| other.state == "active" && !is_in(&other.path, &unit.path))
        .map(|other| Choice::from((other.id.clone(), path_of(other))))
        .collect();
    let parent = unit.parent_id.clone().unwrap_or_default();
    let form = Form::new(window, cx, |form| {
        form.note("admin.organization.departments.moveLead")
            .pick(
                "parent",
                "admin.organization.departments.destinationParent",
                &parent,
                places,
            )
            .help("admin.units.top");
    });
    let title = with(
        "admin.organization.departments.moveTitle",
        "name",
        &unit.name,
        cx,
    );
    let (id, version) = (unit.id.clone(), unit.version);
    let ask = Ask::new(title, cx.text("admin.organization.departments.move"));
    board.ask(
        ask,
        form,
        "admin.units.moved",
        window,
        cx,
        move |api, given| {
            api.call::<DepartmentMove>(&DepartmentMoveInput {
                id: id.clone(),
                parent_id: given.some("parent"),
                sort_order: None,
                expected_version: Some(version),
            })
        },
    );
}
pub(super) fn change_heads(
    board: &mut Board<Unit>,
    unit: &Department,
    window: &mut Window,
    cx: &mut Context<Board<Unit>>,
) {
    let heads = unit.heads.iter().flatten();
    let heads: Vec<_> = heads.map(|head| head.member_id.clone()).collect();
    let people = Known::colleagues("", cx);
    let form = Form::new(window, cx, |form| {
        form.note("admin.organization.departments.headsLead").ticks(
            "heads",
            "admin.organization.departments.heads",
            heads,
            people,
        );
    });
    let title = with(
        "admin.organization.departments.headsTitle",
        "name",
        &unit.name,
        cx,
    );
    let (id, version) = (unit.id.clone(), unit.version);
    let ask = Ask::new(title, cx.text("admin.save")).width(520.);
    board.ask(ask, form, "ui.saved", window, cx, move |api, given| {
        api.call::<DepartmentUpdate>(&DepartmentUpdateInput {
            id: id.clone(),
            head_ids: Some(given.many("heads")),
            expected_version: Some(version),
            ..Default::default()
        })
    });
}
/// Links a Chat space whose members follow the department, or brings it up to date.
pub(super) fn link_space(
    board: &mut Board<Unit>,
    unit: &Department,
    window: &mut Window,
    cx: &mut Context<Board<Unit>>,
) {
    let linked = unit.chat_space_id.is_some();
    let below = unit.chat_space_include_descendants.unwrap_or(true);
    let known = Known::of(cx);
    let parts = board.sheet.parts.as_ref();
    let rows = parts.map(|parts| parts.members.read(cx).rows().to_vec());
    let mut people: Vec<Choice> = vec![];
    for person in rows.unwrap_or_default() {
        let known = known.people.get(&person.member_id);
        let fits = known.is_some_and(|known| known.state == "active" && known.role != "guest");
        let new = !people.iter().any(|choice| choice.value == person.member_id);
        if fits && new && (below || person.department_id == unit.id) {
            people.push(Choice::from((person.member_id, person.name)));
        }
    }
    let form = Form::new(window, cx, |form| {
        form.note("admin.organization.departments.chatSpaceLead");
        if people.is_empty() {
            form.note("admin.organization.departments.noSpaceMembers");
            return;
        }
        form.note(if linked {
            "admin.organization.departments.rolesHelp"
        } else {
            "admin.organization.departments.spaceRolesLead"
        })
        .pick(
            "owner",
            "admin.organization.groups.role.owner",
            "",
            people.clone(),
        );
        if linked {
            form.help("admin.organization.departments.keepOwner");
        }
        form.ticks("managers", "admin.units.space.managers", [], people)
            .help("admin.organization.departments.managerHelp")
            .yes(
                "heads",
                "admin.organization.departments.appointHeads",
                false,
            );
    });
    let action = if linked {
        "admin.organization.departments.chatSpaceSync"
    } else {
        "admin.organization.departments.chatSpaceEnable"
    };
    let id = unit.id.clone();
    let ask = asking("admin.organization.departments.chatSpace", action, cx);
    board.ask(ask, form, "ui.saved", window, cx, move |api, given| {
        let owner = given.some("owner");
        let mut managers = given.many("managers");
        managers.retain(|id| Some(id) != owner.as_ref());
        api.call::<DepartmentSpaceSet>(&DepartmentSpaceSetInput {
            id: id.clone(),
            enabled: true,
            include_descendants: Some(below),
            appoint_heads: Some(given.yes("heads")),
            manager_ids: Some(managers),
            owner_id: owner,
            name: None,
        })
    });
}
pub(super) fn unlink_space(
    board: &mut Board<Unit>,
    unit: &Department,
    window: &mut Window,
    cx: &mut Context<Board<Unit>>,
) {
    let words = (
        cx.text("admin.organization.departments.chatSpaceDisable"),
        with(
            "admin.organization.departments.disconnectHelp",
            "name",
            &unit.name,
            cx,
        ),
        cx.text("admin.organization.departments.chatSpaceDisable"),
    );
    let input = DepartmentSpaceSetInput {
        id: unit.id.clone(),
        enabled: false,
        include_descendants: unit.chat_space_include_descendants,
        ..Default::default()
    };
    board.sure(words, true, "ui.saved", window, cx, move |api| {
        api.call::<DepartmentSpaceSet>(&input)
    });
}
pub(super) fn change_mail(
    board: &mut Board<Unit>,
    group: String,
    address: &str,
    window: &mut Window,
    cx: &mut Context<Board<Unit>>,
) {
    let form = Form::new(window, cx, |form| {
        let hint = form
            .app()
            .text("admin.organization.groups.departmentExample");
        form.line(
            "address",
            "admin.organization.groups.departmentMail",
            address,
        )
        .hint(hint)
        .help("admin.organization.groups.departmentHelp");
        if !address.is_empty() {
            form.note("admin.organization.groups.stopMailHint");
        }
    });
    let ask = asking("admin.organization.groups.departmentMail", "admin.save", cx);
    let said = "admin.organization.groups.mailSaved";
    board.ask(ask, form, said, window, cx, move |api, given| {
        api.call::<GroupSettingsUpdate>(&GroupSettingsUpdateInput {
            id: group.clone(),
            email: Some(given.some("address").map(|address| address.to_lowercase())),
            ..Default::default()
        })
    });
}
