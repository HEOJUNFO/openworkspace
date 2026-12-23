//! Directory, Target audiences: the circles that sharing offers by name, each of groups and departments or of everyone.

use crate::common::*;
use ows_api::organization::{
    AudienceCreate, AudienceCreateInput, AudienceDelete, AudienceDeleteInput, AudienceList,
    AudienceListInput, AudienceUpdate, AudienceUpdateInput, GroupList, GroupListInput,
    audience_create::DepartmentTarget as Target, audience_list::Audience,
};

pub struct Audiences {
    list: Entity<Records<Audience>>,
}

fn covers(audience: &Audience, cx: &App) -> SharedString {
    let below = cx.text("admin.organization.audiences.andBelow");
    let everyone = audience.entire_organization.then(|| {
        cx.text("admin.organization.audiences.entireOrg")
            .to_string()
    });
    let groups = audience
        .group_ids
        .iter()
        .map(|id| Known::group(id, cx).to_string());
    let units = audience.department_targets.iter().map(|target| {
        let name = Known::department(&target.department_id, cx);
        if target.include_descendants {
            format!("{name} ({below})")
        } else {
            name.to_string()
        }
    });
    let all: Vec<_> = everyone.into_iter().chain(groups).chain(units).collect();
    all.join(", ").into()
}

impl Made for Audiences {
    fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let edit = on_one(
            cx,
            |board: &mut Board<Self>, audience: Audience, window, cx| {
                ask(board, Some(audience), window, cx);
            },
        );
        let opened = on(
            cx,
            |board: &mut Board<Self>, audience: Audience, window, cx| {
                ask(board, Some(audience), window, cx);
            },
        );
        let delete = on_one(
            cx,
            |board: &mut Board<Self>, audience: Audience, window, cx| {
                let words = (
                    with(
                        "admin.organization.audiences.deleteTitle",
                        "name",
                        &audience.name,
                        cx,
                    ),
                    cx.text("admin.organization.audiences.deleteLead"),
                    cx.text("admin.organization.audiences.delete"),
                );
                board.sure(
                    words,
                    true,
                    "admin.audiences.deleted",
                    window,
                    cx,
                    move |api| {
                        api.call::<AudienceDelete>(&AudienceDeleteInput {
                            id: audience.id.clone(),
                        })
                    },
                );
            },
        );
        let list = cx.new(|cx| {
            Records::<Audience>::new(
                |audience| audience.id.clone(),
                |api, _| Ok(api.call::<AudienceList>(&AudienceListInput {})?.into()),
                window,
                cx,
            )
            .column("admin.organization.name", |audience, _| {
                audience.name.clone().into()
            })
            .drawn(|audience, cx| {
                let words = cx.text("admin.organization.audiences.defaultBadge");
                row()
                    .min_w_0()
                    .gap(px(8.))
                    .child(two(
                        audience.name.clone(),
                        audience.description.clone().unwrap_or_default(),
                        cx,
                    ))
                    .children(audience.is_default.then(|| state(words, Tone::Good, cx)))
                    .into_any_element()
            })
            .column("admin.organization.audiences.members", covers)
            .wide(460.)
            .searched("admin.audiences.search", window, cx)
            .act("edit", "edit", "admin.organization.audiences.edit", edit)
            .act(
                "delete",
                "delete",
                "admin.organization.audiences.delete",
                delete,
            )
            .opens(move |audience, window, cx| opened(audience.clone(), window, cx))
            .says("group", "admin.organization.audiences.none", None)
            .follows(&["organization.audience"], cx)
        });
        Self { list }
    }
}

