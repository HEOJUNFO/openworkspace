//! Directory, Groups: those people work in, those that only carry policies, and those that follow a department; whom
//! each holds, by hand or by a rule.

use super::rule;
use crate::common::*;
use crate::settings::{Scope, Settings};
use ows_api::organization::{
    GroupAdd, GroupAddInput, GroupDelete, GroupDeleteInput, GroupDynamicGet, GroupDynamicGetInput,
    GroupDynamicRecompute, GroupDynamicRecomputeInput, GroupList, GroupListInput, GroupMembers,
    GroupMembersExpanded, GroupMembersExpandedInput, GroupMembersInput, GroupRemove,
    GroupRemoveInput, GroupSave, GroupSaveInput, group_add::Group as Member, group_list::Group,
    group_members_expanded::Member as Reached,
};
use ows_ui::pick::choice_button;

const PAGE: &str = "organization.groups";
const PURPOSES: [&str; 3] = ["collaboration", "policy", "departments"];
const SOURCES: [&str; 2] = ["standard", "dynamic"];

/// The list, or the group the address names.
pub struct Groups {
    list: Entity<Records<Group>>,
    open: Option<(String, Entity<Board<One>>)>,
}

fn place(id: &str) -> Route {
    Route::of(["admin", "p", PAGE, id])
}
fn purpose(group: &Group) -> &'static str {
    if group.kind.as_deref() == Some("department") {
        "departments"
    } else if group.policy_only == Some(true) {
        "policy"
    } else {
        "collaboration"
    }
}
fn source(group: &Group, cx: &App) -> SharedString {
    cx.text(match group.kind.as_deref() {
        Some("department") => "admin.organization.groups.sync",
        Some("dynamic") => "admin.organization.groups.rule",
        _ => "admin.organization.groups.manual",
    })
}
/// A group people have a page of in Groups.
fn has_page(group: &Group) -> bool {
    group.policy_only != Some(true)
        && (group.kind.as_deref() != Some("department") || group.include_descendants == Some(true))
}
fn is_by_hand(group: &Group) -> bool {
    group.kind.as_deref().unwrap_or("standard") == "standard"
}

fn delete<S: Sheet>(group: Group, window: &mut Window, cx: &mut Context<Board<S>>) {
    let words = (
        with(
            "admin.organization.groups.deleteTitle",
            "name",
            &group.name,
            cx,
        ),
        cx.text("admin.organization.groups.deleteLead"),
        cx.text("admin.organization.groups.delete"),
    );
    let board = cx.entity();
    let work = move |api: &Api| {
        api.call::<GroupDelete>(&GroupDeleteInput {
            id: group.id.clone(),
        })
    };
    let agree = move |window: &mut Window, cx: &mut App| {
        let work = work.clone();
        board.update(cx, |board, cx| {
            board.act_then(window, cx, work, |_, _, window, cx| {
                toast(cx.text("admin.groups.deleted"), window, cx);
                Known::refresh(cx);
                go(PAGE, window, cx);
            });
        });
    };
    let (title, lead, action) = words;
    ows_ui::parts::confirm(title, lead, action, true, agree, window, cx);
}
fn save<S: Sheet>(
    board: &mut Board<S>,
    group: Option<Group>,
    window: &mut Window,
    cx: &mut Context<Board<S>>,
) {
    let of = |value: Option<&String>| value.cloned().unwrap_or_default();
    let policy = group
        .as_ref()
        .is_some_and(|group| group.policy_only == Some(true));
    let form = Form::new(window, cx, |form| {
        let name = group
            .as_ref()
            .map(|group| group.name.clone())
            .unwrap_or_default();
        form.line("name", "admin.organization.name", &name).needed();
        if group.is_none() {
            form.yes("policy", "admin.organization.groups.policyOnly", false);
        }
        if !policy {
            let email = of(group.as_ref().and_then(|group| group.email.as_ref()));
            form.line("email", "admin.organization.groups.address", &email);
            if group.is_none() {
                form.when("policy", &["false"]);
            }
        }
        let description = of(group.as_ref().and_then(|group| group.description.as_ref()));
        form.lines(
            "description",
            "admin.organization.description",
            &description,
        );
    });
    let is_new = group.is_none();
    let ask = if is_new {
        asking(
            "admin.organization.groups.create",
            "admin.organization.create",
            cx,
        )
    } else {
        asking(
            "admin.organization.groups.edit",
            "admin.organization.save",
            cx,
        )
    };
    let id = group.map(|group| group.id);
    let work = move |api: &Api, given: &Given| {
        api.call::<GroupSave>(&GroupSaveInput {
            policy_only: is_new.then(|| given.yes("policy")),
            id: id.clone(),
            name: given.text("name"),
            email: given.some("email"),
            description: given.some("description"),
        })
    };
    board.ask_then(ask, form, window, cx, work, move |_, saved, window, cx| {
        toast(cx.text("admin.organization.saved"), window, cx);
        Known::refresh(cx);
        if is_new {
            open(place(&saved.id), window, cx);
        }
    });
}
fn create_dynamic(window: &mut Window, cx: &mut App) {
    let then = |id: String, window: &mut Window, cx: &mut App| {
        Known::refresh(cx);
        open(place(&id), window, cx);
    };
    rule::edit(None, then, window, cx);
}

