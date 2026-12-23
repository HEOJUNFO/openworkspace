//! Security, Access review: what one person reaches, what a group, a role or a department gives, and who reaches one
//! resource, each with the reason; and the settings that hold for a person.

use crate::{common::*, known::path_words, settings::member_policies};
use ows_api::{
    admin::{RoleList, RoleListInput},
    authorization::{
        ReviewByPerson, ReviewByPersonInput, ReviewByPersonOutput, ReviewBySubject,
        ReviewBySubjectInput, ReviewBySubjectOutput, ReviewExport, ReviewExportInput,
        ReviewResource, ReviewResourceInput,
        review_by_person::{AdminRole, Entry, Resource, Source},
        review_by_subject::Grant,
        review_resource::{PeopleItem, Publication, Review},
    },
    organization::{RoleList as OrganizationRoleList, RoleListInput as OrganizationRoleListInput},
};

/// The kinds of resources there are a name for. Any other is written as the workspace names it.
const RESOURCES: [&str; 17] = [
    "drive.file",
    "sites.site",
    "todos.list",
    "todos.item",
    "chat.conversation",
    "calendar.calendar",
    "calendar.event",
    "calendar.freebusy",
    "office.part",
    "approvals.template",
    "approvals.request",
    "projects.project",
    "forms.form",
    "forms.response",
    "recording.recording",
    "transcription.transcript",
    "minutes.summary",
];
const PAGE: &str = "organization.accessReview";

pub struct Access {
    /// How many resources of a person are read; more are asked for.
    limit: i64,
    policies: Option<(String, gpui::AnyView)>,
}
pub enum Found {
    Nothing,
    Person(Box<ReviewByPersonOutput>),
    Subject(Box<ReviewBySubjectOutput>),
    Resource(Vec<Review>),
}

impl Made for Access {
    fn new(_: &mut Window, _: &mut Context<Board<Self>>) -> Self {
        Self {
            limit: 100,
            policies: None,
        }
    }
}

fn to<const N: usize>(path: [&str; N], window: &mut Window, cx: &mut App) {
    let mut route = Route::of(["admin", "p", PAGE]);
    route.path.extend(path.into_iter().map(str::to_owned));
    open(route, window, cx);
}
fn kind_name(kind: &str, cx: &App) -> SharedString {
    if RESOURCES.contains(&kind) {
        cx.text(&format!("admin.organization.accessReview.type.{kind}"))
    } else {
        kind.to_owned().into()
    }
}
fn role_name(role: &str, cx: &App) -> SharedString {
    cx.text(&format!("admin.workspace.share.role.{role}"))
}
/// The subject of an address: groups are named by their kind alone, as the page names them.
fn subject_kind(at: &Route) -> &str {
    match at.part(0) {
        Some("role") => "organization.role",
        Some("department") => "department",
        Some("administrators") => concat!("admin.", "role"),
        _ => "group",
    }
}

