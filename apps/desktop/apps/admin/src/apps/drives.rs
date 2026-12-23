//! Apps, Manage shared drives: every shared drive of the organization, who manages it, what it allows, how access to
//! it is approved and how much it may hold.

use crate::common::*;
use ows_api::{
    admin::{StorageLimitsSet, StorageLimitsSetInput, storage_limits_set::DriveLimit},
    drive::{
        AdminDriveGet, AdminDriveGetInput, AdminDriveList, AdminDriveListInput,
        AdminDriveMemberAdd, AdminDriveMemberAddInput, AdminDriveMemberRemove,
        AdminDriveMemberRemoveInput, AdminDriveMemberUpdate, AdminDriveMemberUpdateInput,
        AdminDriveSettingChange, AdminDriveSettingChangeInput, DriveCreate, DriveCreateInput,
        DriveGovernanceGet, DriveGovernanceGetInput, DriveGovernanceUpdate,
        DriveGovernanceUpdateInput, DriveStorageGet, DriveStorageGetInput,
        DriveStorageGetOutput as Storage, LabelDefinitionList, LabelDefinitionListInput,
        PolicyCreationGet, PolicyCreationGetInput,
        admin_drive_get::{Drive, Member},
        drive_get::{AllowGuests as Lock, Governance},
        drive_governance_update::{
            AccessApproval as AccessPolicy, Governance as Policy, PublishApproval as PublishPolicy,
        },
    },
    identity::{
        ServiceaccountList, ServiceaccountListInput, serviceaccount_list::Account as ServiceAccount,
    },
};
use ows_ui::{pick::Someone, when::size};

const ROLES: [&str; 5] = [
    "viewer",
    "commenter",
    "contributor",
    "contentManager",
    "manager",
];
const GIVEN_ROLES: [&str; 3] = ["viewer", "commenter", "contributor"];
const RULES: [&str; 4] = [
    "allowGuests",
    "allowNonMembers",
    "allowViewerCopies",
    "creatorsManage",
];
const AUDIENCES: [&str; 3] = ["none", "members", "departments"];
const APPROVERS: [&str; 4] = [
    "drive_managers",
    "department_heads",
    "designated",
    "org_admins",
];
/// Of those, the ones that come with a further question.
const HEADS: [&str; 1] = ["department_heads"];
const LEADERS: [&str; 1] = ["designated"];
const SAVED: &str = "admin.drive.teamDrives.settingsSaved";
const UNITS: [(&str, i64); 4] = [
    ("MB", 1 << 20),
    ("GB", 1 << 30),
    ("TB", 1 << 40),
    ("KB", 1 << 10),
];

