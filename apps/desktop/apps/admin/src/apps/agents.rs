//! Apps, Shared agents: the agents several people maintain together, who answers for each, and what each did.

use crate::{
    common::*,
    security::activity::{Activity, Doer},
};
use ows_api::{
    OrId,
    chat::{ConversationList, ConversationListInput},
    identity::{
        SharedagentCreate, SharedagentCreateInput, SharedagentList, SharedagentListInput,
        SharedagentListOutput, SharedagentUpdate, SharedagentUpdateInput,
        grant_list::User,
        sharedagent_create::{AgentProfile as Profile, Face},
        sharedagent_list::Account as Agent,
    },
};

const STYLES: [&str; 6] = ["cheerful", "calm", "playful", "precise", "warm", "direct"];

pub struct SharedAgents {
    list: Entity<Records<Agent>>,
}
fn face(agent: &Agent, size: f32) -> ows_ui::parts::Avatar {
    let face = agent
        .agent_profile
        .as_ref()
        .map(|profile| ows_ui::people::Face {
            shape: profile.face.shape.clone(),
            color: profile.face.color.clone(),
            eyes: profile.face.eyes.clone(),
        });
    ows_ui::people::agent(&agent.id, agent.name.clone(), face, "idle", size)
}
fn unit(agent: &Agent, cx: &App) -> SharedString {
    match (&agent.department_id, &agent.department_name) {
        (None, _) => cx.text("admin.identity.shared.root"),
        (_, Some(name)) => name.clone().into(),
        _ => cx.text("admin.identity.shared.unavailable"),
    }
}
fn standing(agent: &Agent, cx: &App) -> (SharedString, Tone) {
    if !agent.responsible.active {
        (cx.text("admin.identity.shared.needsOwner"), Tone::Look)
    } else if agent.state == "active" {
        (cx.text("admin.identity.sa.active"), Tone::Good)
    } else {
        (cx.text("admin.identity.sa.disabled"), Tone::Plain)
    }
}

impl Made for SharedAgents {
    fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let opened = on(cx, |board: &mut Board<Self>, id: String, window, cx| {
            open_agent(board, id, window, cx);
        });
        let list = cx.new(|cx| {
            Records::<Agent>::new(
                |agent| agent.id.clone(),
                |api, _| {
                    let answer = api.call::<SharedagentList>(&SharedagentListInput::default())?;
                    Ok(answer.accounts.into())
                },
                window,
                cx,
            )
            .column("admin.identity.sa.name", |one, _| one.name.clone().into())
            .drawn(|one, cx| {
                row()
                    .gap(px(10.))
                    .child(face(one, 30.))
                    .child(two(one.name.clone(), one.purpose.clone(), cx))
                    .into_any_element()
            })
            .column("admin.identity.shared.unit", unit)
            .wide(170.)
            .column("admin.identity.shared.owner", |one, _| {
                one.responsible.name.clone().into()
            })
            .wide(150.)
            .column("admin.identity.shared.status", |one, cx| {
                standing(one, cx).0
            })
            .drawn(|one, cx| {
                let (words, tone) = standing(one, cx);
                chip_in(words, tone, cx)
            })
            .wide(120.)
            .searched("admin.identity.shared.filter", window, cx)
            .opens(move |one, window, cx| opened(one.id.clone(), window, cx))
            .says("smart_toy", "admin.identity.shared.none", None)
            .follows(&["identity."], cx)
        });
        Self { list }
    }
}
fn open_agent(
    board: &mut Board<SharedAgents>,
    id: String,
    window: &mut Window,
    cx: &mut Context<Board<SharedAgents>>,
) {
    board
        .sheet
        .list
        .update(cx, |list, cx| list.mark(Some(id.clone()), cx));
    board.beside::<One>(id.clone(), window, cx, |_, _| One { id });
}

