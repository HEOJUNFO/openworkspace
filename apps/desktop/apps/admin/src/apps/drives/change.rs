//! What is changed about a shared drive: its members, rules, limit and governance.

use super::*;

pub(super) fn add_member(
    board: &mut Board<One>,
    window: &mut Window,
    cx: &mut Context<Board<One>>,
) {
    let Some(read) = board.read.ready() else {
        return;
    };
    let had: Vec<_> = read.drive.members.iter().flatten().collect();
    let had: Vec<_> = had
        .into_iter()
        .map(|member| member.user_id.clone())
        .collect();
    let services = read.services.iter().filter(|one| !had.contains(&one.id));
    let services: Vec<Choice> = services
        .map(|one| (one.id.clone(), one.name.clone()).into())
        .collect();
    let has_services = !services.is_empty();
    let kinds = vec![
        ("person", cx.text("admin.drive.teamDrives.people")).into(),
        ("service", cx.text("admin.drive.teamDrives.serviceAccounts")).into(),
    ];
    let roles = roles_of(&ROLES, cx);
    let form = Form::new(window, cx, |form| {
        if has_services {
            form.one("kind", "admin.drives.kind", "person", kinds);
        }
        form.people("person", "admin.drive.teamDrives.people", |people| {
            people.finds(&["person"], &["directory"]).without(had)
        })
        .needed();
        if has_services {
            form.when("kind", &["person"])
                .pick(
                    "service",
                    "admin.drive.teamDrives.serviceAccounts",
                    "",
                    services,
                )
                .needed()
                .when("kind", &["service"]);
        }
        form.one("role", "admin.drive.adminFiles.role", "viewer", roles);
    });
    let ask = asking(
        "admin.drive.teamDrives.addMember",
        "admin.drive.teamDrives.addMember",
        cx,
    );
    let (id, said) = (board.sheet.id.clone(), "admin.drive.teamDrives.memberAdded");
    board.ask(ask, form, said, window, cx, move |api, given| {
        let mut chosen: Vec<_> = given
            .people("person")
            .into_iter()
            .map(|one| one.id)
            .collect();
        if given.text("kind") == "service" {
            chosen = given.some("service").into_iter().collect();
        }
        for user_id in chosen {
            api.call::<AdminDriveMemberAdd>(&AdminDriveMemberAddInput {
                id: id.clone(),
                user_id,
                role: given.text("role"),
            })?;
        }
        Ok(())
    });
}
pub(super) fn change_role(
    board: &mut Board<One>,
    member: &Member,
    window: &mut Window,
    cx: &mut Context<Board<One>>,
) {
    let roles = roles_of(&ROLES, cx);
    let form = Form::new(window, cx, |form| {
        form.one("role", "admin.drive.adminFiles.role", &member.role, roles);
    });
    let name = member_name(member, cx);
    let title = with("admin.drive.teamDrives.roleFor", "name", name, cx);
    let (id, user_id) = (board.sheet.id.clone(), member.user_id.clone());
    let (ask, said) = (
        Ask::new(title, cx.text("admin.save")),
        "admin.drive.teamDrives.roleSaved",
    );
    board.ask(ask, form, said, window, cx, move |api, given| {
        api.call::<AdminDriveMemberUpdate>(&AdminDriveMemberUpdateInput {
            id: id.clone(),
            user_id: user_id.clone(),
            role: given.text("role"),
        })
    });
}
pub(super) fn remove_member(
    board: &mut Board<One>,
    member: &Member,
    window: &mut Window,
    cx: &mut Context<Board<One>>,
) {
    let name = member_name(member, cx);
    let words = (
        with("admin.drives.removeTitle", "name", name, cx),
        cx.text("admin.drives.removeLead"),
        cx.text("admin.drive.teamDrives.removeAccess"),
    );
    let input = AdminDriveMemberRemoveInput {
        id: board.sheet.id.clone(),
        user_id: member.user_id.clone(),
    };
    let said = "admin.drive.teamDrives.memberRemoved";
    board.sure(words, true, said, window, cx, move |api| {
        api.call::<AdminDriveMemberRemove>(&input)
    });
}
pub(super) fn change_rule(
    board: &mut Board<One>,
    key: &'static str,
    window: &mut Window,
    cx: &mut Context<Board<One>>,
) {
    let Some(read) = board.read.ready() else {
        return;
    };
    let (on, lock) = rule_of(&read.drive, key);
    let before = lock.map(|lock| lock.reason.clone());
    let expected_version = read.drive.settings_version;
    let form = Form::new(window, cx, |form| {
        form.yes("on", "admin.drive.teamDrives.allowed", on)
            .yes("lock", "admin.drive.adminFiles.lock", before.is_some())
            .line(
                "reason",
                "admin.drive.adminFiles.reason",
                before.as_deref().unwrap_or_default(),
            )
            .when("lock", &["true"])
            .needed();
    });
    let title = cx.text(&format!("admin.drive.teamDrives.{key}"));
    let ask = Ask::new(title, cx.text("admin.save")).width(520.);
    let id = board.sheet.id.clone();
    board.ask(ask, form, SAVED, window, cx, move |api, given| {
        let lock = given.yes("lock").then(|| given.text("reason"));
        api.call::<AdminDriveSettingChange>(&AdminDriveSettingChangeInput {
            id: id.clone(),
            key: key.to_owned(),
            value: given.yes("on"),
            expected_version,
            lock: (lock != before).then_some(lock),
        })
    });
}
pub(super) fn change_limit(
    board: &mut Board<One>,
    window: &mut Window,
    cx: &mut Context<Board<One>>,
) {
    let storage = board.read.ready().and_then(|read| read.storage.as_ref());
    let now = storage.and_then(|storage| storage.limit_bytes);
    // The largest unit that says the limit without a fraction.
    let unit = |bytes: i64| {
        let fits = |(_, one): &&(&str, i64)| bytes % one == 0;
        let units = UNITS.iter().filter(fits);
        units
            .max_by_key(|(_, one)| *one)
            .copied()
            .unwrap_or(UNITS[1])
    };
    let (name, one) = now.map_or(UNITS[1], unit);
    let units = UNITS.map(|(unit, _)| Choice::from((unit, unit))).into();
    let form = Form::new(window, cx, |form| {
        form.yes("limited", "admin.drives.limited", now.is_some())
            .number(
                "size",
                "admin.drive.teamDrives.quotaPlaceholder",
                now.map(|now| now / one),
            )
            .when("limited", &["true"])
            .needed()
            .one("unit", "admin.drive.teamDrives.quotaUnit", name, units)
            .when("limited", &["true"]);
    });
    let ask = asking("admin.drive.teamDrives.quotaInput", "admin.save", cx);
    let (id, said) = (board.sheet.id.clone(), "admin.drive.teamDrives.quotaSaved");
    board.ask(ask, form, said, window, cx, move |api, given| {
        let unit = given.text("unit");
        let one = UNITS.iter().find(|(name, _)| *name == unit);
        let one = one.map_or(1, |(_, one)| *one);
        let limit = given.whole("size").map(|size| size * one);
        api.call::<StorageLimitsSet>(&StorageLimitsSetInput {
            drive_limit: Some(DriveLimit {
                drive_id: id.clone(),
                limit_bytes: limit
                    .filter(|_| given.yes("limited"))
                    .map(|limit| limit as f64),
                note: None,
            }),
            ..Default::default()
        })
    });
}
pub(super) fn change_governance(
    board: &mut Board<One>,
    window: &mut Window,
    cx: &mut Context<Board<One>>,
) {
    let Some(read) = board.read.ready() else {
        return;
    };
    let (now, labels) = (read.governance.clone(), read.labels.clone());
    let expected_version = read.drive.settings_version;
    let access = now.access_approval.clone();
    let publish = now.publish_approval.clone();
    let named = |ids: &[String], cx: &App| -> Vec<Someone> {
        let people = &Known::of(cx).people;
        let ids = ids.iter().map(|id| {
            let name = people.get(id).map_or(id, |person| &person.name);
            Someone::person(id.clone(), name.clone())
        });
        ids.collect()
    };
    let (access_people, publish_people) = (
        named(&access.approver_user_ids, cx),
        named(&publish.approver_user_ids, cx),
    );
    let departments = Known::of(cx).departments.clone();
    let none = |words: &str, cx: &App| {
        let mut all = vec![Choice::from(("", cx.text(words)))];
        all.extend(departments.iter().cloned());
        all
    };
    let owners = none("admin.drive.teamDrives.governance.ownerDeptNone", cx);
    let owning = none("admin.drive.teamDrives.governance.useOwnerDepartment", cx);
    let audiences = choices("admin.drive.teamDrives.governance.audience.", AUDIENCES, cx);
    let sources = choices(
        "admin.drive.teamDrives.governance.approverSource.",
        APPROVERS,
        cx,
    );
    let given_roles = roles_of(&GIVEN_ROLES, cx);
    let mut label_choices = vec![Choice::from((
        "",
        cx.text("admin.drive.teamDrives.governance.defaultLabelNone"),
    ))];
    label_choices.extend(labels);
    let form = Form::new(window, cx, |form| {
        form.pick(
            "owner",
            "admin.drive.teamDrives.governance.ownerDepartment",
            now.owner_department_id.as_deref().unwrap_or_default(),
            owners,
        )
        .one(
            "audience",
            "admin.drive.teamDrives.governance.defaultAudience",
            &now.default_audience,
            audiences,
        )
        .ticks(
            "departments",
            "admin.drive.teamDrives.governance.selectDepartments",
            now.default_department_ids.clone(),
            departments.clone(),
        )
        .when("audience", &["departments"])
        .one(
            "audienceRole",
            "admin.drive.teamDrives.governance.defaultRole",
            &now.default_audience_role,
            given_roles,
        )
        .when("audience", &["members", "departments"])
        .heading("admin.drive.teamDrives.governance.accessHeading")
        .one(
            "approver",
            "admin.drive.teamDrives.governance.approverSource",
            &access.approver_source,
            sources.clone(),
        )
        .pick(
            "approverDepartment",
            "admin.drive.teamDrives.governance.approverDepartment",
            access.department_id.as_deref().unwrap_or_default(),
            owning.clone(),
        )
        .when("approver", &HEADS)
        .people(
            "approvers",
            "admin.drive.teamDrives.governance.designatedApprovers",
            |people| {
                people
                    .finds(&["person"], &["directory"])
                    .having(access_people)
            },
        )
        .when("approver", &LEADERS)
        .number(
            "approvals",
            "admin.drive.teamDrives.governance.requiredApprovals",
            Some(access.required_approvals),
        )
        .needed()
        .yes(
            "crossDepartment",
            "admin.drive.teamDrives.governance.allowCrossDepartment",
            access.allow_cross_department_requests,
        )
        .yes(
            "crossOrganization",
            "admin.drive.teamDrives.governance.allowCrossOrganization",
            access.allow_cross_organization_requests,
        )
        .help("admin.drive.teamDrives.governance.crossOrgGuestsHint")
        .heading("admin.drive.teamDrives.governance.publishHeading")
        .yes(
            "publishing",
            "admin.drive.teamDrives.governance.publishEnabled",
            publish.enabled,
        )
        .one(
            "publisher",
            "admin.drive.teamDrives.governance.publishApproverSource",
            &publish.approver_source,
            sources,
        )
        .when("publishing", &["true"])
        .pick(
            "publisherDepartment",
            "admin.drive.teamDrives.governance.approverDepartment",
            publish.department_id.as_deref().unwrap_or_default(),
            owning,
        )
        .when("publisher", &HEADS)
        .people(
            "publishers",
            "admin.drive.teamDrives.governance.designatedApprovers",
            |people| {
                people
                    .finds(&["person"], &["directory"])
                    .having(publish_people)
            },
        )
        .when("publisher", &LEADERS)
        .number(
            "publishApprovals",
            "admin.drive.teamDrives.governance.publishRequiredApprovals",
            Some(publish.required_approvals),
        )
        .needed()
        .when("publishing", &["true"])
        .pick(
            "label",
            "admin.drive.teamDrives.governance.defaultLabel",
            publish.default_label_id.as_deref().unwrap_or_default(),
            label_choices,
        )
        .when("publishing", &["true"])
        .yes(
            "locks",
            "admin.drive.teamDrives.governance.lockOnPublish",
            publish.lock_on_publish,
        )
        .when("publishing", &["true"]);
    });
    let ask = asking(
        "admin.drive.teamDrives.governance.title",
        "admin.drive.teamDrives.governance.save",
        cx,
    );
    let id = board.sheet.id.clone();
    let said = "admin.drive.teamDrives.governance.saved";
    board.ask(
        ask.width(620.),
        form,
        said,
        window,
        cx,
        move |api, given| {
            let ids = |field: &str| -> Vec<String> {
                given.people(field).into_iter().map(|one| one.id).collect()
            };
            // What is not asked, since what it belongs to is off, stays as it was.
            let asks_publishing = given.yes("publishing");
            let whole =
                |field, before: i64| Some(given.whole(field).unwrap_or(before).clamp(1, 20));
            let access_approval = AccessPolicy {
                approver_source: Some(given.text("approver")),
                required_approvals: whole("approvals", access.required_approvals),
                approver_user_ids: Some(ids("approvers")),
                department_id: Some(given.some("approverDepartment")),
                allow_cross_department_requests: Some(given.yes("crossDepartment")),
                allow_cross_organization_requests: Some(given.yes("crossOrganization")),
            };
            let publish_approval = PublishPolicy {
                enabled: Some(asks_publishing),
                approver_source: given.some("publisher"),
                required_approvals: asks_publishing
                    .then(|| whole("publishApprovals", publish.required_approvals))
                    .flatten(),
                approver_user_ids: asks_publishing.then(|| ids("publishers")),
                department_id: asks_publishing.then(|| given.some("publisherDepartment")),
                default_label_id: asks_publishing.then(|| given.some("label")),
                lock_on_publish: asks_publishing.then(|| given.yes("locks")),
            };
            api.call::<DriveGovernanceUpdate>(&DriveGovernanceUpdateInput {
                id: id.clone(),
                governance: Policy {
                    owner_department_id: Some(given.some("owner")),
                    default_audience: Some(given.text("audience")),
                    default_audience_role: given.some("audienceRole"),
                    default_department_ids: Some(given.many("departments")),
                    access_approval: Some(access_approval),
                    publish_approval: Some(publish_approval),
                },
                expected_version,
            })
        },
    );
}