fn role_name(role: &str, cx: &App) -> SharedString {
    match role {
        "contributor" | "contentManager" => cx.text(&format!("admin.drive.teamDrives.{role}")),
        _ => cx.text(&format!("admin.drive.adminFiles.roles.{role}")),
    }
}
fn roles_of(roles: &[&'static str], cx: &App) -> Vec<Choice> {
    let roles = roles.iter();
    roles
        .map(|role| (*role, role_name(role, cx)).into())
        .collect()
}
fn member_name(member: &Member, cx: &App) -> SharedString {
    let known = Known::of(cx).people.get(&member.user_id);
    let known = known.map(|person| person.name.clone());
    let name = member.name.clone().filter(|name| !name.is_empty());
    name.or(known)
        .unwrap_or_else(|| member.user_id.clone())
        .into()
}
fn drive_name(drive: &Drive, cx: &App) -> SharedString {
    if drive.name.is_empty() {
        cx.text("admin.drive.teamDrives.unnamed")
    } else {
        drive.name.clone().into()
    }
}
fn is_active(member: &&Member) -> bool {
    member.inactive != Some(true)
}
fn members_of(drive: &Drive) -> impl Iterator<Item = &Member> {
    drive.members.iter().flatten().filter(is_active)
}
fn managers(drive: &Drive, cx: &App) -> SharedString {
    let managers = members_of(drive).filter(|member| member.role == "manager");
    let managers: Vec<_> = managers.map(|member| member_name(member, cx)).collect();
    if managers.is_empty() {
        cx.text("admin.drive.teamDrives.noManagers")
    } else {
        managers.join(", ").into()
    }
}

pub struct Drives {
    list: Entity<Records<Drive>>,
}
impl Made for Drives {
    fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let opened = on(cx, |board: &mut Board<Self>, drive: Drive, window, cx| {
            let list = board.sheet.list.clone();
            list.update(cx, |list, cx| list.mark(Some(drive.id.clone()), cx));
            board.beside::<One>(drive.id.clone(), window, cx, |_, _| One { id: drive.id });
        });
        let states = vec![
            (String::new(), cx.text("admin.drives.all")),
            ("none".into(), cx.text("admin.drive.teamDrives.noManagers")),
        ];
        let list = cx.new(|cx| {
            Records::<Drive>::new(
                |drive| drive.id.clone(),
                |api, _| {
                    Ok(api
                        .call::<AdminDriveList>(&AdminDriveListInput::default())?
                        .into())
                },
                window,
                cx,
            )
            .column("admin.drive.adminFiles.name", drive_name)
            .drawn(|drive, cx| {
                let trashed = drive
                    .trashed_at
                    .map(|_| cx.text("admin.drive.adminFiles.inTrash"));
                two(drive_name(drive, cx), trashed.unwrap_or_default(), cx)
            })
            .column("admin.drive.teamDrives.managers", managers)
            .column("admin.drive.teamDrives.members", |drive, _| {
                members_of(drive).count().to_string().into()
            })
            .by(|drive| members_of(drive).count() as f64)
            .wide(110.)
            .searched("admin.drives.search", window, cx)
            .filtered("managers", states)
            .fits(|drive, query, _| {
                let is_led = members_of(drive).any(|member| member.role == "manager");
                query.get("managers").is_none() || !is_led
            })
            .opens(move |drive, window, cx| opened(drive.clone(), window, cx))
            .saves("shared-drives.csv")
            .says("groups", "admin.drive.teamDrives.noMatching", None)
        });
        Self { list }
    }
}
impl Sheet for Drives {
    /// Whether the person may make a shared drive.
    type Read = bool;
    const FOLLOWS: &'static [&'static str] = &["files.drive"];

    fn read(&self, _: &Route, _: &App) -> Reading<bool> {
        reading(|api| {
            let policy = api.call::<PolicyCreationGet>(&PolicyCreationGetInput {})?;
            Ok(policy.allow_shared_drive_creation)
        })
    }
    fn title(&self, _: Option<&bool>, cx: &App) -> SharedString {
        cx.text("admin.drive.teamDrives.title")
    }
    fn actions(_: &Board<Self>, may_create: &bool, cx: &mut Context<Board<Self>>) -> Parts {
        if !may_create {
            let words = cx.text("admin.drive.teamDrives.creationOff");
            return vec![quiet(words, cx).into_any_element()];
        }
        vec![first(
            "create-drive",
            "admin.drives.create",
            cx,
            |board, window, cx| {
                create(board, window, cx);
            },
        )]
    }
    fn draw(board: &Board<Self>, _: &bool, _: &mut Window, _: &mut Context<Board<Self>>) -> Body {
        filling(vec![], board.sheet.list.clone())
    }
    fn went(board: &mut Board<Self>, _: &mut Window, cx: &mut Context<Board<Self>>) {
        if board.is_beside().is_none() {
            let list = board.sheet.list.clone();
            list.update(cx, |list, cx| list.mark(None, cx));
        }
    }
    fn again(&mut self, cx: &mut Context<Board<Self>>) {
        self.list.update(cx, |list, cx| list.again(cx));
    }
}
fn create(board: &mut Board<Drives>, window: &mut Window, cx: &mut Context<Board<Drives>>) {
    let form = Form::new(window, cx, |form| {
        form.note("admin.drives.createLead")
            .line("name", "admin.drive.adminFiles.name", "")
            .needed();
    });
    let ask = asking("admin.drives.create", "admin.organization.create", cx);
    board.ask(
        ask,
        form,
        "admin.drives.created",
        window,
        cx,
        |api, given| {
            api.call::<DriveCreate>(&DriveCreateInput {
                name: given.text("name"),
            })
        },
    );
}

/// One shared drive, beside the list.
struct One {
    id: String,
}
pub struct Read {
    drive: Drive,
    governance: Governance,
    storage: Option<Storage>,
    services: Vec<ServiceAccount>,
    /// The active labels that a published file may be given.
    labels: Vec<Choice>,
}

