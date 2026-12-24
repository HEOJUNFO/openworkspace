//! The agents of the organization the person looks after: service accounts with a name, a face and someone who
//! answers for each. A person's own agent, its conversations and its permissions are apart from them.

use crate::activity::Activity;
use gpui::{
    AnyElement, App, Context, IntoElement, ParentElement, SharedString, Styled, Window, div,
    prelude::*, px,
};
use gpui_component::Disableable;
use ows_api::identity::{
    SharedagentCreate, SharedagentCreateInput, SharedagentList, SharedagentListInput,
    SharedagentUpdate, SharedagentUpdateInput,
    activity_list::AppointedBy as Known,
    sharedagent_create::{AgentProfile as Profile, Face as NewFace},
    sharedagent_list::Account,
};
use ows_ui::{
    Named, Route, Words,
    board::{Board, Body, Reading, Sheet, press, press_first, reading},
    cards::{Tone, block, line, lines, note, state},
    form::{Choice, Form, choices},
    parts::{Ask, Parts, column, empty, quiet, row, toast},
    people::{Face, agent as face, person},
};
use serde_json::json;

const PERSONAS: [&str; 6] = ["warm", "cheerful", "calm", "playful", "precise", "direct"];
/// Some of `agentFaceShapes` and `agentFaceColors` of platform/core/src/agent-face.ts, for a new face.
const SHAPES: [&str; 8] = [
    "lightbulb",
    "chat-bubble",
    "sprout",
    "book",
    "cloud",
    "magnifier",
    "rocket",
    "palette",
];
const COLORS: [&str; 6] = [
    "#1fbf68", "#14b3a5", "#1f7cf2", "#8b5cf6", "#ff6a1a", "#f8a01c",
];
const EYES: &str = "#202124";

pub struct Shared;

pub struct Kept {
    accounts: Vec<Account>,
    organization: bool,
    departments: Vec<Known>,
    /// The spaces an agent can call its own.
    spaces: Vec<(String, String)>,
}

/// A face by chance, of another shape than the one it has. The clock is random enough for a face.
fn new_face(shape: Option<&str>) -> NewFace {
    let now = std::time::SystemTime::UNIX_EPOCH.elapsed();
    let now = now.map_or(0, |now| now.subsec_nanos() as usize / 1000);
    let shapes = SHAPES.iter().filter(|other| Some(**other) != shape);
    let shapes: Vec<_> = shapes.collect();
    NewFace {
        shape: (*shapes[now % shapes.len()]).into(),
        color: COLORS[now / shapes.len() % COLORS.len()].into(),
        eyes: EYES.into(),
    }
}

/// Where an account belongs: the organization, or a department of it.
fn unit(account: &Account, cx: &App) -> SharedString {
    match (&account.department_id, &account.department_name) {
        (None, _) => cx.text("agents.shared.root"),
        (_, Some(name)) => name.into(),
        _ => cx.text("agents.shared.unavailable"),
    }
}

fn picture(account: &Account, size: f32) -> AnyElement {
    let shape = account.agent_profile.as_ref().map(|profile| Face {
        shape: profile.face.shape.clone(),
        color: profile.face.color.clone(),
        eyes: profile.face.eyes.clone(),
    });
    face(&account.id, account.name.clone(), shape, "idle", size).into_any_element()
}

fn standing(account: &Account, cx: &App) -> AnyElement {
    let (id, tone) = if !account.responsible.active {
        ("agents.shared.needsOwner", Tone::Look)
    } else if account.state == "active" {
        ("agents.account.active", Tone::Good)
    } else {
        ("agents.account.disabled", Tone::Plain)
    };
    state(cx.text(id), tone, cx).into_any_element()
}

impl Shared {
    /// Opens one of them, as a link does.
    pub fn show(
        board: &mut Board<Self>,
        id: String,
        window: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) {
        board.beside(id.clone(), window, cx, |_, _| One { id });
    }
}