fn styles(cx: &App) -> Vec<Choice> {
    choices("admin.identity.shared.", STYLES, cx)
}
fn create(
    board: &mut Board<SharedAgents>,
    found: &SharedagentListOutput,
    window: &mut Window,
    cx: &mut Context<Board<SharedAgents>>,
) {
    let people = Known::colleagues("", cx);
    let me = Workspace::of(cx).me.user.id.clone();
    let units = found.departments.iter();
    let units: Vec<_> = units
        .map(|unit| Choice::from((unit.id.clone(), unit.name.clone())))
        .collect();
    let whole = found.organization;
    let only = match units.as_slice() {
        [only] if !whole => only.value.clone(),
        _ => String::new(),
    };
    let form = Form::new(window, cx, |form| {
        let styles = styles(form.app());
        form.note("admin.identity.shared.application")
            .line("name", "admin.identity.sa.name", "")
            .needed()
            .lines("purpose", "admin.identity.sa.purpose", "")
            .needed()
            .pick("department", "admin.identity.shared.unit", &only, units);
        if whole {
            form.help("admin.sharedAgents.unit");
        } else {
            form.needed();
        }
        form.pick("person", "admin.identity.shared.owner", &me, people)
            .needed()
            .one("style", "admin.identity.shared.persona", "precise", styles);
    });
    let title = "admin.identity.shared.create";
    let work = |api: &Api, given: &Given| {
        api.call::<SharedagentCreate>(&SharedagentCreateInput {
            name: given.text("name"),
            purpose: given.text("purpose"),
            responsible: given.text("person"),
            department_id: given.some("department"),
            agent_profile: Some(Profile {
                face: new_face(&given.text("name")),
                persona: given.text("style"),
                home_space: None,
            }),
        })
    };
    board.ask_then(
        asking(title, title, cx),
        form,
        window,
        cx,
        work,
        |board, made, window, cx| {
            board.touched(cx);
            toast(cx.text("ui.saved"), window, cx);
            open_agent(board, made.id, window, cx);
        },
    );
}
/// A face that words lead to. The workspace keeps its colors with their sign.
fn new_face(words: &str) -> Face {
    let face = ows_ui::people::first_face(words);
    Face {
        shape: face.shape,
        color: format!("#{}", face.color),
        eyes: format!("#{}", face.eyes),
    }
}

impl Sheet for SharedAgents {
    type Read = SharedagentListOutput;
    const FOLLOWS: &'static [&'static str] = &["identity."];

    fn read(&self, _: &Route, _: &App) -> Reading<SharedagentListOutput> {
        reading(|api| api.call::<SharedagentList>(&SharedagentListInput::default()))
    }
    fn title(&self, _: Option<&SharedagentListOutput>, cx: &App) -> SharedString {
        cx.text("admin.page.identity.sharedagents")
    }
    fn actions(
        _: &Board<Self>,
        found: &SharedagentListOutput,
        cx: &mut Context<Board<Self>>,
    ) -> Parts {
        if !found.organization && found.departments.is_empty() {
            return vec![];
        }
        let found = found.clone();
        vec![first(
            "create",
            "admin.identity.shared.create",
            cx,
            move |board, window, cx| {
                create(board, &found, window, cx);
            },
        )]
    }
    fn draw(
        board: &Board<Self>,
        _: &SharedagentListOutput,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let above = vec![lead("admin.identity.shared.lead", cx)];
        filling(above, board.sheet.list.clone())
    }
    fn went(board: &mut Board<Self>, window: &mut Window, cx: &mut Context<Board<Self>>) {
        if let Some(id) = board.at.part(0).map(str::to_owned)
            && board.is_beside() != Some(id.as_str())
        {
            open_agent(board, id, window, cx);
        }
    }
    fn again(&mut self, cx: &mut Context<Board<Self>>) {
        self.list.update(cx, |list, cx| list.again(cx));
    }
}

