//! What is looked at in the access review: a person, a group or role, or one thing.

use super::*;

pub(super) fn kind_name(kind: &str, cx: &App) -> SharedString {
    if RESOURCES.contains(&kind) {
        cx.text(&format!("admin.organization.accessReview.type.{kind}"))
    } else {
        kind.to_owned().into()
    }
}
/// The subject of an address: groups are named by their kind alone, as the page names them.
pub(super) fn subject_kind(at: &Route) -> &str {
    match at.part(0) {
        Some("role") => "organization.role",
        Some("department") => "department",
        Some("administrators") => concat!("admin.", "role"),
        _ => "group",
    }
}
pub(super) fn ask_person(
    board: &mut Board<Access>,
    window: &mut Window,
    cx: &mut Context<Board<Access>>,
) {
    let people = Known::of(cx).people.values();
    let mut people: Vec<_> = people
        .filter(|person| person.state == "active")
        .map(|person| Choice::from((person.user_id.clone(), person.name.clone())))
        .collect();
    people.sort_by(|a, b| a.name.cmp(&b.name));
    let policies = board.tab() == "policies";
    let form = Form::new(window, cx, |form| {
        form.pick(
            "person",
            "admin.organization.accessReview.selectPerson",
            "",
            people,
        )
        .needed();
    });
    let ask = asking(
        "admin.organization.accessReview.choosePerson",
        "admin.organization.accessReview.inspect",
        cx,
    );
    let work = |_: &Api, given: &Given| Ok(given.text("person"));
    board.ask_then(ask, form, window, cx, work, move |_, id, window, cx| {
        let tab = if policies { "policies" } else { "person" };
        window.defer(cx, move |window, cx| to([tab, &id], window, cx));
    });
}
pub(super) fn ask_subject(
    board: &mut Board<Access>,
    window: &mut Window,
    cx: &mut Context<Board<Access>>,
) {
    let groups = Known::of(cx).groups.clone();
    let departments = Known::of(cx).departments.clone();
    // The roles are read when they are asked for.
    let work = |api: &Api| {
        let of_organization =
            api.call::<OrganizationRoleList>(&OrganizationRoleListInput::default());
        let of_administrators = api.call::<RoleList>(&RoleListInput::default());
        Ok((of_organization.ok(), of_administrators.ok()))
    };
    board.act_then(
        window,
        cx,
        work,
        move |board, (roles, administrators), window, cx| {
            let roles = roles.map(|answer| answer.roles).unwrap_or_default();
            let roles: Vec<_> = roles
                .into_iter()
                .map(|role| Choice::from((role.id, role.name)))
                .collect();
            let administrators = administrators
                .map(|answer| answer.roles)
                .unwrap_or_default();
            let administrators: Vec<_> = administrators
                .into_iter()
                .map(|role| Choice::from((role.id, role.name)))
                .collect();
            let kinds = [
                ("group", "admin.organization.accessReview.kind.group"),
                ("role", "admin.organization.accessReview.kind.orgRole"),
                (
                    "department",
                    "admin.organization.accessReview.kind.department",
                ),
                (
                    "administrators",
                    "admin.organization.accessReview.kind.adminRole",
                ),
            ];
            let form = Form::new(window, cx, |form| {
                let kinds = kinds.map(|(kind, name)| Choice::from((kind, form.app().text(name))));
                let label = "admin.organization.accessReview.selectSubject";
                form.one(
                    "kind",
                    "admin.organization.accessReview.subjectKind",
                    "group",
                    kinds.into(),
                )
                .pick("group", label, "", groups)
                .needed()
                .when("kind", &["group"])
                .pick("role", label, "", roles)
                .needed()
                .when("kind", &["role"])
                .pick("department", label, "", departments)
                .needed()
                .when("kind", &["department"])
                .pick("administrators", label, "", administrators)
                .needed()
                .when("kind", &["administrators"]);
            });
            let ask = asking(
                "admin.organization.accessReview.chooseSubject",
                "admin.organization.accessReview.inspect",
                cx,
            );
            let work = |_: &Api, given: &Given| {
                let kind = given.text("kind");
                Ok((given.text(&kind), kind))
            };
            board.ask_then(ask, form, window, cx, work, |_, (id, kind), window, cx| {
                window.defer(cx, move |window, cx| to([&kind, &id], window, cx));
            });
        },
    );
}
pub(super) fn ask_resource(
    board: &mut Board<Access>,
    window: &mut Window,
    cx: &mut Context<Board<Access>>,
) {
    let kinds: Vec<_> = RESOURCES
        .into_iter()
        .map(|kind| Choice::from((kind, kind_name(kind, cx))).with(kind))
        .collect();
    let form = Form::new(window, cx, |form| {
        form.pick(
            "type",
            "admin.organization.accessReview.colResourceType",
            "drive.file",
            kinds,
        )
        .needed()
        .line("id", "admin.organization.accessReview.colResourceId", "")
        .needed()
        .help("admin.access.resource.id");
    });
    let ask = asking(
        "admin.organization.accessReview.byResource",
        "admin.organization.accessReview.inspect",
        cx,
    );
    let work = |_: &Api, given: &Given| Ok((given.text("type"), given.text("id")));
    board.ask_then(ask, form, window, cx, work, |_, (kind, id), window, cx| {
        window.defer(cx, move |window, cx| {
            to(["resource", &kind, &id], window, cx)
        });
    });
}
pub(super) fn export(
    board: &mut Board<Access>,
    format: &'static str,
    window: &mut Window,
    cx: &mut Context<Board<Access>>,
) {
    let id = board.at.part(1).unwrap_or_default().to_owned();
    let person = board.tab() == "person";
    let input = ReviewExportInput {
        mode: if person { "by_person" } else { "by_subject" }.into(),
        format: format.into(),
        user_id: person.then(|| id.clone()),
        subject_kind: (!person).then(|| subject_kind(&board.at).to_owned()),
        subject_id: (!person).then_some(id),
        resource_type: None,
    };
    let work = move |api: &Api| api.call::<ReviewExport>(&input);
    board.act_then(window, cx, work, |_, table, window, cx| {
        files::keep(&table.filename, table.content.into_bytes(), window, cx);
    });
}