impl Made for Groups {
    fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let edit = on_one(cx, |board: &mut Board<Self>, group: Group, window, cx| {
            save(board, Some(group), window, cx);
        });
        let deletes = on_one(cx, |_, group, window, cx| delete(group, window, cx));
        let purposes = choices("admin.organization.groups.", PURPOSES, cx);
        let purposes = purposes
            .into_iter()
            .map(|one| (one.value, one.name))
            .collect();
        let sources = [
            Choice::from((SOURCES[0], cx.text("admin.organization.groups.manual"))),
            Choice::from((SOURCES[1], cx.text("admin.organization.groups.rule"))),
        ];
        let sources = all_and("admin.organization.groups.allSources", sources, cx);
        let list = cx.new(|cx| {
            let mut list = Records::<Group>::new(
                |group| group.id.clone(),
                |api, _| Ok(api.call::<GroupList>(&GroupListInput {})?.into()),
                window,
                cx,
            )
            .column("admin.organization.name", |group, _| {
                group.name.clone().into()
            })
            .drawn(|group, cx| {
                let icon = match purpose(group) {
                    "departments" => "domain",
                    "policy" => "shield",
                    _ => "group",
                };
                row()
                    .min_w_0()
                    .gap(px(10.))
                    .child(front(icon, cx))
                    .child(two(
                        group.name.clone(),
                        group.email.clone().unwrap_or_default(),
                        cx,
                    ))
                    .children(
                        (group.membership_locked == Some(true))
                            .then(|| symbol("lock").size(px(14.))),
                    )
                    .into_any_element()
            })
            .column("admin.organization.groups.members", |group, _| {
                group.member_count.to_string().into()
            })
            .by(|group| group.member_count)
            .wide(90.)
            .column("admin.organization.groups.source", source)
            .wide(150.)
            .column("admin.organization.description", |group, _| {
                let words = group.description.clone().filter(|words| !words.is_empty());
                words
                    .or(group.rule_expression.clone())
                    .unwrap_or_default()
                    .into()
            })
            .wide(320.)
            .searched(
                "admin.organization.groups.app.searchPlaceholder",
                window,
                cx,
            )
            .filtered("purpose", purposes)
            .filtered("source", sources)
            .fits(|group, query, _| {
                let kind = group.kind.as_deref().unwrap_or("standard");
                let asked = query.get("purpose").unwrap_or_else(|| PURPOSES[0].into());
                let by = query.get("source");
                purpose(group) == asked && by.is_none_or(|by| by == kind || asked == "departments")
            })
            .act("edit", "edit", "admin.organization.groups.edit", edit)
            .may(|group, _| is_by_hand(group))
            .act(
                "delete",
                "delete",
                "admin.organization.groups.delete",
                deletes,
            )
            .may(|group, _| group.kind.as_deref() != Some("department"))
            .opens(|group, window, cx| open(place(&group.id), window, cx))
            .saves("groups.csv")
            .says("group", "admin.organization.groups.none", None)
            .follows(&["organization.group", "organization.department"], cx);
            list.filter("purpose", PURPOSES[0].into(), cx);
            list
        });
        Self { list, open: None }
    }
}
impl Sheet for Groups {
    type Read = ();
    fn read(&self, _: &Route, _: &App) -> Reading<()> {
        nothing()
    }
    fn title(&self, _: Option<&()>, cx: &App) -> SharedString {
        cx.text("admin.organization.groups.title")
    }
    fn actions(board: &Board<Self>, _: &(), cx: &mut Context<Board<Self>>) -> Parts {
        if board.sheet.open.is_some() {
            let label = "admin.groups.all";
            return vec![also("all-groups", label, cx, |_, window, cx| {
                go(PAGE, window, cx);
            })];
        }
        vec![
            also(
                "create-dynamic",
                "admin.organization.dynamic.createAction",
                cx,
                |_, window, cx| {
                    create_dynamic(window, cx);
                },
            ),
            first(
                "create-group",
                "admin.organization.groups.create",
                cx,
                |board, window, cx| {
                    save(board, None, window, cx);
                },
            ),
        ]
    }
    fn draw(board: &Board<Self>, _: &(), _: &mut Window, cx: &mut Context<Board<Self>>) -> Body {
        if let Some((_, one)) = &board.sheet.open {
            return Body::Whole(one.clone().into_any_element());
        }
        let shown = board.sheet.list.read(cx).query().get("purpose");
        let shown = shown.unwrap_or_else(|| PURPOSES[0].into());
        let words = cx.text(&format!("admin.organization.groups.guide.{shown}"));
        filling(
            vec![quiet(words, cx).into_any_element()],
            board.sheet.list.clone(),
        )
    }
    fn went(board: &mut Board<Self>, window: &mut Window, cx: &mut Context<Board<Self>>) {
        let id = board.at.part(0).map(str::to_owned);
        if board.sheet.open.as_ref().map(|(open, _)| open) == id.as_ref() {
            return;
        }
        board.sheet.open = id.map(|id| {
            let one =
                cx.new(|cx| Board::new(window, cx, |window, cx| One::new(id.clone(), window, cx)));
            (id, one)
        });
    }
    fn again(&mut self, cx: &mut Context<Board<Self>>) {
        self.list.update(cx, |list, cx| list.again(cx));
    }
}