fn add_member(board: &mut Board<One>, window: &mut Window, cx: &mut Context<Board<One>>) {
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
fn change_role(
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
fn remove_member(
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

/// A rule's value and who locked it.
fn rule_of<'a>(drive: &'a Drive, key: &str) -> (bool, Option<&'a Lock>) {
    let (rules, locks) = (&drive.settings, &drive.locks);
    match key {
        "allowGuests" => (rules.allow_guests, locks.allow_guests.as_ref()),
        "allowNonMembers" => (rules.allow_non_members, locks.allow_non_members.as_ref()),
        "allowViewerCopies" => (
            rules.allow_viewer_copies,
            locks.allow_viewer_copies.as_ref(),
        ),
        _ => (rules.creators_manage, locks.creators_manage.as_ref()),
    }
}
fn change_rule(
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
fn change_limit(board: &mut Board<One>, window: &mut Window, cx: &mut Context<Board<One>>) {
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

fn change_governance(board: &mut Board<One>, window: &mut Window, cx: &mut Context<Board<One>>) {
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

impl Sheet for One {
    type Read = Read;
    const FOLLOWS: &'static [&'static str] = &["files.drive"];

    fn read(&self, _: &Route, _: &App) -> Reading<Read> {
        let id = self.id.clone();
        reading(move |api| {
            let drive = api.call::<AdminDriveGet>(&AdminDriveGetInput { id: id.clone() })?;
            let governance =
                api.call::<DriveGovernanceGet>(&DriveGovernanceGetInput { id: id.clone() })?;
            // The rest belongs to other rights: who lacks one still sees the drive.
            let storage = api.call::<DriveStorageGet>(&DriveStorageGetInput { id });
            let services = api.call::<ServiceaccountList>(&ServiceaccountListInput::default());
            let services = services.map(|read| read.accounts).unwrap_or_default();
            let labels = api.call::<LabelDefinitionList>(&LabelDefinitionListInput::default());
            let labels = labels.unwrap_or_default().into_iter();
            Ok(Read {
                drive: Drive {
                    settings_version: drive.settings_version.max(governance.settings_version),
                    ..drive
                },
                governance: governance.governance,
                storage: storage.ok(),
                services: services
                    .into_iter()
                    .filter(|one| one.state == "active")
                    .collect(),
                labels: labels.map(|label| (label.id, label.name).into()).collect(),
            })
        })
    }
    fn title(&self, read: Option<&Read>, cx: &App) -> SharedString {
        read.map(|read| drive_name(&read.drive, cx))
            .unwrap_or_default()
    }
    fn draw(
        board: &Board<Self>,
        read: &Read,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let mut parts = vec![draw_members(board, &read.drive, cx)];
        if let Some(storage) = &read.storage {
            parts.push(draw_storage(storage, cx));
        }
        parts.push(draw_rules(board, &read.drive, cx));
        parts.push(draw_governance(&read.governance, &read.labels, cx));
        Body::Parts(parts)
    }
}
fn draw_members(board: &Board<One>, drive: &Drive, cx: &mut Context<Board<One>>) -> AnyElement {
    let own = Workspace::of(cx).me.user.id.clone();
    let rows = drive.members.iter().flatten().map(|member| {
        let name = member_name(member, cx);
        let is_service = member.kind.as_deref() == Some("service");
        let mut under = vec![role_name(&member.role, cx)];
        if is_service {
            under.push(cx.text("admin.drive.teamDrives.serviceAccount"));
        }
        if member.inactive == Some(true) {
            under.push(cx.text("admin.drive.teamDrives.memberInactive"));
        }
        let mut back: Parts = vec![];
        // Nobody changes their own access from here: another administrator does.
        if own != member.user_id {
            let (one, id) = (member.clone(), &member.user_id);
            if member.inactive != Some(true) {
                let (name, label) = (format!("role {id}"), "admin.change");
                back.push(tool(
                    name,
                    "edit",
                    label,
                    board,
                    cx,
                    move |board, window, cx| {
                        change_role(board, &one, window, cx);
                    },
                ));
            }
            let one = member.clone();
            let (name, label) = (
                format!("remove {id}"),
                "admin.drive.teamDrives.removeAccess",
            );
            back.push(tool(
                name,
                "close",
                label,
                board,
                cx,
                move |board, window, cx| {
                    remove_member(board, &one, window, cx);
                },
            ));
        }
        let icon = if is_service { "smart_toy" } else { "person" };
        line(Some(front(icon, cx)), name, under, back, cx).into_any_element()
    });
    let rows: Vec<_> = rows.collect();
    let label = "admin.drive.teamDrives.addMember";
    let add = also("add-member", label, cx, |board, window, cx| {
        add_member(board, window, cx)
    });
    let part = block(
        cx.text("admin.drive.teamDrives.members"),
        None,
        vec![add],
        cx,
    );
    if rows.is_empty() {
        let none = words(cx.text("admin.drive.teamDrives.noMembers"));
        return part.child(none).into_any_element();
    }
    part.child(lines(rows, cx)).into_any_element()
}
fn draw_storage(storage: &Storage, cx: &mut Context<Board<One>>) -> AnyElement {
    let used = SharedString::from(size(storage.used_bytes));
    let used = match storage.limit_bytes {
        Some(limit) => {
            let given = [
                ("used", used.to_string().into()),
                ("limit", size(limit).to_string().into()),
            ];
            cx.text_with("admin.drive.teamDrives.storageOfLimit", &given)
        }
        None => with("admin.drive.teamDrives.storageUnlimited", "used", used, cx),
    };
    let of = |now: i64, most: i64| SharedString::from(format!("{now} / {most}"));
    let rows = vec![
        (cx.text("admin.drive.teamDrives.storageUsed"), used),
        (
            cx.text("admin.drive.teamDrives.itemsLimit"),
            of(storage.item_count, storage.max_items),
        ),
        (
            cx.text("admin.drive.teamDrives.depthLimit"),
            of(storage.current_max_depth, storage.max_depth),
        ),
        (
            cx.text("admin.drive.teamDrives.membersLimit"),
            of(storage.member_count, storage.max_members),
        ),
    ];
    let label = "admin.drive.teamDrives.quotaInput";
    let edit = also("limit", label, cx, |board, window, cx| {
        change_limit(board, window, cx)
    });
    let mut part = block(
        cx.text("admin.drive.teamDrives.storageAndLimits"),
        None,
        vec![edit],
        cx,
    );
    if ["warning", "critical", "exceeded"].contains(&storage.status.as_str()) {
        let words = cx.text(&format!(
            "admin.drive.teamDrives.quotaAlert.{}",
            storage.status
        ));
        let tone = if storage.status == "warning" {
            Tone::Look
        } else {
            Tone::Bad
        };
        part = part.child(note("cloud_alert", words, tone, cx));
    }
    part.child(facts(rows, cx)).into_any_element()
}
fn draw_rules(board: &Board<One>, drive: &Drive, cx: &mut Context<Board<One>>) -> AnyElement {
    let rows = RULES.map(|key| {
        let (on, lock) = rule_of(drive, key);
        let state = if on { "admin.on" } else { "admin.off" };
        let mut under = vec![cx.text(state)];
        if let Some(lock) = lock {
            let people = &Known::of(cx).people;
            let by = people.get(&lock.by).map_or(&lock.by, |person| &person.name);
            let given = [
                ("name", by.clone().into()),
                ("reason", lock.reason.clone().into()),
            ];
            under.push(cx.text_with("admin.drive.adminFiles.lockedBy", &given));
        }
        let id = format!("rule {key}");
        let edit = tool(
            id,
            "edit",
            "admin.change",
            board,
            cx,
            move |board, window, cx| {
                change_rule(board, key, window, cx);
            },
        );
        let name = cx.text(&format!("admin.drive.teamDrives.{key}"));
        let icon = lock.map(|_| front("lock", cx));
        line(icon, name, under, vec![edit], cx).into_any_element()
    });
    let title = cx.text("admin.drive.teamDrives.driveSettings");
    block(title, None, vec![], cx)
        .child(lines(rows.into(), cx))
        .into_any_element()
}
fn draw_governance(
    now: &Governance,
    labels: &[Choice],
    cx: &mut Context<Board<One>>,
) -> AnyElement {
    let text = |id: &str, cx: &App| cx.text(&format!("admin.drive.teamDrives.governance.{id}"));
    let owner = now.owner_department_id.as_ref();
    let owner = owner.map_or_else(|| text("ownerDeptNone", cx), |id| Known::department(id, cx));
    let mut audience = text(&format!("audience.{}", now.default_audience), cx).to_string();
    if now.default_audience == "departments" {
        let names = now.default_department_ids.iter();
        let names: Vec<_> = names.map(|id| Known::department(id, cx)).collect();
        audience = names.join(", ");
    }
    if now.default_audience != "none" {
        let role = role_name(&now.default_audience_role, cx);
        audience = format!("{audience} \u{b7} {role}");
    }
    let (access, publish) = (&now.access_approval, &now.publish_approval);
    let source = text(&format!("approverSource.{}", access.approver_source), cx);
    let quorum = |id: &str, count: i64, cx: &App| {
        counted(
            &format!("admin.drive.teamDrives.governance.{id}"),
            count.max(0) as usize,
            cx,
        )
    };
    let mut rows = vec![
        (text("ownerDepartment", cx), owner),
        (text("defaultAudience", cx), audience.into()),
        (text("approverSource", cx), source),
        (
            text("accessHeading", cx),
            quorum("accessQuorumHint", access.required_approvals, cx),
        ),
    ];
    let publishing = if publish.enabled {
        quorum("publishQuorumHint", publish.required_approvals, cx)
    } else {
        cx.text("admin.off")
    };
    rows.push((text("publishHeading", cx), publishing));
    if publish.enabled {
        let label = publish.default_label_id.as_ref();
        let label = label.and_then(|id| labels.iter().find(|label| label.value == *id));
        let label = label.map(|label| label.name.clone());
        let label = label.unwrap_or_else(|| text("defaultLabelNone", cx));
        rows.push((text("defaultLabel", cx), label));
    }
    let edit = also("governance", "admin.change", cx, |board, window, cx| {
        change_governance(board, window, cx);
    });
    block(text("title", cx), None, vec![edit], cx)
        .child(facts(rows, cx))
        .into_any_element()
}