/// One of them, beside the list.
struct One {
    id: String,
}
struct Whole {
    agent: Agent,
    spaces: Vec<Choice>,
}
impl Whole {
    fn update(&self) -> SharedagentUpdateInput {
        SharedagentUpdateInput {
            id: self.agent.id.clone(),
            expected_version: self.agent.version,
            ..Default::default()
        }
    }
}
impl Sheet for One {
    type Read = Whole;
    const FOLLOWS: &'static [&'static str] = &["identity."];

    fn read(&self, _: &Route, cx: &App) -> Reading<Whole> {
        let (id, lost) = (self.id.clone(), cx.text("admin.identity.shared.missing"));
        reading(move |api| {
            let answer = api.call::<SharedagentList>(&SharedagentListInput::default())?;
            let agent = answer.accounts.into_iter().find(|agent| agent.id == id);
            let spaces = api.call::<ConversationList>(&ConversationListInput {
                kind: Some("space".into()),
                ..Default::default()
            });
            // Whoever may not see any space of Chat still sees the agent.
            let spaces = spaces.unwrap_or_default().into_iter();
            Ok(Whole {
                agent: agent.ok_or_else(|| gone(lost))?,
                spaces: spaces
                    .filter_map(OrId::whole)
                    .map(|space| Choice::from((space.id, space.name.unwrap_or_default())))
                    .collect(),
            })
        })
    }
    fn title(&self, read: Option<&Whole>, _: &App) -> SharedString {
        read.map(|read| read.agent.name.clone().into())
            .unwrap_or_default()
    }
    fn draw(_: &Board<Self>, read: &Whole, _: &mut Window, cx: &mut Context<Board<Self>>) -> Body {
        let agent = &read.agent;
        let (words, tone) = standing(agent, cx);
        let mut parts: Parts = vec![
            row()
                .gap(px(14.))
                .child(face(agent, 56.))
                .child(
                    div()
                        .flex_1()
                        .child(two(agent.purpose.clone(), unit(agent, cx), cx)),
                )
                .child(state(words, tone, cx))
                .into_any_element(),
        ];
        if !agent.responsible.active {
            let words = cx.text("admin.identity.shared.inactive");
            parts.push(note("warning", words, Tone::Look, cx).into_any_element());
        }
        parts.push(draw_profile(read, cx));
        if agent.can_manage {
            parts.push(draw_people(read, cx));
        }
        parts.push(draw_service(agent, cx));
        Body::Parts(parts)
    }
}