/// One group, and who is in it.
struct One {
    id: String,
    direct: Entity<Records<Member>>,
    reached: Entity<Records<Reached>>,
    all: bool,
    /// What holds for its members, for those who may set it.
    policies: Option<Entity<Settings>>,
}
impl One {
    fn new(id: String, window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let remove = on_one(cx, |board: &mut Board<Self>, member: Member, window, cx| {
            let group = board.read.ready().map(|group| group.name.clone());
            let words = (
                with(
                    "admin.organization.groups.removeName",
                    "name",
                    &member.name,
                    cx,
                ),
                with(
                    "admin.organization.groups.removeImpact",
                    "group",
                    group.unwrap_or_default(),
                    cx,
                ),
                cx.text("admin.organization.groups.remove"),
            );
            let id = board.sheet.id.clone();
            board.sure(
                words,
                true,
                "admin.groups.removed",
                window,
                cx,
                move |api| {
                    api.call::<GroupRemove>(&GroupRemoveInput {
                        id: id.clone(),
                        kind: member.kind.clone(),
                        member: member.id.clone(),
                    })
                },
            );
        });
        let (of, board) = (id.clone(), cx.weak_entity());
        let direct = cx.new(|cx| {
            Records::<Member>::new(
                |member| member.id.clone(),
                move |api, _| {
                    let input = GroupMembersInput { id: of.clone() };
                    Ok(api.call::<GroupMembers>(&input)?.into())
                },
                window,
                cx,
            )
            .column("admin.organization.name", |member, _| {
                member.name.clone().into()
            })
            .drawn(|member, cx| {
                if member.kind == "user" {
                    return who(&member.id, &member.name, None, None, cx);
                }
                row()
                    .gap(px(10.))
                    .child(front("group", cx))
                    .child(member.name.clone())
                    .into_any_element()
            })
            .column("admin.organization.email", |member, _| {
                member.email.clone().unwrap_or_default().into()
            })
            .wide(280.)
            .column("admin.organization.groups.kind", |member, cx| {
                cx.text(&format!("admin.organization.groups.kind.{}", member.kind))
            })
            .wide(120.)
            .searched("admin.organization.groups.searchMembers", window, cx)
            .act(
                "remove",
                "person_remove",
                "admin.organization.groups.remove",
                remove,
            )
            .may(move |_, cx| {
                let board = board.upgrade();
                board.is_some_and(|board| board.read(cx).read.ready().is_some_and(is_by_hand))
            })
            .opens(|member, window, cx| {
                let route = if member.kind == "group" {
                    place(&member.id)
                } else {
                    Route::of(["admin", "p", "organization.users", &member.id])
                };
                open(route, window, cx);
            })
            .says("group", "admin.groups.noMembers", None)
        });
        let of = id.clone();
        let reached = cx.new(|cx| {
            Records::<Reached>::new(
                |member| member.user_id.clone(),
                move |api, _| {
                    let input = GroupMembersExpandedInput { id: of.clone() };
                    Ok(api.call::<GroupMembersExpanded>(&input)?.members.into())
                },
                window,
                cx,
            )
            .column("admin.organization.name", |member, _| {
                member.name.clone().into()
            })
            .drawn(|member, cx| {
                who(
                    &member.user_id,
                    &member.name,
                    None,
                    member.email.as_ref(),
                    cx,
                )
            })
            .column(
                "admin.organization.groups.app.membershipSource",
                |member, cx| {
                    let direct = cx.text("admin.organization.groups.app.direct").to_string();
                    let through = member.via_groups.iter().map(|group| {
                        let id = "admin.organization.groups.app.viaGroup";
                        with(id, "name", &group.name, cx).to_string()
                    });
                    let words = member.direct.then_some(direct).into_iter().chain(through);
                    words.collect::<Vec<_>>().join(", ").into()
                },
            )
            .wide(320.)
            .searched("admin.organization.groups.searchMembers", window, cx)
            .says("group", "admin.groups.noMembers", None)
        });
        let may = [admin!("settings.manage"), "settings.department"];
        let policies = may.iter().any(|may| Known::may(may, cx));
        let policies = policies.then(|| {
            let scope = Scope::Group(id.clone());
            Settings::new(scope, |_| true, window, cx)
        });
        Self {
            id,
            direct,
            reached,
            all: false,
            policies,
        }
    }
}
impl Sheet for One {
    type Read = Group;
    const FOLLOWS: &'static [&'static str] = &["organization.group"];

    fn read(&self, _: &Route, cx: &App) -> Reading<Group> {
        let id = self.id.clone();
        let words = cx.text("admin.organization.groups.gone");
        reading(move |api| {
            let groups = api.call::<GroupList>(&GroupListInput {})?;
            let group = groups.into_iter().find(|group| group.id == id);
            group.ok_or_else(|| gone(words))
        })
    }
    fn title(&self, read: Option<&Group>, _: &App) -> SharedString {
        read.map(|group| group.name.clone().into())
            .unwrap_or_default()
    }
    fn tabs(&self, _: &Group) -> Vec<(&'static str, &'static str)> {
        let mut tabs = vec![("members", "admin.organization.groups.members")];
        if self.policies.is_some() {
            tabs.push(("policies", "admin.groupPolicies"));
        }
        tabs
    }
    fn actions(_: &Board<Self>, group: &Group, cx: &mut Context<Board<Self>>) -> Parts {
        let mut parts = vec![];
        let id = group.id.clone();
        if group.kind.as_deref() == Some("department")
            && let Some(unit) = group.department_id.clone()
        {
            parts.push(also(
                "open-unit",
                "admin.organization.groups.openDepartment",
                cx,
                move |_, window, cx| {
                    open(
                        Route::of(["admin", "p", "organization.units", &unit]),
                        window,
                        cx,
                    );
                },
            ));
        }
        if has_page(group) {
            let id = id.clone();
            parts.push(also(
                "open-group",
                "admin.organization.groups.openInGroups",
                cx,
                move |_, window, cx| open(Route::of(["groups", &id]), window, cx),
            ));
        }
        if group.kind.as_deref() == Some("dynamic") {
            parts.push(also(
                "recompute",
                "admin.organization.dynamic.recomputeAction",
                cx,
                |board, window, cx| {
                    let id = Some(board.sheet.id.clone());
                    board.act("admin.groups.recomputed", window, cx, move |api| {
                        api.call::<GroupDynamicRecompute>(&GroupDynamicRecomputeInput { id })
                    });
                },
            ));
            parts.push(also(
                "edit-rule",
                "admin.organization.dynamic.editAction",
                cx,
                edit_rule,
            ));
        }
        if is_by_hand(group) {
            let one = group.clone();
            parts.push(also(
                "edit-group",
                "admin.organization.groups.edit",
                cx,
                move |board, window, cx| save(board, Some(one.clone()), window, cx),
            ));
        }
        if group.kind.as_deref() != Some("department") {
            let one = group.clone();
            parts.push(also(
                "delete-group",
                "admin.organization.groups.delete",
                cx,
                move |_, window, cx| delete(one.clone(), window, cx),
            ));
        }
        if is_by_hand(group) {
            parts.push(first(
                "add-members",
                "admin.organization.groups.addMembers",
                cx,
                add,
            ));
        }
        parts
    }
    fn draw(
        board: &Board<Self>,
        group: &Group,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        if let ("policies", Some(policies)) = (board.tab(), &board.sheet.policies) {
            return Body::Parts(vec![
                quiet(cx.text("admin.groupPoliciesLead"), cx).into_any_element(),
                policies.clone().into_any_element(),
            ]);
        }
        let words = [&group.email, &group.description];
        let words: Vec<_> = words.into_iter().flatten().cloned().collect();
        let mut above: Parts = vec![
            row()
                .gap(px(8.))
                .child(state(
                    cx.text(&format!("admin.organization.groups.{}", purpose(group))),
                    Tone::Plain,
                    cx,
                ))
                .child(state(source(group, cx), Tone::Plain, cx))
                .child(quiet(words.join(" \u{b7} "), cx).truncate())
                .into_any_element(),
        ];
        let managed = match group.kind.as_deref() {
            Some("department") => Some("admin.organization.groups.departmentManaged"),
            Some("dynamic") => Some("admin.organization.groups.dynamicManaged"),
            _ => None,
        };
        if let Some(id) = managed {
            above.push(note("info", cx.text(id), Tone::Plain, cx).into_any_element());
        }
        if let Some(rule) = &group.rule_expression {
            let rule = quiet(rule.clone(), cx)
                .font_family("Menlo")
                .text_size(px(12.));
            above.push(rule.into_any_element());
        }
        if group.membership_locked == Some(true) {
            let settings = group.membership_lock_settings.clone().unwrap_or_default();
            let settings = settings.join(", ");
            let id = "admin.organization.groups.membershipLocked";
            above.push(
                note("lock", with(id, "settings", settings, cx), Tone::Look, cx).into_any_element(),
            );
        }
        let views = vec![
            (
                false,
                cx.text("admin.organization.groups.app.directMembers"),
            ),
            (
                true,
                cx.text("admin.organization.groups.app.expandedMembers"),
            ),
        ];
        let view = cx.weak_entity();
        let choose = choice_button("membership", &board.sheet.all, views, move |all, _, cx| {
            let _ = view.update(cx, |board, cx| {
                board.sheet.all = all;
                cx.notify();
            });
        });
        above.push(row().child(choose).into_any_element());
        if board.sheet.all {
            filling(above, board.sheet.reached.clone())
        } else {
            filling(above, board.sheet.direct.clone())
        }
    }
    fn again(&mut self, cx: &mut Context<Board<Self>>) {
        self.direct.update(cx, |list, cx| list.again(cx));
        self.reached.update(cx, |list, cx| list.again(cx));
    }
}
fn edit_rule(board: &mut Board<One>, window: &mut Window, cx: &mut Context<Board<One>>) {
    let id = board.sheet.id.clone();
    let work = move |api: &Api| api.call::<GroupDynamicGet>(&GroupDynamicGetInput { id });
    board.act_then(window, cx, work, |_, group, window, cx| {
        let view = cx.weak_entity();
        let then = move |_: String, _: &mut Window, cx: &mut App| {
            let _ = view.update(cx, |board, cx| board.touched(cx));
        };
        rule::edit(Some(group), then, window, cx);
    });
}
fn add(board: &mut Board<One>, window: &mut Window, cx: &mut Context<Board<One>>) {
    let id = board.sheet.id.clone();
    let members = board.sheet.direct.read(cx).rows().iter();
    let mut without: Vec<_> = members.map(|member| member.id.clone()).collect();
    without.push(id.clone());
    let form = Form::new(window, cx, |form| {
        form.people("who", "admin.organization.groups.addWho", |people| {
            people
                .finds(&["person", "group"], &["directory", "group"])
                .without(without)
        })
        .needed();
    });
    let ask = asking(
        "admin.organization.groups.addMembers",
        "admin.groups.add",
        cx,
    );
    board.ask(
        ask,
        form,
        "admin.groups.added",
        window,
        cx,
        move |api, given| {
            for one in given.people("who") {
                let kind = if one.kind == "group" { "group" } else { "user" };
                api.call::<GroupAdd>(&GroupAddInput {
                    id: id.clone(),
                    kind: kind.to_owned(),
                    member: one.id,
                })?;
            }
            Ok(())
        },
    );
}
