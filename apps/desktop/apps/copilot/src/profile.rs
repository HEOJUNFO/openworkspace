//! Who the agent is: its name, its persona and its face, out of the workspace's own set of shapes and colors.

use crate::tasks::face;
use gpui::{
    App, AppContext, Context, Entity, IntoElement, ParentElement, SharedString, Styled, Window,
    div, prelude::*, px,
};
use gpui_component::{
    Disableable,
    input::{Input, InputState},
};
use ows_api::copilot::{
    AgentGet, AgentGetInput, AgentUpdate, AgentUpdateInput,
    agent_get::{Agent, Face},
    agent_update::Face as Face2,
};
use ows_ui::{
    Named, Paints, Route, Words,
    board::{Board, Body, Reading, Sheet, press, press_first, reading},
    cards::{Tone, block, note},
    parts::{column, field, heading, quiet, row},
    pick::choice_button,
};
use serde_json::json;

const NAME_MOST: usize = 40;
const PERSONAS: [&str; 6] = ["cheerful", "calm", "playful", "precise", "warm", "direct"];
/// The set of `platform/core/src/agent-face.ts`, in its order.
const SHAPES: [&str; 23] = [
    "controller",
    "barbell",
    "mug",
    "lightbulb",
    "chat-bubble",
    "sprout",
    "watering-can",
    "book",
    "brain",
    "bull",
    "bunny",
    "camera",
    "cat",
    "cloud",
    "egg",
    "ghost",
    "magnifier",
    "paint-brush",
    "palette",
    "rocket",
    "shield",
    "star",
    "witch-hat",
];
const COLORS: [(&str, u32); 11] = [
    ("white", 0xf4f4f4),
    ("brown", 0xa8693f),
    ("red", 0xf2384b),
    ("orange", 0xff6a1a),
    ("amber", 0xf8a01c),
    ("green", 0x1fbf68),
    ("teal", 0x14b3a5),
    ("blue", 0x1f7cf2),
    ("purple", 0x8b5cf6),
    ("pink", 0xec4899),
    ("gray", 0x7a7a7a),
];
const EYES: [(&str, u32); 2] = [("eyesDark", 0x202124), ("eyesLight", 0xffffff)];

fn written(color: u32) -> String {
    format!("#{color:06x}")
}

/// What the person chose and has not saved yet.
struct Draft {
    persona: String,
    face: Face,
}

pub struct Profile {
    name: Entity<InputState>,
    draft: Option<Draft>,
}

impl Profile {
    pub fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let name = cx.new(|cx| InputState::new(window, cx));
        Self { name, draft: None }
    }
    /// The face at random. The clock is random enough for a face.
    fn random(&mut self) {
        let now = std::time::SystemTime::UNIX_EPOCH.elapsed();
        let now = now.map_or(0, |now| now.as_nanos() as usize / 1000);
        if let Some(draft) = &mut self.draft {
            draft.face = Face {
                shape: SHAPES[now % SHAPES.len()].into(),
                color: written(COLORS[now / SHAPES.len() % COLORS.len()].1),
                eyes: written(EYES[0].1),
            };
        }
    }
}