impl Sheet for Shared {
    type Read = Kept;
    const FOLLOWS: &'static [&'static str] = &["identity."];

    fn read(&self, _: &Route, _: &App) -> Reading<Kept> {
        reading(kept)
    }
    fn title(&self, _: Option<&Kept>, cx: &App) -> SharedString {
        cx.text("agents.shared.title")
    }
    fn lead(&self, cx: &App) -> Option<SharedString> {
        Some(cx.text("agents.shared.lead"))
    }
    fn actions(board: &Board<Self>, read: &Kept, cx: &mut Context<Board<Self>>) -> Parts {
        if !read.organization && read.departments.is_empty() {
            return vec![];
        }
        let new = press_first("new-shared", "agents.shared.create", cx)
            .disabled(board.busy)
            .on_click(cx.listener(|board, _, window, cx| create(board, window, cx)));
        vec![new.into_any_element()]
    }

    fn draw(_: &Board<Self>, read: &Kept, _: &mut Window, cx: &mut Context<Board<Self>>) -> Body {
        if read.accounts.is_empty() {
            let none = cx.text("agents.shared.none");
            return Body::Parts(vec![empty("group", none, None, cx).into_any_element()]);
        }
        let rows = read.accounts.iter().map(|account| {
            let under = format!(
                "{} \u{00b7} {}",
                unit(account, cx),
                account.responsible.name
            );
            let under = [SharedString::from(&account.purpose), under.into()];
            let back = vec![standing(account, cx)];
            let id = account.id.clone();
            div()
                .id(SharedString::from(&account.id))
                .relative()
                .w_full()
                .cursor_pointer()
                .child(line(
                    Some(picture(account, 36.)),
                    &account.name,
                    under,
                    back,
                    cx,
                ))
                .on_click(cx.listener(move |board, _, window, cx| {
                    Shared::show(board, id.clone(), window, cx);
                }))
                .named(format!("shared {}", account.name))
                .into_any_element()
        });
        Body::Parts(vec![lines(rows.collect(), cx).into_any_element()])
    }
}

fn kept(api: &ows_client::Api) -> ows_ui::Answer<Kept> {
    let found = api.call::<SharedagentList>(&SharedagentListInput::default())?;
    // Which spaces there are is Chat's to say, and without them an agent has none of its own.
    let spaces = api.call_value("chat.conversation.list", &json!({ "kind": "space" }));
    let spaces = spaces.ok().and_then(|found| {
        let spaces = found.as_array()?.iter().filter_map(|space| {
            let text = |key: &str| Some(space[key].as_str()?.to_owned());
            Some((text("id")?, text("name")?))
        });
        Some(spaces.collect())
    });
    Ok(Kept {
        accounts: found.accounts,
        organization: found.organization,
        departments: found.departments,
        spaces: spaces.unwrap_or_default(),
    })
}

fn create(board: &mut Board<Shared>, window: &mut Window, cx: &mut Context<Board<Shared>>) {
    let Some(read) = board.read.ready() else {
        return;
    };
    let departments = read.departments.iter();
    let departments = departments.map(|one| (one.id.clone(), one.name.clone()));
    let mut units: Vec<Choice> = departments.map(Choice::from).collect();
    if read.organization {
        let root = (String::new(), cx.text("agents.shared.root"));
        units.insert(0, Choice::from(root));
    }
    let first = units.first().map(|unit| unit.value.to_string());
    let form = Form::new(window, cx, |form| {
        form.note("agents.shared.application");
        if units.len() > 1 {
            let first = first.clone().unwrap_or_default();
            form.pick("unit", "agents.shared.unit", &first, units);
        }
        form.people("responsible", "agents.shared.owner", |people| {
            people.finds(&["person"], &["directory"]).one()
        })
        .needed();
        form.line("name", "agents.account.name", "").needed();
        form.lines("purpose", "agents.account.purpose", "").needed();
        let personas = choices("agents.shared.", PERSONAS, form.app());
        form.pick("persona", "agents.shared.persona", "precise", personas);
    });
    let title = cx.text("agents.shared.create");
    let ask = Ask::new(title.clone(), title).width(560.);
    board.ask_then(
        ask,
        form,
        window,
        cx,
        move |api, given| {
            let unit = given.some("unit").or_else(|| first.clone());
            api.call::<SharedagentCreate>(&SharedagentCreateInput {
                name: given.text("name").trim().to_owned(),
                purpose: given.text("purpose").trim().to_owned(),
                responsible: given.person("responsible").unwrap_or_default(),
                department_id: unit.filter(|unit| !unit.is_empty()),
                agent_profile: Some(Profile {
                    face: new_face(None),
                    persona: given.text("persona"),
                    home_space: None,
                }),
            })
        },
        |board, made, window, cx| {
            toast(cx.text("agents.shared.saved"), window, cx);
            Shared::show(board, made.id, window, cx);
        },
    );
}