fn draw_profile(read: &Whole, cx: &mut Context<Board<One>>) -> AnyElement {
    let agent = &read.agent;
    let profile = agent.agent_profile.as_ref();
    let style = profile.map_or("precise", |profile| profile.persona.as_str());
    let home = profile.and_then(|profile| profile.home_space.as_ref());
    let home_name = home.map(|id| {
        let space = read.spaces.iter().find(|space| space.value == *id);
        let lost = || cx.text("admin.identity.shared.spaceUnavailable");
        space.map_or_else(lost, |space| space.name.clone())
    });
    let mut actions: Parts = vec![];
    if agent.can_manage || agent.state == "active" {
        let (whole, spaces) = (read.update(), read.spaces.clone());
        let before = agent.clone();
        let new = (read.update(), before.clone());
        actions.push(also(
            "new-face",
            "admin.identity.shared.newFace",
            cx,
            move |board, window, cx| {
                let (mut input, agent) = new.clone();
                let profile = agent.agent_profile;
                let now = cx.clock().now().to_string();
                input.agent_profile = Some(Profile {
                    face: new_face(&now),
                    persona: profile
                        .as_ref()
                        .map_or("precise".into(), |one| one.persona.clone()),
                    home_space: profile.and_then(|one| one.home_space),
                });
                board.act("ui.saved", window, cx, move |api| {
                    api.call::<SharedagentUpdate>(&input)
                });
            },
        ));
        actions.push(also(
            "edit",
            "admin.identity.sa.edit",
            cx,
            move |board, window, cx| {
                edit(board, whole.clone(), &before, &spaces, window, cx);
            },
        ));
    }
    let rows = vec![
        (
            cx.text("admin.identity.sa.purpose"),
            agent.purpose.clone().into(),
        ),
        (
            cx.text("admin.identity.shared.persona"),
            cx.text(&format!("admin.identity.shared.{style}")),
        ),
        (
            cx.text("admin.identity.shared.space"),
            home_name.unwrap_or_default(),
        ),
        (
            cx.text("admin.identity.sa.lastCalled"),
            when(agent.used_at, cx),
        ),
    ];
    block(cx.text("admin.identity.shared.profile"), None, actions, cx)
        .child(facts(rows, cx))
        .into_any_element()
}
fn edit(
    board: &mut Board<One>,
    input: SharedagentUpdateInput,
    before: &Agent,
    spaces: &[Choice],
    window: &mut Window,
    cx: &mut Context<Board<One>>,
) {
    let profile = before.agent_profile.clone();
    let held = profile.as_ref().map(|profile| profile.face.clone());
    let held = held.map_or_else(
        || new_face(&before.id),
        |face| Face {
            shape: face.shape,
            color: face.color,
            eyes: face.eyes,
        },
    );
    let manages = before.can_manage;
    let form = Form::new(window, cx, |form| {
        let styles = styles(form.app());
        let style = profile
            .as_ref()
            .map_or("precise", |profile| profile.persona.as_str());
        let home = profile
            .as_ref()
            .and_then(|profile| profile.home_space.clone());
        form.line("name", "admin.identity.sa.name", &before.name)
            .needed()
            .lines("purpose", "admin.identity.sa.purpose", &before.purpose)
            .needed()
            .one("style", "admin.identity.shared.persona", style, styles);
        if manages {
            let home = home.unwrap_or_default();
            form.pick(
                "space",
                "admin.identity.shared.space",
                &home,
                spaces.to_vec(),
            );
        }
    });
    let ask = asking("admin.identity.shared.profile", "admin.save", cx);
    let kept = profile.and_then(|profile| profile.home_space);
    board.ask(ask, form, "ui.saved", window, cx, move |api, given| {
        let home_space = if manages {
            given.some("space")
        } else {
            kept.clone()
        };
        api.call::<SharedagentUpdate>(&SharedagentUpdateInput {
            name: given.some("name"),
            purpose: given.some("purpose"),
            agent_profile: Some(Profile {
                face: held.clone(),
                persona: given.text("style"),
                home_space,
            }),
            ..input.clone()
        })
    });
}

