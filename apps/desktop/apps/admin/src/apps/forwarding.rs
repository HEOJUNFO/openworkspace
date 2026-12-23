//! Which messages may leave the workspace on their own: the departments, destinations and file copies that are allowed,
//! the department each conversation counts as, and the rules people made.

use super::chat::Chat;
use crate::{common::*, settings};
use ows_api::{
    admin::setting_list::Setting,
    chat::{
        AdminConversationList, AdminConversationListInput, AdminDepartmentSet,
        AdminDepartmentSetInput, ForwardrulePause, ForwardrulePauseInput, ForwardruleRemove,
        ForwardruleRemoveInput, ForwardruleSupervise, ForwardruleSuperviseInput,
        admin_conversation_list::Conversation, forwardrule_supervise::Rule,
    },
    identity::{PlatformTargetList, PlatformTargetListInput, platform_target_get::Target},
    organization::{GroupList, GroupListInput},
};
use serde_json::json;

const DEPARTMENTS: &str = "chat.forward.allowedDepartments";
const DESTINATIONS: &str = "chat.forward.allowedDestinations";
const COPIES: &str = "chat.forward.copyTargets";
/// The value that lets everything through.
const ALL: &str = "*";
const PAGE: i64 = 100;
const SAVED: &str = "ui.saved";

pub type Rules = Rule;

/// What the forms choose from.
struct Around {
    rooms: Vec<Conversation>,
    targets: Vec<Target>,
    groups: Vec<Choice>,
}
fn read_around(api: &Api) -> Answer<Around> {
    let mut rooms: Vec<Conversation> = vec![];
    loop {
        let page = api.call::<AdminConversationList>(&AdminConversationListInput {
            summary: Some(true),
            after: rooms.last().map(|room| room.id.clone()),
            limit: Some(PAGE),
            ..Default::default()
        })?;
        let more = page.len() as i64 == PAGE;
        rooms.extend(page);
        if !more {
            break;
        }
    }
    let groups = api.call::<GroupList>(&GroupListInput::default())?;
    Ok(Around {
        rooms,
        targets: api.call::<PlatformTargetList>(&PlatformTargetListInput {})?,
        groups: groups
            .into_iter()
            .map(|one| (one.id, one.name).into())
            .collect(),
    })
}
fn target_name(target: &Target) -> String {
    let display = &target.display;
    let workspace = display.workspace.as_ref();
    let workspace = workspace.map(|name| format!("{name} ")).unwrap_or_default();
    format!(
        "{workspace}{} \u{b7} {}",
        display.platform, display.conversation
    )
}
/// A destination that is allowed for one conversation, as the workspace keeps it.
fn route(source: &str, target: &str) -> String {
    json!([source, target]).to_string()
}
fn chosen(setting: &Setting) -> Vec<String> {
    let effective = setting.effective.value.as_ref();
    let values = effective.and_then(Value::as_array).into_iter().flatten();
    values
        .filter_map(|value| value.as_str().map(str::to_owned))
        .collect()
}

pub fn rules(window: &mut Window, cx: &mut Context<Board<Chat>>) -> Entity<Records<Rules>> {
    let pause = on_one(cx, |board: &mut Board<Chat>, rule: Rules, window, cx| {
        let input = ForwardrulePauseInput {
            rule: rule.rule.id,
            expected_version: rule.version,
        };
        board.act(SAVED, window, cx, move |api| {
            api.call::<ForwardrulePause>(&input)
        });
    });
    let remove = on_one(cx, |board: &mut Board<Chat>, rule: Rules, window, cx| {
        let words = (
            cx.text("admin.chat.rules.confirmRemove"),
            direction(&rule, cx),
            cx.text("admin.chat.remove"),
        );
        let input = ForwardruleRemoveInput {
            rule: rule.rule.id,
            expected_version: rule.version,
        };
        board.sure(words, true, SAVED, window, cx, move |api| {
            api.call::<ForwardruleRemove>(&input)
        });
    });
    cx.new(|cx| {
        Records::<Rules>::new(
            |rule| rule.rule.id.clone(),
            |api, query| {
                let read = api.call::<ForwardruleSupervise>(&ForwardruleSuperviseInput {
                    after: query.after.clone(),
                    limit: None,
                })?;
                Ok(Batch {
                    rows: read.rules,
                    next: read.next,
                })
            },
            window,
            cx,
        )
        .column("admin.forwarding.rule", direction)
        .drawn(|rule, cx| two(direction(rule, cx), people(rule, cx), cx))
        .column("admin.operations.state", |rule, cx| {
            let state = cx.text(&format!("admin.chat.rules.state.{}", rule.rule.state));
            let why = rule.rule.stopped.as_ref();
            let why = why.map(|why| cx.text(&format!("admin.chat.rules.why.{}", why.why)));
            match why {
                Some(why) => format!("{state} \u{b7} {why}").into(),
                None => state,
            }
        })
        .wide(260.)
        .act("pause", "pause", "admin.chat.rules.pause", pause)
        .may(|rule, _| rule.rule.state == "active")
        .act("remove", "delete", "admin.chat.remove", remove)
        .says("forward", "admin.chat.rules.empty", None)
        .follows(&["chat.forwardrule"], cx)
    })
}
fn direction(rule: &Rules, cx: &App) -> SharedString {
    let targets = rule.destinations.iter().map(|one| one.name.clone());
    let targets: Vec<_> = targets.collect();
    let given = [
        ("source", rule.source_name.clone().into()),
        ("target", targets.join(", ").into()),
    ];
    let id = match rule.rule.direction.as_str() {
        "incoming" => "admin.chat.rules.incomingDirection",
        "two-way" => "admin.chat.rules.pairedDirection",
        _ => "admin.chat.rules.direction",
    };
    cx.text_with(id, &given)
}
/// Who is behind each destination, as far as the platform says.
fn people(rule: &Rules, cx: &App) -> SharedString {
    let people = rule.destinations.iter().map(|one| {
        let people = match &one.members {
            Some(people) if people.is_empty() => cx.text("admin.chat.rules.noMembers").to_string(),
            Some(people) => people.join(", "),
            None => cx.text("admin.chat.rules.unknown").to_string(),
        };
        let given = [("name", one.name.clone().into()), ("people", people.into())];
        cx.text_with("admin.chat.rules.destinationMembers", &given)
    });
    people.collect::<Vec<_>>().join("; ").into()
}