/// One of them: its profile, who maintains it, and whether it works.
struct One {
    id: String,
}

impl Sheet for One {
    type Read = (Option<Account>, Vec<(String, String)>);
    const FOLLOWS: &'static [&'static str] = &["identity."];

    fn read(&self, _: &Route, _: &App) -> Reading<Self::Read> {
        let id = self.id.clone();
        reading(move |api| {
            let found = kept(api)?;
            let account = found.accounts.into_iter().find(|one| one.id == id);
            Ok((account, found.spaces))
        })
    }
    fn title(&self, read: Option<&Self::Read>, cx: &App) -> SharedString {
        let account = read.and_then(|(account, _)| account.as_ref());
        account.map_or_else(
            || cx.text("agents.shared.title"),
            |account| account.name.clone().into(),
        )
    }
    fn actions(
        board: &Board<Self>,
        (account, spaces): &Self::Read,
        cx: &mut Context<Board<Self>>,
    ) -> Parts {
        let Some(account) = account else {
            return vec![];
        };
        let id = account.id.clone();
        let activity = press("shared-activity", "agents.sa.activity", cx).on_click(cx.listener(
            move |board, _, window, cx| {
                let id = id.clone();
                board.beside(format!("activity {id}"), window, cx, |_, _| {
                    Activity::shared(id)
                });
            },
        ));
        let (account, spaces) = (account.clone(), spaces.clone());
        let edit = press("edit-shared", "agents.own.edit", cx)
            .disabled(board.busy || account.state == "disabled" && !account.can_manage)
            .on_click(cx.listener(move |board, _, window, cx| {
                edit(board, account.clone(), &spaces, window, cx);
            }));
        vec![activity.into_any_element(), edit.into_any_element()]
    }

    fn draw(
        board: &Board<Self>,
        (account, spaces): &Self::Read,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let Some(account) = account else {
            let gone = cx.text("agents.shared.missing");
            return Body::Parts(vec![empty("group", gone, None, cx).into_any_element()]);
        };
        let head = row()
            .gap(px(12.))
            .child(picture(account, 48.))
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .child(SharedString::from(&account.purpose))
                    .child(quiet(unit(account, cx), cx)),
            )
            .child(standing(account, cx));
        let mut parts: Parts = vec![head.into_any_element()];
        if !account.responsible.active {
            let text = cx.text("agents.shared.inactive");
            parts.push(note("warning", text, Tone::Look, cx).into_any_element());
        }
        if let Some(profile) = &account.agent_profile {
            let mut known = vec![(
                cx.text("agents.shared.persona"),
                cx.text(&format!("agents.shared.{}", profile.persona)),
            )];
            if let Some(home) = &profile.home_space {
                let space = spaces.iter().find(|(id, _)| id == home);
                let space = space.map(|(_, name)| name.clone().into());
                let gone = || cx.text("agents.shared.spaceUnavailable");
                known.push((cx.text("agents.shared.space"), space.unwrap_or_else(gone)));
            }
            parts.push(ows_ui::cards::facts(known, cx).into_any_element());
        }
        if account.can_manage {
            parts.push(maintained(board, account, cx));
        }
        if account.can_disable {
            parts.push(turned(board, account, cx));
        }
        Body::Parts(parts)
    }
}