fn draw_people(read: &Whole, cx: &mut Context<Board<One>>) -> AnyElement {
    let agent = &read.agent;
    let (first, second) = (read.update(), read.update());
    let taken: Vec<_> = agent
        .maintainers
        .iter()
        .flatten()
        .map(|one| one.id.clone())
        .collect();
    let owner = agent.responsible.id.clone();
    let transfer = also(
        "transfer",
        "admin.identity.shared.transfer",
        cx,
        move |board, window, cx| {
            let people = Known::colleagues(&owner, cx);
            ask_person(board, true, people, first.clone(), window, cx);
        },
    );
    let owner = agent.responsible.id.clone();
    let add = also(
        "add",
        "admin.identity.shared.add",
        cx,
        move |board, window, cx| {
            let mut people = Known::colleagues(&owner, cx);
            people.retain(|person| !taken.contains(&person.value));
            ask_person(board, false, people, second.clone(), window, cx);
        },
    );
    let face_of = |id: &str, name: &str, cx: &App| {
        let picture = Known::of(cx)
            .people
            .get(id)
            .and_then(|one| one.picture.clone());
        ows_ui::people::person(id, name.to_owned(), picture, 28., cx).into_any_element()
    };
    let one = &agent.responsible;
    let mut rows: Parts = vec![
        line(
            Some(face_of(&one.id, &one.name, cx)),
            one.name.clone(),
            [cx.text("admin.identity.shared.owner")],
            vec![transfer],
            cx,
        )
        .into_any_element(),
    ];
    for one in agent.maintainers.iter().flatten() {
        let (person, input) = (one.clone(), read.update());
        let leave = Button::new(SharedString::from(format!("remove {}", one.id)))
            .outline()
            .small()
            .label(cx.text("admin.identity.shared.removeAction"))
            .on_click(cx.listener(move |board, _, window, cx| {
                remove_person(board, person.clone(), input.clone(), window, cx);
            }))
            .named(format!("remove {}", one.name));
        rows.push(
            line(
                Some(face_of(&one.id, &one.name, cx)),
                one.name.clone(),
                [cx.text("admin.identity.shared.maintainer")],
                vec![leave.into_any_element()],
                cx,
            )
            .into_any_element(),
        );
    }
    let words = cx.text("admin.identity.shared.access");
    block(
        cx.text("admin.identity.shared.people"),
        Some(words),
        vec![add],
        cx,
    )
    .child(lines(rows, cx))
    .into_any_element()
}
fn ask_person(
    board: &mut Board<One>,
    transfers: bool,
    people: Vec<Choice>,
    input: SharedagentUpdateInput,
    window: &mut Window,
    cx: &mut Context<Board<One>>,
) {
    let title = if transfers {
        "admin.identity.shared.transfer"
    } else {
        "admin.identity.shared.add"
    };
    let form = Form::new(window, cx, |form| {
        if transfers {
            form.note("admin.sharedAgents.transfer");
        }
        form.pick("person", "admin.identity.shared.pick", "", people)
            .needed();
    });
    board.ask(
        asking(title, title, cx),
        form,
        "ui.saved",
        window,
        cx,
        move |api, given| {
            let person = given.some("person");
            let mut input = input.clone();
            if transfers {
                input.responsible = person;
            } else {
                input.add_maintainer = person;
            }
            api.call::<SharedagentUpdate>(&input)
        },
    );
}
fn remove_person(
    board: &mut Board<One>,
    person: User,
    input: SharedagentUpdateInput,
    window: &mut Window,
    cx: &mut Context<Board<One>>,
) {
    let words = (
        with("admin.identity.shared.remove", "name", &person.name, cx),
        cx.text("admin.identity.shared.removeHint"),
        cx.text("admin.identity.shared.removeAction"),
    );
    board.sure(words, true, "ui.saved", window, cx, move |api| {
        api.call::<SharedagentUpdate>(&SharedagentUpdateInput {
            remove_maintainer: Some(person.id.clone()),
            ..input.clone()
        })
    });
}

fn draw_service(agent: &Agent, cx: &mut Context<Board<One>>) -> AnyElement {
    let (id, name) = (agent.id.clone(), agent.name.clone());
    let mut actions: Parts = vec![also(
        "activity",
        "admin.identity.agents.sa.activity",
        cx,
        move |board, window, cx| {
            let doer = Doer::Shared(id.clone());
            let name = name.clone();
            board.beside::<Activity>(id.clone(), window, cx, move |window, cx| {
                Activity::new(doer, name, window, cx)
            });
        },
    )];
    if agent.can_disable {
        let one = agent.clone();
        let stops = agent.state == "active";
        let label = if stops {
            "admin.identity.sa.disable"
        } else {
            "admin.identity.sa.enable"
        };
        actions.push(also("turn", label, cx, move |board, window, cx| {
            let one = one.clone();
            let name = one.name.clone();
            let work = move |api: &Api| {
                api.call::<SharedagentUpdate>(&SharedagentUpdateInput {
                    id: one.id.clone(),
                    expected_version: one.version,
                    state: Some(if stops { "disabled" } else { "active" }.into()),
                    ..Default::default()
                })
            };
            if !stops {
                return board.act("ui.saved", window, cx, work);
            }
            let words = (
                cx.text("admin.identity.sa.disable"),
                with("admin.identity.shared.stop", "name", &name, cx),
                cx.text("admin.identity.sa.disable"),
            );
            board.sure(words, true, "ui.saved", window, cx, work);
        }));
    }
    let (words, _) = standing(agent, cx);
    block(
        cx.text("admin.identity.shared.status"),
        Some(words),
        actions,
        cx,
    )
    .into_any_element()
}
