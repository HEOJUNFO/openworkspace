//! Where someone stands in the organization, and what changes for them when they stand somewhere else.

use super::person::Person;
use crate::{common::*, settings::plain};
use ows_api::{
    admin::{SettingMember, SettingMemberInput, SettingMemberOutput, setting_member::Assignment},
    authorization::{
        ReviewByPerson, ReviewByPersonInput, ReviewByPersonOutput as Roles,
        review_by_person::Assignment as Place,
    },
    organization::{
        MemberDepartmentsSet, MemberDepartmentsSetInput, MemberProfileUpdate,
        MemberProfileUpdateInput, member_list::Member,
    },
};
use std::collections::{BTreeMap, BTreeSet};

/// Where someone stands in the organization: their manager and their departments.
pub fn draw_place(person: &Member, cx: &mut Context<Board<Person>>) -> AnyElement {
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
            let user = person.user_id.clone();
            let work = move |api: &Api, given: &Given| preview(api, &user, given);
            let label = "admin.organization.groups.transfer";
            form.check("transfer", label, work, changes);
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
            let (primary, others) = place_of(given);
            api.call::<MemberDepartmentsSet>(&MemberDepartmentsSetInput {
                user_id: user.clone(),
                primary_department_id: primary,
                secondary_department_ids: Some(others),
            })?;
        }
        Ok(())
    });
}

/// The department someone belongs to, and those they help besides.
fn place_of(given: &Given) -> (Option<String>, Vec<String>) {
    let primary = given.some("primary");
    let mut others = given.many("others");
    others.retain(|id| Some(id) != primary.as_ref());
    (primary, others)
}

/// What holds for them today and what would hold in the new place: their groups and settings, and their role in each
/// thing they reach.
struct Preview {
    settings: SettingMemberOutput,
    before: Roles,
    after: Roles,
}
fn preview(api: &Api, user: &str, given: &Given) -> Answer<Preview> {
    let (primary, others) = place_of(given);
    let settings = api.call::<SettingMember>(&SettingMemberInput {
        user_id: user.to_owned(),
        assignment: Some(Assignment {
            primary_department_id: primary.clone(),
            secondary_department_ids: others.clone(),
        }),
    })?;
    let roles = |assignment| {
        api.call::<ReviewByPerson>(&ReviewByPersonInput {
            user_id: user.to_owned(),
            assignment,
            ..Default::default()
        })
    };
    Ok(Preview {
        settings,
        before: roles(None)?,
        after: roles(Some(Place {
            primary_department_id: primary,
            secondary_department_ids: others,
        }))?,
    })
}
/// What would change, a line for each.
fn changes(preview: Preview, cx: &App) -> SharedString {
    let settings = &preview.settings;
    let name = |id: &String| settings.names[id].as_str().unwrap_or(id).to_owned();
    let (now, next) = (
        settings.groups.iter().collect::<BTreeSet<_>>(),
        settings.next_groups.iter().flatten().collect(),
    );
    let gone = now.difference(&next);
    let gone = gone.map(|id| format!("\u{2212} {}", name(id)));
    let come = next.difference(&now).map(|id| format!("+ {}", name(id)));
    let groups: Vec<_> = gone.chain(come).collect();

    let policies = settings.settings.iter().filter_map(|setting| {
        let (now, next) = (&setting["effective"], setting.get("next")?);
        let same = now["value"] == next["value"] && now["locked"] == next["locked"];
        let key = setting["key"].as_str().unwrap_or_default();
        let (name, now) = plain(key, &now["value"], cx);
        let (_, next) = plain(key, &next["value"], cx);
        (!same).then(|| format!("{name} \u{b7} {now} \u{2192} {next}"))
    });
    let policies: Vec<_> = policies.collect();

    let whole = |roles: &Roles| roles.entries.len() as i64 >= roles.total_resources;
    let partial = !whole(&preview.before) || !whole(&preview.after);
    let roles = |roles: &Roles| -> BTreeMap<String, String> {
        let entries = roles.entries.iter().map(|entry| {
            let known = entry.name.clone();
            let name = known.unwrap_or_else(|| entry.resource.id.clone());
            (
                format!("{} \u{b7} {name}", entry.resource.r#type),
                entry.role.clone(),
            )
        });
        entries.collect()
    };
    let (now, next) = (roles(&preview.before), roles(&preview.after));
    let all: BTreeSet<_> = now.keys().chain(next.keys()).collect();
    let role = |of: &BTreeMap<String, String>, id: &str| {
        of.get(id).cloned().unwrap_or_else(|| "\u{2014}".into())
    };
    let resources = all
        .into_iter()
        .filter(|id| !partial && now.get(*id) != next.get(*id));
    let resources = resources.map(|id| {
        format!(
            "{id} \u{b7} {} \u{2192} {}",
            role(&now, id),
            role(&next, id)
        )
    });
    let resources: Vec<_> = resources.collect();

    let counts = [
        ("groups", groups.len().into()),
        ("settings", policies.len().into()),
        ("resources", resources.len().into()),
    ];
    let summary = if partial {
        "admin.organization.groups.transferShort"
    } else {
        "admin.organization.groups.transferSummary"
    };
    let mut said = vec![cx.text_with(summary, &counts).to_string()];
    said.extend(groups);
    said.extend(policies);
    said.extend(resources);
    if partial {
        said.push(
            cx.text("admin.organization.groups.transferPartial")
                .to_string(),
        );
    }
    said.push(
        cx.text("admin.organization.groups.transferNote")
            .to_string(),
    );
    said.join("\n").into()
}
