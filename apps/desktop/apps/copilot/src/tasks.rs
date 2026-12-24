//! What the person's agent does on its own: how it stands, what it works on, what it made, and what keeps it from
//! working. The person stops it here, or lets it go on.

use crate::drawn::capability_title;
use gpui::{
    AnyElement, App, Context, FontWeight, IntoElement, ParentElement, SharedString, Styled, Window,
    div, prelude::*, px,
};
use gpui_component::{Disableable, spinner::Spinner};
use ows_api::copilot::{
    AgentGet, AgentGetInput, AgentResume, AgentResumeInput, AgentStatus, AgentStatusInput,
    AgentStatusOutput, AgentStop, AgentStopInput, AgentWake, AgentWakeInput,
    agent_get::Agent,
    agent_wake::{Failure, Resource},
};
use ows_ui::{
    Named, Route, When, Words,
    board::{Board, Body, Reading, Sheet, press, reading},
    cards::{Tone, block, front, line, lines, note, state},
    open,
    parts::{column, empty, heading, quiet, row},
    people::{Face, agent as face_of},
};

pub struct Tasks;

pub struct Standing {
    pub agent: Agent,
    pub status: AgentStatusOutput,
}

/// Where something the agent made is opened.
pub fn place(resource: &Resource) -> Option<Route> {
    match resource.r#type.as_str() {
        "drive.file" => Some(Route::of(["file", &resource.id])),
        "calendar.event" => Some(Route::of(["calendar"])),
        "automation.flow" => Some(Route::of(["flows", "f", &resource.id])),
        _ => None,
    }
}

/// The agent's face, by what it does.
pub fn face(agent: &Agent, state: &str, size: f32) -> impl IntoElement + use<> {
    let face = Face {
        shape: agent.face.shape.clone(),
        color: agent.face.color.clone(),
        eyes: agent.face.eyes.clone(),
    };
    // The picture of an agent that cannot work is an exclamation mark without the face. Who it is has to be seen, and
    // the words beside it say that it cannot.
    let state = if state == "working" { state } else { "idle" };
    face_of(&agent.id, agent.name.clone(), Some(face), state, size)
}

/// Whether the budget of the month holds the work: the workspace says so by a failure, and calls the agent idle.
fn held(status: &AgentStatusOutput) -> bool {
    let month = |failure: &Failure| failure.budget_period.as_deref() == Some("month");
    status.state == "idle" && status.failures.iter().any(month)
}

fn reason(status: &AgentStatusOutput) -> String {
    let reason = match status.stop_source.as_deref() {
        Some("account") => "accountPaused",
        Some("organization") => "organizationStopped",
        _ if held(status) => "monthlyBudget",
        _ => &status.state,
    };
    format!("copilot.work.reason.{reason}")
}

impl Sheet for Tasks {
    type Read = Standing;
    const FOLLOWS: &'static [&'static str] = &["copilot."];

    fn read(&self, _: &Route, _: &App) -> Reading<Standing> {
        // Asking for the agent makes it, for a person who has none yet.
        reading(|api| {
            Ok(Standing {
                agent: api.call::<AgentGet>(&AgentGetInput::default())?,
                status: api.call::<AgentStatus>(&AgentStatusInput::default())?,
            })
        })
    }
    fn title(&self, _: Option<&Standing>, cx: &App) -> SharedString {
        cx.text("copilot.nav.tasks")
    }

    fn draw(
        board: &Board<Self>,
        read: &Standing,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let Standing { agent, status } = read;
        let mut parts = vec![head(board, read, cx)];
        if !status.failures.is_empty() {
            let failures = status.failures.iter();
            let failures = failures.map(|failure| failed_at(failure, &agent.name, cx));
            let failures = lines(failures.collect(), cx);
            let title = cx.text("copilot.work.failures");
            parts.push(
                block(title, None, vec![], cx)
                    .child(failures)
                    .into_any_element(),
            );
        }
        let now = status.current.iter().map(|work| {
            let since = cx.clock().long(work.started_at as i64);
            line(
                Some(Spinner::new().into_any_element()),
                work.prompt.clone(),
                [since.into()],
                vec![],
                cx,
            )
            .into_any_element()
        });
        let now: Vec<_> = now.collect();
        let now = if now.is_empty() {
            quiet(cx.text("copilot.work.nothingNow"), cx)
        } else {
            lines(now, cx)
        };
        let title = cx.text("copilot.work.now");
        parts.push(block(title, None, vec![], cx).child(now).into_any_element());
        if !status.outputs.is_empty() {
            let made = status.outputs.iter().enumerate().map(|(at, output)| {
                let title = capability_title(&output.capability, "", &output.title, cx);
                let place = output.resource.as_ref().and_then(place);
                let open = place.map(|place| {
                    gpui_component::button::Button::new(("open", at))
                        .outline()
                        .label(cx.text("copilot.work.open"))
                        .on_click(move |_, window, cx| open(place.clone(), window, cx))
                        .named(format!("open {at}"))
                        .into_any_element()
                });
                line(
                    Some(front("task_alt", cx)),
                    title,
                    [cx.clock().long(output.at as i64).into()],
                    open.into_iter().collect(),
                    cx,
                )
                .into_any_element()
            });
            let made = lines(made.collect(), cx);
            let title = cx.text("copilot.work.outputs");
            parts.push(
                block(title, None, vec![], cx)
                    .child(made)
                    .into_any_element(),
            );
        }
        Body::Parts(parts)
    }
}