fn ask_person(board: &mut Board<Access>, window: &mut Window, cx: &mut Context<Board<Access>>) {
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
fn ask_subject(board: &mut Board<Access>, window: &mut Window, cx: &mut Context<Board<Access>>) {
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
fn ask_resource(board: &mut Board<Access>, window: &mut Window, cx: &mut Context<Board<Access>>) {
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

fn save(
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

impl Sheet for Access {
    type Read = Found;
    const FOLLOWS: &'static [&'static str] = &["authorization.", "organization."];

    fn read(&self, at: &Route, _: &App) -> Reading<Found> {
        let limit = Some(self.limit);
        let kind = at.part(0).unwrap_or_default().to_owned();
        let subject_kind = subject_kind(at).to_owned();
        let Some(id) = at.part(1).map(str::to_owned) else {
            return reading(|_| Ok(Found::Nothing));
        };
        let resource = at.part(2).map(str::to_owned);
        reading(move |api| {
            Ok(match kind.as_str() {
                "policies" => Found::Nothing,
                "person" => Found::Person(Box::new(api.call::<ReviewByPerson>(
                    &ReviewByPersonInput {
                        user_id: id,
                        limit,
                        ..Default::default()
                    },
                )?)),
                "resource" => {
                    let input = ReviewResourceInput {
                        r#type: id,
                        id: resource.unwrap_or_default(),
                    };
                    Found::Resource(api.call::<ReviewResource>(&input)?)
                }
                _ => Found::Subject(Box::new(api.call::<ReviewBySubject>(
                    &ReviewBySubjectInput {
                        subject_kind,
                        subject_id: id,
                        ..Default::default()
                    },
                )?)),
            })
        })
    }
    fn title(&self, _: Option<&Found>, cx: &App) -> SharedString {
        cx.text("admin.page.organization.accessReview")
    }
    fn lead(&self, cx: &App) -> Option<SharedString> {
        Some(cx.text("admin.organization.accessReview.lead"))
    }
    fn width(&self) -> f32 {
        1080.
    }
    fn tabs(&self, _: &Found) -> Vec<(&'static str, &'static str)> {
        vec![
            ("person", "admin.organization.accessReview.tabPerson"),
            ("subject", "admin.organization.accessReview.tabSubject"),
            ("resource", "admin.organization.accessReview.byResource"),
            ("policies", "admin.organization.groups.policies"),
        ]
    }
    /// The address names the kind of subject, and all kinds share a tab.
    fn tab_of<'a>(&self, at: &'a Route) -> &'a str {
        match at.part(0) {
            Some(tab @ ("resource" | "policies")) => tab,
            None | Some("person") => "person",
            _ => "subject",
        }
    }
    fn actions(_: &Board<Self>, read: &Found, cx: &mut Context<Board<Self>>) -> Parts {
        if !matches!(read, Found::Person(_) | Found::Subject(_)) {
            return vec![];
        }
        [
            (
                "save-csv",
                "csv",
                "admin.organization.accessReview.exportCsv",
            ),
            (
                "save-json",
                "json",
                "admin.organization.accessReview.exportJson",
            ),
        ]
        .map(|(id, format, name)| {
            press(id, name, cx)
                .on_click(cx.listener(move |board, _, window, cx| save(board, format, window, cx)))
                .into_any_element()
        })
        .into()
    }
    fn went(board: &mut Board<Self>, window: &mut Window, cx: &mut Context<Board<Self>>) {
        board.sheet.limit = 100;
        let id = board
            .at
            .part(1)
            .filter(|_| board.at.part(0) == Some("policies"));
        board.sheet.policies = id.map(str::to_owned).map(|id| {
            let list = member_policies(&id, window, cx);
            (id, list.into())
        });
    }
    fn draw(
        board: &Board<Self>,
        read: &Found,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let tab = board.tab();
        let choose = match tab {
            "resource" => press_first("choose", "admin.access.chooseResource", cx)
                .on_click(cx.listener(|board, _, window, cx| ask_resource(board, window, cx))),
            "subject" => press_first("choose", "admin.access.chooseSubject", cx)
                .on_click(cx.listener(|board, _, window, cx| ask_subject(board, window, cx))),
            _ => press_first("choose", "admin.access.choosePerson", cx)
                .on_click(cx.listener(|board, _, window, cx| ask_person(board, window, cx))),
        };
        if let ("policies", Some((id, list))) = (tab, &board.sheet.policies) {
            let head = row()
                .flex_none()
                .px(px(16.))
                .pt(px(12.))
                .gap(px(12.))
                .child(div().flex_1().child(Known::person(id, cx)))
                .child(choose);
            return Body::Whole(
                column()
                    .size_full()
                    .child(head)
                    .child(div().flex_1().min_h_0().child(list.clone()))
                    .into_any_element(),
            );
        }
        let mut parts: Parts = vec![row().child(choose).into_any_element()];
        match read {
            Found::Nothing => parts.push(
                quiet(cx.text("admin.organization.accessReview.explicit"), cx).into_any_element(),
            ),
            Found::Person(found) => draw_person(found, &mut parts, cx),
            Found::Subject(found) => draw_subject(found, &mut parts, cx),
            Found::Resource(found) => draw_resource(&board.at, found, &mut parts, cx),
        }
        Body::Parts(parts)
    }
}

fn draw_person(found: &ReviewByPersonOutput, parts: &mut Parts, cx: &mut Context<Board<Access>>) {
    let person = &found.person;
    let id = person.user_id.clone();
    let path = person.primary_department_path.as_deref().map(path_words);
    let under: Vec<_> = person.email.clone().into_iter().chain(path).collect();
    let under = under.join(" \u{b7} ");
    let picture = Known::of(cx)
        .people
        .get(&id)
        .and_then(|known| known.picture.clone());
    let role = cx.text(&format!(
        "admin.organization.role.{}",
        person.workspace_role
    ));
    let links = found.publications.iter().flatten().count();
    let policies = press("policies", "admin.organization.groups.policies", cx)
        .small()
        .on_click(move |_, window, cx| to(["policies", &id], window, cx));
    parts.push(
        block(
            person.name.clone(),
            None,
            vec![policies.into_any_element()],
            cx,
        )
        .child(
            row()
                .gap(px(10.))
                .child(div().flex_1().child(who(
                    &person.user_id,
                    &person.name,
                    picture.as_ref(),
                    Some(&under),
                    cx,
                )))
                .child(state(role, Tone::Plain, cx)),
        )
        .child(figures(vec![
            figure(
                cx.text("admin.access.resources"),
                found.total_resources.to_string(),
                None,
                cx,
            )
            .into_any_element(),
            figure(
                cx.text("admin.organization.accessReview.adminRolesHeading"),
                found.admin_roles.len().to_string(),
                None,
                cx,
            )
            .into_any_element(),
            figure(
                cx.text("admin.organization.accessReview.links"),
                links.to_string(),
                None,
                cx,
            )
            .into_any_element(),
        ]))
        .into_any_element(),
    );
    let rows = found
        .entries
        .iter()
        .map(|entry| entry_row(entry, cx))
        .collect();
    let more = (found.entries.len() < found.total_resources as usize).then(|| {
        let words = cx.text_with(
            "admin.organization.accessReview.more",
            &[
                ("count", found.entries.len().into()),
                ("total", found.total_resources.into()),
            ],
        );
        Button::new("more")
            .outline()
            .label(words)
            .on_click(cx.listener(|board, _, _, cx| {
                board.sheet.limit += 100;
                board.again(cx);
            }))
            .named("more-resources")
    });
    let none = found.entries.is_empty();
    parts.push(
        block(
            cx.text("admin.organization.accessReview.resourcesHeading"),
            None,
            vec![],
            cx,
        )
        .children((!none).then(|| {
            table(
                titles("admin.organization.accessReview.resource", cx),
                rows,
                cx,
            )
        }))
        .children(none.then(|| quiet(cx.text("admin.organization.accessReview.noResources"), cx)))
        .children(more.map(|more| row().child(more)))
        .into_any_element(),
    );
    parts.push(draw_links(found.publications.iter().flatten(), cx));
    if !found.admin_roles.is_empty() {
        parts.push(draw_roles(&found.admin_roles, cx));
    }
}

fn titles(first: &str, cx: &App) -> Vec<(SharedString, Option<f32>)> {
    vec![
        (cx.text(first), Some(290.)),
        (
            cx.text("admin.organization.accessReview.finalRole"),
            Some(250.),
        ),
        (cx.text("admin.organization.accessReview.explanation"), None),
    ]
}

/// A resource by its name, that leads to who else reaches it.
fn resource_cell(resource: &Resource, name: Option<&String>, cx: &App) -> AnyElement {
    let kind = kind_name(&resource.r#type, cx);
    let title = match &resource.part {
        Some(part) if part.name.is_empty() => {
            Some(cx.text("admin.organization.accessReview.unnamedPart"))
        }
        Some(part) => Some(part.name.clone().into()),
        // Where a resource has no name of its own, the server repeats its id.
        None => name
            .filter(|name| !name.is_empty() && **name != resource.id)
            .map(SharedString::from),
    };
    let (kind_id, id) = (resource.r#type.clone(), resource.id.clone());
    let under = if title.is_some() {
        kind.clone()
    } else {
        id.clone().into()
    };
    let title = title.unwrap_or(kind);
    div()
        .id(SharedString::from(format!("{kind_id} {id}")))
        .relative()
        .cursor_pointer()
        .hover(|cell| cell.text_color(cx.paint().primary))
        .child(two(title.clone(), under, cx))
        .on_click(move |_, window, cx| to(["resource", &kind_id, &id], window, cx))
        .named(format!("resource {title}"))
        .into_any_element()
}

fn entry_row(entry: &Entry, cx: &App) -> Parts {
    let sources = entry.sources.iter().map(|source| source_words(source, cx));
    vec![
        resource_cell(&entry.resource, entry.name.as_ref(), cx),
        decision(
            Decided {
                owner: entry.owner == Some(true),
                protected: entry.protected == Some(true),
                busy: entry.read_scope.as_deref() == Some("availability"),
                role: Some(&entry.role),
                actions: serde_json::to_value(&entry.actions).unwrap_or_default(),
                names: entry.limit_names.clone().unwrap_or_default(),
            },
            cx,
        ),
        column()
            .gap(px(4.))
            .children(sources.map(|source| div().child(source)))
            .into_any_element(),
    ]
}

/// What someone may do with something in the end.
struct Decided<'a> {
    owner: bool,
    protected: bool,
    busy: bool,
    role: Option<&'a String>,
    actions: Value,
    names: std::collections::BTreeMap<String, String>,
}
/// The role in a word, what is allowed, and what is held back and by what.
fn decision(decided: Decided<'_>, cx: &App) -> AnyElement {
    let label = if decided.busy {
        Some(cx.text("admin.organization.accessReview.freeBusy"))
    } else if decided.owner {
        Some(cx.text("admin.organization.accessReview.owner"))
    } else {
        decided.role.map(|role| role_name(role, cx))
    };
    let mut allowed: Vec<String> = vec![];
    let mut held: Vec<String> = vec![];
    for (action, answer) in decided.actions.as_object().into_iter().flatten() {
        if answer.is_null() {
            continue;
        }
        let name = if decided.busy && action == "read" {
            cx.text("admin.organization.accessReview.viewBusy")
        } else {
            cx.text(&format!("admin.organization.accessReview.action.{action}"))
        };
        if answer["allowed"] == true {
            allowed.push(name.into());
            continue;
        }
        let limit = &answer["limitedBy"];
        let mut words = name.to_string();
        if let Some(kind) = limit["kind"].as_str() {
            let kind = cx.text(&format!("admin.organization.accessReview.limit.{kind}"));
            words = format!("{words} ({kind}");
            if let Some(role) = limit["needs"].as_str() {
                words = format!("{words}: {}", role_name(role, cx));
            }
            if let Some(name) = limit["where"].as_str().and_then(|at| decided.names.get(at)) {
                words = format!("{words}, {name}");
            }
            words += ")";
        }
        held.push(words);
    }
    let list = |icon: &str, names: Vec<String>| {
        (!names.is_empty()).then(|| {
            row()
                .items_start()
                .gap(px(4.))
                .child(symbol(icon).size(px(14.)).mt(px(3.)))
                .child(
                    quiet(names.join(", "), cx)
                        .flex_1()
                        .min_w_0()
                        .text_size(px(12.)),
                )
        })
    };
    let protected = decided
        .protected
        .then(|| quiet(cx.text("admin.organization.accessReview.protected"), cx));
    column()
        .gap(px(4.))
        .children(label.map(|label| row().child(state(label, Tone::Plain, cx))))
        .children(protected)
        .children(list("check", allowed))
        .children(list("lock", held))
        .into_any_element()
}

fn source_words(source: &Source, cx: &App) -> SharedString {
    let label = if source.inherited_from.is_some() && source.via == "direct" {
        cx.text("admin.organization.accessReview.individual")
    } else {
        cx.text(&format!(
            "admin.organization.accessReview.via.{}",
            source.via
        ))
    };
    let mut words = vec![label.to_string()];
    if !matches!(source.via.as_str(), "direct" | "members") && !source.chain.is_empty() {
        words.push(source.chain.join(" \u{2192} "));
    }
    if source.via != "owner" {
        words.push(role_name(&source.role, cx).into());
    }
    if let Some(path) = &source.path {
        let from = cx.text("admin.organization.accessReview.inherited");
        words.push(format!("{from} {}", path.join(" \u{2192} ")));
    }
    words.extend(source.rule_expression.clone());
    words.join(" \u{b7} ").into()
}

fn draw_links<'a>(links: impl Iterator<Item = &'a Publication>, cx: &App) -> AnyElement {
    let rows: Parts = links
        .map(|link| {
            let what = cx.text(&format!(
                "admin.organization.accessReview.link.{}",
                link.action
            ));
            line(
                Some(front("public", cx)),
                link.name.clone(),
                [what],
                vec![],
                cx,
            )
            .into_any_element()
        })
        .collect();
    let hint = if rows.is_empty() {
        "admin.organization.accessReview.noLinks"
    } else {
        "admin.organization.accessReview.linkHint"
    };
    let title = cx.text("admin.organization.accessReview.links");
    block(title, Some(cx.text(hint)), vec![], cx)
        .child(lines(rows, cx))
        .into_any_element()
}

fn draw_roles(roles: &[AdminRole], cx: &App) -> AnyElement {
    let rows = roles.iter().map(|role| {
        let scopes = role.scopes.iter();
        let scopes: Vec<_> = scopes
            .map(|scope| Known::department(&scope.department_id, cx).to_string())
            .collect();
        let scope = if role.scope_kind == "organization" {
            cx.text("admin.organization.adminroles.entireOrg")
        } else {
            scopes.join(", ").into()
        };
        vec![
            words(role.role_name.clone()),
            words(scope),
            words(role.explanation.clone()),
        ]
    });
    let rows = rows.collect();
    let titles = vec![
        (
            cx.text("admin.organization.accessReview.colAdminRole"),
            Some(220.),
        ),
        (cx.text("admin.organization.accessReview.scope"), Some(240.)),
        (cx.text("admin.organization.accessReview.explanation"), None),
    ];
    let title = cx.text("admin.organization.accessReview.adminRolesHeading");
    block(title, None, vec![], cx)
        .child(table(titles, rows, cx))
        .into_any_element()
}

fn grant_row(grant: &Grant, cx: &App) -> Parts {
    let others = grant.app_roles.iter().filter(|role| **role != grant.role);
    let mut roles = vec![role_name(&grant.role, cx).to_string()];
    roles.extend(others.cloned());
    vec![
        resource_cell(&grant.resource, None, cx),
        words(roles.join(", ")),
    ]
}
fn draw_subject(found: &ReviewBySubjectOutput, parts: &mut Parts, cx: &mut Context<Board<Access>>) {
    let subject = &found.subject;
    let grants = found.total_grants as usize;
    let people = found.total_people as usize;
    let counts = format!(
        "{} \u{b7} {}",
        counted("admin.organization.accessReview.grantCount", grants, cx),
        counted("admin.organization.accessReview.peopleCount", people, cx)
    );
    parts.push(
        block(subject.name.clone(), Some(counts.into()), vec![], cx)
            .children(subject.detail.clone().map(|detail| quiet(detail, cx)))
            .into_any_element(),
    );
    let rows: Vec<_> = found
        .grants
        .iter()
        .map(|grant| grant_row(grant, cx))
        .collect();
    let titles = vec![
        (cx.text("admin.organization.accessReview.resource"), None),
        (
            cx.text("admin.organization.accessReview.colRole"),
            Some(320.),
        ),
    ];
    let none = rows.is_empty();
    parts.push(
        block(
            cx.text("admin.organization.accessReview.grantsHeading"),
            None,
            vec![],
            cx,
        )
        .children((!none).then(|| table(titles, rows, cx)))
        .children(none.then(|| quiet(cx.text("admin.organization.accessReview.noGrants"), cx)))
        .into_any_element(),
    );
    let known = Known::of(cx).people.clone();
    let rows: Vec<Parts> = found
        .people
        .iter()
        .map(|person| {
            let picture = known
                .get(&person.user_id)
                .and_then(|known| known.picture.as_ref());
            let path = person.department_path.as_deref().map(path_words);
            vec![
                who(
                    &person.user_id,
                    &person.name,
                    picture,
                    person.email.as_ref(),
                    cx,
                ),
                words(path.unwrap_or_default()),
                words(person.explanation.clone()),
            ]
        })
        .collect();
    let titles = vec![
        (cx.text("admin.organization.name"), Some(280.)),
        (
            cx.text("admin.organization.orgRoles.department"),
            Some(200.),
        ),
        (cx.text("admin.organization.accessReview.explanation"), None),
    ];
    let none = rows.is_empty();
    parts.push(
        block(
            cx.text("admin.organization.accessReview.peopleHeading"),
            None,
            vec![],
            cx,
        )
        .children((!none).then(|| table(titles, rows, cx)))
        .children(none.then(|| quiet(cx.text("admin.organization.accessReview.noPeople"), cx)))
        .into_any_element(),
    );
}

fn review_words(review: &Review, cx: &App) -> SharedString {
    let name = review
        .name
        .clone()
        .or_else(|| review.id.clone())
        .unwrap_or_default();
    let kind = review.kind.as_deref().unwrap_or_default();
    let named = |id: &str| format!("{} \u{b7} {name}", cx.text(id));
    let label = match kind {
        "owner" => cx.text("admin.organization.accessReview.owner").into(),
        "creator" | "members" | "organization" | "membership" | "participant" | "assignment"
        | "approver" | "respondent" => cx
            .text(&format!("admin.organization.accessReview.via.{kind}"))
            .to_string(),
        "parent" => named("admin.organization.accessReview.via.parent"),
        "container" => named("admin.organization.accessReview.via.container"),
        "group" => named("admin.organization.accessReview.via.group"),
        "user" if review.inherited_from.is_some() => {
            named("admin.organization.accessReview.individual")
        }
        "user" => named("admin.organization.accessReview.via.direct"),
        _ => name,
    };
    let mut words = vec![label];
    if let Some(role) = review.role.as_ref().filter(|_| kind != "owner") {
        words.push(role_name(role, cx).into());
    }
    if let Some(from) = &review.inherited_from {
        let path = review.path.as_ref().map(|path| path.join(" \u{2192} "));
        let inherited = cx.text("admin.organization.accessReview.inherited");
        words.push(format!(
            "{inherited} {}",
            path.unwrap_or_else(|| from.name.clone())
        ));
    }
    words.join(" \u{b7} ").into()
}

fn draw_resource(at: &Route, found: &[Review], parts: &mut Parts, cx: &mut Context<Board<Access>>) {
    let kind = kind_name(at.part(1).unwrap_or_default(), cx);
    let name = found.iter().find_map(|review| review.resource_name.clone());
    let id = at.part(2).unwrap_or_default().to_owned();
    let title = name.map_or(kind.clone(), SharedString::from);
    parts.push(
        block(
            title,
            Some(format!("{kind} \u{b7} {id}").into()),
            vec![],
            cx,
        )
        .into_any_element(),
    );
    let grants = || found.iter().filter(|review| review.publication.is_none());
    let mut people: Vec<(&PeopleItem, Vec<&Review>)> = vec![];
    for review in grants() {
        for person in review.people.iter().flatten() {
            match people
                .iter_mut()
                .find(|(known, _)| known.user_id == person.user_id)
            {
                Some((_, sources)) => sources.push(review),
                None => people.push((person, vec![review])),
            }
        }
    }
    people.sort_by(|(a, _), (b, _)| a.name.cmp(&b.name));
    let known = Known::of(cx).people.clone();
    let rows: Vec<Parts> = people
        .into_iter()
        .map(|(person, sources)| {
            let id = person.user_id.clone().unwrap_or_default();
            let name = person.name.clone().unwrap_or_else(|| id.clone());
            let picture = known.get(&id).and_then(|known| known.picture.as_ref());
            let shown = who(&id, &name, picture, None, cx);
            let sources = sources.into_iter().map(|review| review_words(review, cx));
            vec![
                div()
                    .id(SharedString::from(format!("person {id}")))
                    .cursor_pointer()
                    .child(shown)
                    .on_click(move |_, window, cx| to(["person", &id], window, cx))
                    .into_any_element(),
                decision(
                    Decided {
                        owner: person.owner == Some(true),
                        protected: person.protected == Some(true),
                        busy: person.read_scope.as_deref() == Some("availability"),
                        role: person.role.as_ref(),
                        actions: serde_json::to_value(&person.actions).unwrap_or_default(),
                        names: person.limit_names.clone().unwrap_or_default(),
                    },
                    cx,
                ),
                column()
                    .gap(px(4.))
                    .children(sources.map(|source| div().child(source)))
                    .into_any_element(),
            ]
        })
        .collect();
    let none = rows.is_empty();
    parts.push(
        block(cx.text("admin.access.who"), None, vec![], cx)
            .children((!none).then(|| {
                table(
                    titles("admin.organization.accessReview.selectPerson", cx),
                    rows,
                    cx,
                )
            }))
            .children(none.then(|| quiet(cx.text("admin.organization.accessReview.noPeople"), cx)))
            .into_any_element(),
    );
    parts.push(draw_links(
        found
            .iter()
            .filter_map(|review| review.publication.as_ref()),
        cx,
    ));
}