/// An update of an account as it was read. Someone else's change since then is refused, never overwritten.
fn change(account: &Account) -> SharedagentUpdateInput {
    SharedagentUpdateInput {
        id: account.id.clone(),
        expected_version: account.version,
        ..Default::default()
    }
}

fn edit(
    board: &mut Board<One>,
    account: Account,
    spaces: &[(String, String)],
    window: &mut Window,
    cx: &mut Context<Board<One>>,
) {
    let profile = account.agent_profile.clone();
    let persona = profile
        .as_ref()
        .map_or("precise", |profile| profile.persona.as_str());
    let home = profile
        .as_ref()
        .and_then(|profile| profile.home_space.clone())
        .unwrap_or_default();
    let none = (String::new(), cx.text("agents.shared.noSpace").to_string());
    let mut homes = vec![none];
    homes.extend(spaces.iter().cloned());
    if !homes.iter().any(|(id, _)| *id == home) {
        homes.push((
            home.clone(),
            cx.text("agents.shared.spaceUnavailable").into(),
        ));
    }
    let homes: Vec<_> = homes.into_iter().map(Choice::from).collect();
    let form = Form::new(window, cx, |form| {
        form.line("name", "agents.account.name", &account.name)
            .needed();
        form.lines("purpose", "agents.account.purpose", &account.purpose)
            .needed();
        let personas = choices("agents.shared.", PERSONAS, form.app());
        form.pick("persona", "agents.shared.persona", persona, personas);
        if account.can_manage && homes.len() > 1 {
            form.pick("home", "agents.shared.space", &home, homes);
        }
        form.yes("face", "agents.shared.newFace", false);
    });
    let ask = Ask::new(cx.text("agents.shared.profile"), cx.text("agents.save")).width(560.);
    board.ask(
        ask,
        form,
        "agents.shared.saved",
        window,
        cx,
        move |api, given| {
            let face = match &profile {
                Some(profile) if !given.yes("face") => NewFace {
                    shape: profile.face.shape.clone(),
                    color: profile.face.color.clone(),
                    eyes: profile.face.eyes.clone(),
                },
                profile => new_face(profile.as_ref().map(|one| one.face.shape.as_str())),
            };
            api.call::<SharedagentUpdate>(&SharedagentUpdateInput {
                name: Some(given.text("name").trim().to_owned()),
                purpose: Some(given.text("purpose").trim().to_owned()),
                agent_profile: Some(Profile {
                    face,
                    persona: given.text("persona"),
                    home_space: given.some("home"),
                }),
                ..change(&account)
            })
        },
    );
}

/// Who answers for it and who else maintains it.
fn maintained(board: &Board<One>, account: &Account, cx: &mut Context<Board<One>>) -> AnyElement {
    let owner = &account.responsible;
    let handed = account.clone();
    let transfer = press("transfer", "agents.shared.transfer", cx)
        .disabled(board.busy)
        .on_click(cx.listener(move |board, _, window, cx| {
            hand_over(board, handed.clone(), window, cx);
        }));
    let under = [cx.text("agents.shared.owner")];
    let front = person(&owner.id, &owner.name, None, 32., cx).into_any_element();
    let back = vec![transfer.into_any_element()];
    let mut rows = vec![line(Some(front), &owner.name, under, back, cx).into_any_element()];
    for one in account.maintainers.iter().flatten() {
        let input = SharedagentUpdateInput {
            remove_maintainer: Some(one.id.clone()),
            ..change(account)
        };
        let named = [("name", (&one.name).into())];
        let title = cx.text_with("agents.shared.remove", &named);
        let of = [("name", (&account.name).into())];
        let hint = cx.text_with("agents.shared.removeHint", &of);
        let remove = press("remove", "agents.shared.removeAction", cx)
            .disabled(board.busy)
            .on_click(cx.listener(move |board, _, window, cx| {
                let input = input.clone();
                let action = cx.text("agents.shared.removeAction");
                let sure = (title.clone(), hint.clone(), action);
                board.sure(sure, true, "agents.shared.saved", window, cx, move |api| {
                    api.call::<SharedagentUpdate>(&input)
                });
            }))
            .named(format!("remove {}", one.name));
        let under = [cx.text("agents.shared.maintainer")];
        let front = person(&one.id, &one.name, None, 32., cx).into_any_element();
        let back = vec![remove.into_any_element()];
        let row = line(Some(front), &one.name, under, back, cx);
        let id = SharedString::from(&one.id);
        let name = format!("maintainer {}", one.name);
        let row = div().id(id).relative().w_full().child(row).named(name);
        rows.push(row.into_any_element());
    }
    let adding = account.clone();
    let add = press("add-maintainer", "agents.shared.add", cx)
        .disabled(board.busy)
        .on_click(cx.listener(move |board, _, window, cx| {
            add(board, adding.clone(), window, cx);
        }));
    let title = cx.text("agents.shared.people");
    let lead = Some(cx.text("agents.shared.access"));
    block(title, lead, vec![add.into_any_element()], cx)
        .child(lines(rows, cx))
        .into_any_element()
}