fn head(board: &Board<Tasks>, read: &Standing, cx: &mut Context<Board<Tasks>>) -> AnyElement {
    let Standing { agent, status } = read;
    let name = [("name", (&agent.name).into())];
    let running = !status.current.is_empty() && status.state != "stopped";
    let may_check = status.proactive.on
        && !running
        && !held(status)
        && matches!(status.state.as_str(), "idle" | "outsideHours");
    let stopped_here = match status.stop_source.as_deref() {
        Some(source) => source == "work",
        None => status.stopped_at.is_some(),
    };
    let may_go_on = status.state == "stopped" && stopped_here;
    let paused = status.stop_source.as_deref() == Some("account");
    let standing = if paused { "paused" } else { &status.state };
    let tone = match status.state.as_str() {
        "working" => Tone::Good,
        "stopped" | "outOfBudget" | "suspended" => Tone::Look,
        _ => Tone::Plain,
    };
    let next = status.next_wake.map(|next| {
        let given = [
            ("time", cx.clock().long(next as i64).into()),
            ("zone", (&status.hours.time_zone).into()),
        ];
        quiet(cx.text_with("copilot.work.nextCheck", &given), cx)
    });
    let mut actions: Vec<AnyElement> = vec![];
    if running {
        let stop = press("stop-work", "copilot.work.stop", cx)
            .tooltip(cx.text("copilot.work.stopEffect"))
            .disabled(board.busy)
            .on_click(cx.listener(|board, _, window, cx| {
                board.act("", window, cx, |api| {
                    api.call::<AgentStop>(&AgentStopInput::default())
                });
            }));
        actions.push(stop.into_any_element());
    }
    if may_check {
        let check = press("check-now", "copilot.work.checkNow", cx)
            .disabled(board.busy)
            .on_click(cx.listener(|board, _, window, cx| {
                board.act("", window, cx, |api| {
                    api.call::<AgentWake>(&AgentWakeInput::default())
                });
            }));
        actions.push(check.into_any_element());
    }
    if may_go_on {
        let go_on = press("resume-work", "copilot.work.resume", cx)
            .disabled(board.busy)
            .on_click(cx.listener(|board, _, window, cx| {
                board.act("", window, cx, |api| {
                    api.call::<AgentResume>(&AgentResumeInput::default())
                });
            }));
        actions.push(go_on.into_any_element());
    }
    if paused {
        let agents = press("my-agents", "copilot.work.myAgents", cx)
            .on_click(|_, window, cx| open(Route::of(["agents"]), window, cx));
        actions.push(agents.into_any_element());
    }
    row()
        .w_full()
        .gap(px(16.))
        .child(face(agent, &status.state, 56.))
        .child(
            column()
                .flex_1()
                .min_w_0()
                .gap(px(4.))
                .child(
                    row()
                        .gap(px(10.))
                        .child(heading(agent.name.clone()))
                        .child(state(
                            cx.text(&format!("copilot.work.state.{standing}")),
                            tone,
                            cx,
                        ))
                        .relative()
                        .named(format!("standing {standing}")),
                )
                .child(quiet(cx.text_with(&reason(status), &name), cx))
                .children(next),
        )
        .child(row().flex_none().gap(px(8.)).children(actions))
        .into_any_element()
}

fn failed_at(failure: &Failure, name: &str, cx: &mut Context<Board<Tasks>>) -> AnyElement {
    let month = failure.budget_period.as_deref() == Some("month");
    let kind = if month {
        "monthlyBudget"
    } else {
        &failure.kind
    };
    let subject = failure.subject.clone().unwrap_or_default();
    let given = [("name", name.into()), ("subject", subject.into())];
    let title = cx.text_with(&format!("copilot.work.failure.{kind}"), &given);
    let count = [("count", failure.count.into())];
    let mut under = cx
        .text_with("copilot.work.failureCount", &count)
        .to_string();
    if failure.paused {
        under = format!("{under} \u{b7} {}", cx.text("copilot.work.paused"));
    }
    let action = failure.action.as_ref();
    let told = action.is_some_and(|action| action.kind == "tellAdministrator");
    let told = told.then(|| cx.text("copilot.work.tellAdministrator"));
    let ask = action
        .filter(|action| action.kind == "requestAccess")
        .and_then(|action| action.resource.as_ref())
        .and_then(place);
    let ask = ask.map(|place| {
        press("ask-access", "copilot.work.askAccess", cx)
            .on_click(move |_, window, cx| open(place.clone(), window, cx))
            .into_any_element()
    });
    let lines = [under.into(), told.unwrap_or_default()];
    line(
        Some(front("error", cx)),
        title,
        lines,
        ask.into_iter().collect(),
        cx,
    )
    .into_any_element()
}

/// For a person who has no agent: guests, and members of a workspace without one.
pub fn nobody(cx: &App) -> AnyElement {
    empty("smart_toy", cx.text("copilot.work.proactiveOff"), None, cx).into_any_element()
}

/// A line above the conversations while the agent works on its own.
pub fn summary(status: &AgentStatusOutput, cx: &App) -> Option<AnyElement> {
    let work = status.current.first()?;
    let given = [
        ("name", (&status.agent.name).into()),
        ("work", (&work.prompt).into()),
    ];
    let text = cx.text_with("copilot.work.background", &given);
    let strip = note("progress_activity", text, Tone::Plain, cx)
        .font_weight(FontWeight::MEDIUM)
        .id("work-summary");
    Some(
        div()
            .relative()
            .child(strip.cursor_pointer().on_click(|_, window, cx| {
                open(Route::of(["copilot", "tasks"]), window, cx);
            }))
            .named("work-summary")
            .into_any_element(),
    )
}