/// The policies of forwarding that choose among departments, conversations and targets.
pub fn draw(board: &Board<Chat>, cx: &mut Context<Board<Chat>>) -> Parts {
    let shown = |key: &str, cx: &App| -> SharedString {
        let Some(setting) = settings::find(key, cx) else {
            return "".into();
        };
        let chosen = chosen(&setting);
        if chosen.iter().any(|one| one == ALL) {
            cx.text("admin.forwarding.all")
        } else {
            counted("admin.forwarding.count", chosen.len(), cx)
        }
    };
    let bind = tool("bind", "edit", "admin.change", board, cx, bind);
    let departments = tool(
        "departments",
        "edit",
        "admin.change",
        board,
        cx,
        change_departments,
    );
    let destinations = tool(
        "destinations",
        "edit",
        "admin.change",
        board,
        cx,
        change_destinations,
    );
    let copies = tool("copies", "edit", "admin.change", board, cx, change_copies);
    let line_of = |title: &str, key: &str, back: AnyElement, cx: &App| {
        line(None, cx.text(title), [shown(key, cx)], vec![back], cx).into_any_element()
    };
    let rows = vec![
        line_of("admin.chat.rules.departments", DEPARTMENTS, departments, cx),
        line_of("admin.chat.rules.perSource", DESTINATIONS, destinations, cx),
        line_of("admin.chat.forward.policyTargets", COPIES, copies, cx),
        line(
            None,
            cx.text("admin.chat.rules.departmentBinding"),
            [cx.text("admin.forwarding.bindLead")],
            vec![bind],
            cx,
        )
        .into_any_element(),
    ];
    let title = cx.text("admin.chat.rules.outsidePolicy");
    vec![
        block(title, None, vec![], cx)
            .child(lines(rows, cx))
            .into_any_element(),
    ]
}
/// Reads what can be chosen, then asks.
fn choose(
    board: &mut Board<Chat>,
    window: &mut Window,
    cx: &mut Context<Board<Chat>>,
    then: fn(&mut Board<Chat>, Around, &mut Window, &mut Context<Board<Chat>>),
) {
    board.act_then(window, cx, read_around, then);
}
fn change_departments(board: &mut Board<Chat>, window: &mut Window, cx: &mut Context<Board<Chat>>) {
    choose(board, window, cx, |board, around, window, cx| {
        let Some(setting) = settings::find(DEPARTMENTS, cx) else {
            return;
        };
        let now = chosen(&setting);
        let form = Form::new(window, cx, |form| {
            form.ticks("groups", "admin.chat.rules.departments", now, around.groups);
        });
        let ask = asking(
            "admin.chat.rules.departments",
            "admin.chat.rules.saveDepartments",
            cx,
        );
        board.ask(ask, form, SAVED, window, cx, move |api, given| {
            settings::set(api, &setting, json!(given.many("groups")))
        });
    });
}
fn change_copies(board: &mut Board<Chat>, window: &mut Window, cx: &mut Context<Board<Chat>>) {
    choose(board, window, cx, |board, around, window, cx| {
        let Some(setting) = settings::find(COPIES, cx) else {
            return;
        };
        let now = chosen(&setting);
        let all = now.iter().any(|one| one == ALL);
        let targets = around.targets.iter().filter(|target| target.can.files);
        let targets = targets.map(|target| (target.id.clone(), target_name(target)).into());
        let targets: Vec<Choice> = targets.collect();
        let form = Form::new(window, cx, |form| {
            form.yes("all", "admin.chat.forward.policyAll", all)
                .ticks("targets", "admin.chat.forward.policyTargets", now, targets)
                .when("all", &["false"]);
        });
        let ask = asking(
            "admin.chat.forward.policyTargets",
            "admin.chat.forward.saveTargets",
            cx,
        );
        board.ask(ask, form, SAVED, window, cx, move |api, given| {
            let all = given.yes("all");
            let chosen = if all {
                vec![ALL.to_owned()]
            } else {
                given.many("targets")
            };
            settings::set(api, &setting, json!(chosen))
        });
    });
}
/// Destinations are allowed for one conversation at a time: the others stay as they are.
fn change_destinations(
    board: &mut Board<Chat>,
    window: &mut Window,
    cx: &mut Context<Board<Chat>>,
) {
    choose(board, window, cx, |board, around, window, cx| {
        let form = Form::new(window, cx, |form| {
            let rooms = around.rooms.iter().filter(|room| !room.name.is_empty());
            let rooms = rooms.map(|room| (room.id.clone(), room.name.clone()).into());
            let all = settings::find(DESTINATIONS, form.app());
            let all = all.is_some_and(|setting| chosen(&setting).iter().any(|one| one == ALL));
            form.yes("all", "admin.chat.rules.allTargets", all)
                .pick("source", "admin.chat.rules.source", "", rooms.collect())
                .needed()
                .when("all", &["false"]);
        });
        let ask = asking("admin.chat.rules.perSource", "admin.next", cx);
        let work = |_: &Api, given: &Given| Ok((given.yes("all"), given.text("source")));
        board.ask_then(
            ask,
            form,
            window,
            cx,
            work,
            move |board, (all, source), window, cx| {
                let Some(setting) = settings::find(DESTINATIONS, cx) else {
                    return;
                };
                if all {
                    return board.act(SAVED, window, cx, move |api| {
                        settings::set(api, &setting, json!([ALL]))
                    });
                }
                let now = chosen(&setting);
                let targets = around.targets.iter();
                let targets =
                    targets.map(|target| (route(&source, &target.id), target_name(target)).into());
                let targets: Vec<Choice> = targets.collect();
                let own: Vec<_> = targets.iter().map(|target| target.value.clone()).collect();
                let form = Form::new(window, cx, |form| {
                    form.ticks(
                        "targets",
                        "admin.chat.rules.perSource",
                        now.clone(),
                        targets,
                    );
                });
                let ask = asking(
                    "admin.chat.rules.perSource",
                    "admin.chat.rules.saveRoutes",
                    cx,
                );
                board.ask(ask, form, SAVED, window, cx, move |api, given| {
                    let others = now.iter().filter(|one| *one != ALL && !own.contains(one));
                    let chosen: Vec<_> = others.cloned().chain(given.many("targets")).collect();
                    settings::set(api, &setting, json!(chosen))
                });
            },
        );
    });
}
/// Which department a conversation counts as, for the departments that may forward.
fn bind(board: &mut Board<Chat>, window: &mut Window, cx: &mut Context<Board<Chat>>) {
    choose(board, window, cx, |board, around, window, cx| {
        let rooms = around.rooms.iter();
        let rooms = rooms.filter(|room| room.kind == "space" || room.kind == "group");
        let rooms = rooms.map(|room| {
            let of = room.department.as_ref();
            let of = of.and_then(|of| around.groups.iter().find(|group| group.value == *of));
            let of = of.map(|group| group.name.clone()).unwrap_or_default();
            Choice::from((room.id.clone(), room.name.clone())).with(of)
        });
        let rooms: Vec<_> = rooms.collect();
        let mut groups = vec![Choice::from(("", cx.text("admin.chat.rules.unbound")))];
        groups.extend(around.groups.iter().cloned());
        let form = Form::new(window, cx, |form| {
            form.pick("room", "admin.chat.rules.bindingSource", "", rooms)
                .needed()
                .pick("group", "admin.chat.rules.department", "", groups);
        });
        let ask = asking("admin.chat.rules.departmentBinding", "admin.save", cx);
        board.ask(ask, form, SAVED, window, cx, move |api, given| {
            let room = given.text("room");
            let now = around.rooms.iter().find(|one| one.id == room);
            api.call::<AdminDepartmentSet>(&AdminDepartmentSetInput {
                expected_department: now.and_then(|room| room.department.clone()),
                conversation: room,
                department: given.some("group"),
            })
        });
    });
}