fn add(
    board: &mut Board<One>,
    account: Account,
    window: &mut Window,
    cx: &mut Context<Board<One>>,
) {
    let known = account
        .maintainers
        .iter()
        .flatten()
        .map(|one| one.id.clone());
    let known: Vec<_> = known.chain([account.responsible.id.clone()]).collect();
    let form = Form::new(window, cx, |form| {
        form.people("who", "agents.shared.pick", |people| {
            people
                .finds(&["person"], &["directory"])
                .one()
                .without(known)
        })
        .needed();
    });
    let title = cx.text("agents.shared.add");
    let ask = Ask::new(title.clone(), title);
    board.ask(
        ask,
        form,
        "agents.shared.saved",
        window,
        cx,
        move |api, given| {
            api.call::<SharedagentUpdate>(&SharedagentUpdateInput {
                add_maintainer: given.person("who"),
                ..change(&account)
            })
        },
    );
}

/// Hands the account to someone else, after which the person may no longer see it.
fn hand_over(
    board: &mut Board<One>,
    account: Account,
    window: &mut Window,
    cx: &mut Context<Board<One>>,
) {
    let owner = account.responsible.id.clone();
    let form = Form::new(window, cx, |form| {
        form.note("agents.own.transferLead");
        form.people("who", "agents.shared.pick", |people| {
            people
                .finds(&["person"], &["directory"])
                .one()
                .without([owner])
        })
        .needed();
    });
    let title = cx.text("agents.shared.transfer");
    let ask = Ask::new(title.clone(), title);
    board.ask(
        ask,
        form,
        "agents.shared.saved",
        window,
        cx,
        move |api, given| {
            api.call::<SharedagentUpdate>(&SharedagentUpdateInput {
                responsible: given.person("who"),
                ..change(&account)
            })
        },
    );
}

fn turned(board: &Board<One>, account: &Account, cx: &mut Context<Board<One>>) -> AnyElement {
    let active = account.state == "active";
    let id = if active {
        "agents.account.disable"
    } else {
        "agents.account.enable"
    };
    let input = SharedagentUpdateInput {
        state: Some(if active { "disabled" } else { "active" }.into()),
        ..change(account)
    };
    let named = [("name", (&account.name).into())];
    let stops = cx.text_with("agents.shared.stop", &named);
    let turn = press("turn-shared", id, cx)
        .disabled(board.busy || !active && !account.responsible.active)
        .on_click(cx.listener(move |board, _, window, cx| {
            let input = input.clone();
            let work = move |api: &ows_client::Api| api.call::<SharedagentUpdate>(&input);
            if !active {
                return board.act("agents.shared.saved", window, cx, work);
            }
            let label = cx.text(id);
            let sure = (label.clone(), stops.clone(), label);
            board.sure(sure, true, "agents.shared.saved", window, cx, work);
        }));
    let title = cx.text("agents.shared.status");
    block(title, None, vec![turn.into_any_element()], cx).into_any_element()
}