fn ask(
    board: &mut Board<Audiences>,
    audience: Option<Audience>,
    window: &mut Window,
    cx: &mut Context<Board<Audiences>>,
) {
    // Groups that only carry policies and those that follow a department are no circles to share with.
    let read = |api: &Api| api.call::<GroupList>(&GroupListInput {});
    board.act_then(window, cx, read, move |board, groups, window, cx| {
        let groups = groups.into_iter().filter(|group| {
            group.policy_only != Some(true) && group.kind.as_deref() != Some("department")
        });
        let groups = groups.map(|group| {
            Choice::from((group.id, group.name)).with(group.email.unwrap_or_default())
        });
        ask_with(board, audience, groups.collect(), window, cx);
    });
}
fn ask_with(
    board: &mut Board<Audiences>,
    audience: Option<Audience>,
    groups: Vec<Choice>,
    window: &mut Window,
    cx: &mut Context<Board<Audiences>>,
) {
    let is_new = audience.is_none();
    let now = audience.unwrap_or_default();
    let units = Known::of(cx).departments.clone();
    let of = |below: bool| {
        let targets = now.department_targets.iter();
        let targets = targets.filter(move |target| target.include_descendants == below);
        targets
            .map(|target| target.department_id.clone())
            .collect::<Vec<_>>()
    };
    let form = Form::new(window, cx, |form| {
        form.line("name", "admin.organization.name", &now.name)
            .needed()
            .lines(
                "description",
                "admin.organization.description",
                now.description.as_deref().unwrap_or_default(),
            )
            .yes(
                "everyone",
                "admin.organization.audiences.entireOrg",
                now.entire_organization,
            )
            .yes(
                "default",
                "admin.organization.audiences.recommendPreset",
                now.is_default,
            );
        if !groups.is_empty() {
            form.ticks(
                "groups",
                "admin.organization.audiences.selectGroups",
                now.group_ids.clone(),
                groups,
            );
        }
        if !units.is_empty() {
            form.ticks(
                "below",
                "admin.audiences.unitsBelow",
                of(true),
                units.clone(),
            )
            .ticks("units", "admin.audiences.units", of(false), units);
        }
    });
    let ask = if is_new {
        asking(
            "admin.organization.audiences.create",
            "admin.organization.create",
            cx,
        )
    } else {
        asking(
            "admin.organization.audiences.edit",
            "admin.organization.save",
            cx,
        )
    };
    let nobody = cx.text("admin.audiences.nobody");
    board.ask(
        ask,
        form,
        "admin.organization.saved",
        window,
        cx,
        move |api, given| {
            let below = given.many("below");
            let direct = given
                .many("units")
                .into_iter()
                .filter(|id| !below.contains(id));
            let target = |include_descendants: bool| {
                move |department_id: String| Target {
                    department_id,
                    include_descendants,
                }
            };
            let targets: Vec<_> = direct
                .map(target(false))
                .chain(below.iter().cloned().map(target(true)))
                .collect();
            let (groups, everyone) = (given.many("groups"), given.yes("everyone"));
            if !everyone && groups.is_empty() && targets.is_empty() {
                return Err(gone(nobody.clone()));
            }
            if is_new {
                return api.call::<AudienceCreate>(&AudienceCreateInput {
                    name: given.text("name"),
                    description: given.some("description"),
                    group_ids: Some(groups),
                    department_targets: Some(targets),
                    entire_organization: Some(everyone),
                    is_default: Some(given.yes("default")),
                });
            }
            api.call::<AudienceUpdate>(&AudienceUpdateInput {
                id: now.id.clone(),
                name: Some(given.text("name")),
                description: Some(given.some("description")),
                group_ids: Some(groups),
                department_targets: Some(targets),
                entire_organization: Some(everyone),
                is_default: Some(given.yes("default")),
            })
        },
    );
}

impl Sheet for Audiences {
    type Read = ();
    fn read(&self, _: &Route, _: &App) -> Reading<()> {
        nothing()
    }
    fn title(&self, _: Option<&()>, cx: &App) -> SharedString {
        cx.text("admin.organization.audiences.title")
    }
    fn actions(_: &Board<Self>, _: &(), cx: &mut Context<Board<Self>>) -> Parts {
        vec![first(
            "create-audience",
            "admin.organization.audiences.create",
            cx,
            |board, window, cx| ask(board, None, window, cx),
        )]
    }
    fn draw(board: &Board<Self>, _: &(), _: &mut Window, cx: &mut Context<Board<Self>>) -> Body {
        let above = vec![lead("admin.organization.audiences.lead", cx)];
        filling(above, board.sheet.list.clone())
    }
    fn again(&mut self, cx: &mut Context<Board<Self>>) {
        self.list.update(cx, |list, cx| list.again(cx));
    }
}