impl Sheet for Profile {
    type Read = Agent;
    const FOLLOWS: &'static [&'static str] = &["copilot.agent."];

    fn read(&self, _: &Route, _: &App) -> Reading<Agent> {
        reading(|api| api.call::<AgentGet>(&AgentGetInput::default()))
    }
    fn title(&self, _: Option<&Agent>, cx: &App) -> SharedString {
        cx.text("copilot.work.settings")
    }

    fn draw(
        board: &Board<Self>,
        agent: &Agent,
        window: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        // The fields begin with what is saved, once it is read.
        let Some(draft) = &board.sheet.draft else {
            let (name, persona, face) = (
                agent.name.clone(),
                agent.persona.clone(),
                agent.face.clone(),
            );
            cx.defer_in(window, move |board, window, cx| {
                if board.sheet.draft.is_none() {
                    board.sheet.draft = Some(Draft { persona, face });
                    let field = board.sheet.name.clone();
                    field.update(cx, |field, cx| field.set_value(name, window, cx));
                }
                cx.notify();
            });
            return Body::Parts(vec![]);
        };
        let shown = Agent {
            face: draft.face.clone(),
            ..agent.clone()
        };
        let head = row().gap(px(20.)).child(face(&shown, "idle", 96.)).child(
            column()
                .flex_1()
                .min_w_0()
                .gap(px(4.))
                .child(heading(whose(agent, cx)))
                .child(quiet(cx.text("copilot.agent.intro"), cx)),
        );
        let suspended = (agent.state == "suspended").then(|| {
            let text = cx.text("copilot.agent.suspended");
            note("warning", text, Tone::Bad, cx).into_any_element()
        });
        let view = cx.entity();
        let personas = PERSONAS.map(|persona| {
            let label = cx.text(&format!("copilot.persona.{persona}"));
            (persona.to_owned(), label)
        });
        let set = view.clone();
        let persona = choice_button(
            "persona",
            &draft.persona,
            personas.into(),
            move |persona, _, cx| {
                set.update(cx, |board, cx| {
                    if let Some(draft) = &mut board.sheet.draft {
                        draft.persona = persona;
                    }
                    cx.notify();
                });
            },
        );
        let shapes = SHAPES.map(|shape| {
            let label = cx.text(&format!("copilot.shape.{shape}"));
            (shape.to_owned(), label)
        });
        let shape = choice_button(
            "shape",
            &draft.face.shape,
            shapes.into(),
            move |shape, _, cx| {
                view.update(cx, |board, cx| {
                    if let Some(draft) = &mut board.sheet.draft {
                        draft.face.shape = shape;
                    }
                    cx.notify();
                });
            },
        );
        let colors = COLORS.map(|(name, color)| {
            let label = cx.text(&format!("copilot.color.{name}"));
            let chosen = draft.face.color.eq_ignore_ascii_case(&written(color));
            swatch(name, color, label, chosen, cx)
                .on_click(cx.listener(move |board, _, _, cx| {
                    if let Some(draft) = &mut board.sheet.draft {
                        draft.face.color = written(color);
                    }
                    cx.notify();
                }))
                .into_any_element()
        });
        let eyes = EYES.map(|(name, color)| {
            let label = cx.text(&format!("copilot.agent.{name}"));
            let chosen = draft.face.eyes.eq_ignore_ascii_case(&written(color));
            swatch(name, color, label, chosen, cx)
                .on_click(cx.listener(move |board, _, _, cx| {
                    if let Some(draft) = &mut board.sheet.draft {
                        draft.face.eyes = written(color);
                    }
                    cx.notify();
                }))
                .into_any_element()
        });
        let random = press("random-face", "copilot.agent.random", cx).on_click(cx.listener(
            |board, _, _, cx| {
                board.sheet.random();
                cx.notify();
            },
        ));
        let first = agent.first_face.clone();
        let reset = press("first-face", "copilot.agent.reset", cx).on_click(cx.listener(
            move |board, _, _, cx| {
                if let Some(draft) = &mut board.sheet.draft {
                    draft.face = first.clone();
                }
                cx.notify();
            },
        ));
        let name = board.sheet.name.read(cx).value();
        let unnamed = name.trim().is_empty() || name.chars().count() > NAME_MOST;
        let version = agent.version;
        let save = press_first("save-agent", "copilot.agent.save", cx)
            .disabled(board.busy || unnamed)
            .on_click(cx.listener(move |board, _, window, cx| save(board, version, window, cx)));
        let about = block(cx.text("copilot.agent.title"), None, vec![], cx)
            .child(field(
                cx.text("copilot.agent.name"),
                div()
                    .relative()
                    .max_w(px(360.))
                    .child(Input::new(&board.sheet.name))
                    .named("name"),
                cx,
            ))
            .child(field(
                cx.text("copilot.agent.persona"),
                row().child(persona),
                cx,
            ));
        let looks = block(
            cx.text("copilot.agent.face"),
            Some(cx.text("copilot.agent.noUpload")),
            vec![random.into_any_element(), reset.into_any_element()],
            cx,
        )
        .child(field(
            cx.text("copilot.agent.shape"),
            row().child(shape),
            cx,
        ))
        .child(field(
            cx.text("copilot.agent.color"),
            row().flex_wrap().gap(px(8.)).children(colors),
            cx,
        ))
        .child(field(
            cx.text("copilot.agent.eyes"),
            row().gap(px(8.)).children(eyes),
            cx,
        ));
        let mut parts = vec![head.into_any_element()];
        parts.extend(suspended);
        parts.push(about.into_any_element());
        parts.push(looks.into_any_element());
        parts.push(row().child(save).into_any_element());
        Body::Parts(parts)
    }
}

/// Its name and its person's. What the server writes of the two is English.
fn whose(agent: &Agent, cx: &App) -> SharedString {
    let person = agent.owner.as_ref().and_then(|owner| owner.name.as_ref());
    let Some(person) = person else {
        return agent.label.clone().into();
    };
    let given = [("agent", (&agent.name).into()), ("person", person.into())];
    cx.text_with("copilot.whose.ownerOf", &given)
}

/// A color to choose, with a ring around the one that is.
fn swatch(
    name: &'static str,
    color: u32,
    label: SharedString,
    chosen: bool,
    cx: &App,
) -> gpui::Stateful<gpui::Div> {
    let paint = cx.paint();
    let ring = if chosen {
        paint.primary
    } else {
        gpui::transparent_black()
    };
    div()
        .id(name)
        .relative()
        .p(px(3.))
        .rounded_full()
        .border_2()
        .border_color(ring)
        .cursor_pointer()
        .tab_index(0)
        .role(gpui::Role::RadioButton)
        .aria_label(label)
        .aria_selected(chosen)
        .child(
            div()
                .size(px(24.))
                .rounded_full()
                .border_1()
                .border_color(paint.outline_variant)
                .bg(gpui::rgb(color)),
        )
        .named(format!("color {name}"))
}

fn save(
    board: &mut Board<Profile>,
    version: i64,
    window: &mut Window,
    cx: &mut Context<Board<Profile>>,
) {
    let Some(draft) = &board.sheet.draft else {
        return;
    };
    let input = AgentUpdateInput {
        name: Some(board.sheet.name.read(cx).value().trim().to_owned()),
        persona: Some(draft.persona.clone()),
        face: Some(Face2 {
            shape: draft.face.shape.clone(),
            color: draft.face.color.clone(),
            eyes: draft.face.eyes.clone(),
        }),
        expected_version: version,
    };
    board.act("copilot.agent.saved", window, cx, move |api| {
        api.call::<AgentUpdate>(&input)?;
        // The page for a new computer offers the agent until the person has said who it is. The agent is saved
        // whether or not this is.
        let step = json!({ "step": "agent" });
        _ = api.call_value("identity.onboarding.step.complete", &step);
        Ok(())
    });
}
