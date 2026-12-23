//! Apps, Projects: who may start one.

use crate::common::*;
use ows_api::authorization::{
    ProjectPolicyGet, ProjectPolicyGetInput, ProjectPolicySet, ProjectPolicySetInput,
    project_policy_get::Policy,
};
use ows_ui::pick::Someone;

pub struct Projects {
    settings: Entity<Settings>,
}
impl Made for Projects {
    fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        Self {
            settings: Settings::of_module("projects", &[], window, cx),
        }
    }
}
fn change(
    board: &mut Board<Projects>,
    policy: &Policy,
    window: &mut Window,
    cx: &mut Context<Board<Projects>>,
) {
    let modes = vec![
        Choice::from(("everyone", cx.text("admin.goalPolicy.modeEveryone"))),
        Choice::from(("scoped", cx.text("admin.goalPolicy.modeScoped"))),
    ];
    let known = Known::of(cx);
    let (groups, departments) = (known.groups.clone(), known.departments.clone());
    let people = policy.user_ids.iter();
    let people = people
        .map(|id| Someone::person(id.clone(), person_name(id, cx)))
        .collect();
    let form = Form::new(window, cx, |form| {
        form.one("mode", "admin.goalPolicy.heading", &policy.mode, modes)
            .ticks(
                "groups",
                "admin.goalPolicy.groupsLabel",
                policy.group_ids.clone(),
                groups,
            )
            .when("mode", &["scoped"])
            .ticks(
                "departments",
                "admin.goalPolicy.departmentsLabel",
                policy.department_ids.clone(),
                departments,
            )
            .when("mode", &["scoped"])
            .people("people", "admin.goalPolicy.usersLabel", |field| {
                field.finds(&["person"], &["directory"]).having(people)
            })
            .when("mode", &["scoped"]);
    });
    let ask = asking("admin.goalPolicy.heading", "admin.goalPolicy.save", cx).width(560.);
    let version = policy.version;
    let said = "admin.goalPolicy.saved";
    board.ask(ask, form, said, window, cx, move |api, given| {
        let people = given.people("people").into_iter();
        api.call::<ProjectPolicySet>(&ProjectPolicySetInput {
            mode: given.text("mode"),
            group_ids: Some(given.many("groups")),
            department_ids: Some(given.many("departments")),
            user_ids: Some(people.map(|one| one.id).collect()),
            expected_version: Some(version),
        })
    });
}
fn person_name(id: &str, cx: &App) -> String {
    let known = Known::of(cx).people.get(id);
    known.map_or_else(|| id.to_owned(), |person| person.name.clone())
}

impl Sheet for Projects {
    type Read = Policy;
    const FOLLOWS: &'static [&'static str] = &["authorization.project"];

    fn read(&self, _: &Route, _: &App) -> Reading<Policy> {
        reading(|api| {
            let answer = api.call::<ProjectPolicyGet>(&ProjectPolicyGetInput {})?;
            Ok(answer.policy)
        })
    }
    fn title(&self, _: Option<&Policy>, cx: &App) -> SharedString {
        cx.text("admin.page.projects.settings")
    }
    fn draw(
        board: &Board<Self>,
        policy: &Policy,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let now = policy.clone();
        let action = also("policy", "admin.change", cx, move |board, window, cx| {
            change(board, &now, window, cx);
        });
        let part = block(
            cx.text("admin.goalPolicy.heading"),
            Some(cx.text("admin.goalPolicy.lead")),
            vec![action],
            cx,
        );
        let known = Known::of(cx);
        let part = if policy.mode == "everyone" {
            part.child(words(cx.text("admin.goalPolicy.modeEveryone")))
        } else {
            let named = |ids: &[String], choices: &[Choice]| {
                let names = ids.iter().map(|id| {
                    let choice = choices.iter().find(|choice| choice.value == *id);
                    choice.map_or_else(|| id.clone().into(), |choice| choice.name.clone())
                });
                names.collect::<Vec<SharedString>>().join(", ")
            };
            let people = policy.user_ids.iter().map(|id| person_name(id, cx));
            let people = people.collect::<Vec<_>>().join(", ");
            let audiences = [
                (
                    "admin.goalPolicy.groupsLabel",
                    named(&policy.group_ids, &known.groups),
                ),
                (
                    "admin.goalPolicy.departmentsLabel",
                    named(&policy.department_ids, &known.departments),
                ),
                ("admin.goalPolicy.usersLabel", people),
            ];
            let audiences = audiences.into_iter().map(|(label, names)| {
                let names = if names.is_empty() {
                    cx.text("admin.projects.none")
                } else {
                    names.into()
                };
                (cx.text(label), names)
            });
            part.child(facts(audiences.collect(), cx))
        };
        let mut parts = vec![part.into_any_element()];
        parts.extend(managed(&board.sheet.settings, cx));
        Body::Parts(parts)
    }
}
