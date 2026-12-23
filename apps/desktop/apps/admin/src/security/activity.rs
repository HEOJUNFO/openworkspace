//! What an account of a program did: its tasks, and the steps of each with what became of them.

use crate::common::*;
use ows_api::identity::{
    ServiceaccountActivityList, ServiceaccountActivityListInput, SharedagentActivityList,
    SharedagentActivityListInput,
    activity_list::{Step, Task},
};
use std::rc::Rc;

/// Whose doings are asked for: an account the organization gave a program, or an agent that several maintain.
#[derive(Clone)]
pub enum Doer {
    Service(String),
    Shared(String),
}

pub struct Activity {
    name: String,
    tasks: Entity<Records<Task>>,
}
impl Activity {
    pub fn new(
        doer: Doer,
        name: String,
        window: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Self {
        let tasks = cx.new(|cx| {
            Records::<Task>::new(
                |task| task.id.clone(),
                move |api, query| {
                    let (before, limit) = (query.after.clone(), Some(50));
                    let (rows, next) = match &doer {
                        Doer::Service(account) => {
                            let answer = api.call::<ServiceaccountActivityList>(
                                &ServiceaccountActivityListInput {
                                    account: account.clone(),
                                    task: None,
                                    before,
                                    limit,
                                },
                            )?;
                            (answer.tasks, answer.next)
                        }
                        Doer::Shared(account) => {
                            let answer = api.call::<SharedagentActivityList>(
                                &SharedagentActivityListInput {
                                    account: account.clone(),
                                    task: None,
                                    before,
                                    limit,
                                },
                            )?;
                            (answer.tasks, answer.next)
                        }
                    };
                    Ok(Batch { rows, next })
                },
                window,
                cx,
            )
            .column("admin.activity.what", what)
            .drawn(|task, cx| {
                let from = cx.text(&format!("admin.identity.agents.from.{}", task.from.kind));
                let under = format!("{} \u{b7} {from}", when(Some(task.ended_at), cx));
                two(what(task, cx), under, cx)
            })
            .column("admin.identity.sa.state", |task, cx| {
                cx.text(&format!("admin.identity.agents.state.{}", task.state))
            })
            .drawn(|task, cx| outcome(&task.state, cx))
            .wide(90.)
            .opens(|task, window, cx| show(task, window, cx))
            .says("history", "admin.identity.agents.sa.none", None)
        });
        Self { name, tasks }
    }
}
fn outcome(state: &str, cx: &App) -> AnyElement {
    let tone = match state {
        "done" => Tone::Good,
        "refused" | "failed" => Tone::Bad,
        "waiting" => Tone::Look,
        _ => Tone::Plain,
    };
    chip_in(
        cx.text(&format!("admin.identity.agents.state.{state}")),
        tone,
        cx,
    )
}
/// What a task was about: its first step, and how many came after it.
fn what(task: &Task, cx: &App) -> SharedString {
    let first = task.steps.first().map(|step| step.title.clone());
    let first = task.title.clone().or(first).unwrap_or_default();
    match task.steps.len() {
        0 | 1 => first.into(),
        many => cx.text_with(
            "admin.identity.agents.task.andMore",
            &[("what", first.into()), ("count", (many - 1).into())],
        ),
    }
}
fn show(task: &Task, window: &mut Window, cx: &mut App) {
    let task = Rc::new(task.clone());
    tell(
        what(&task, cx),
        640.,
        move |_, cx| {
            let whom = cx.text(&format!("admin.identity.agents.for.{}", task.r#for));
            let rows = vec![
                (
                    cx.text("admin.identity.agents.startedBy"),
                    task.started_by.name.clone().into(),
                ),
                (
                    cx.text("admin.identity.agents.doneBy"),
                    task.agent.name.clone().into(),
                ),
                (cx.text("admin.identity.agents.for"), whom),
                (
                    cx.text("admin.identity.agents.taskId"),
                    task.id.clone().into(),
                ),
            ];
            let steps: Parts = task.steps.iter().map(|step| draw_step(step, cx)).collect();
            column()
                .gap(px(14.))
                .child(facts(rows, cx))
                .child(lines(steps, cx))
                .into_any_element()
        },
        window,
        cx,
    );
}
fn draw_step(step: &Step, cx: &App) -> AnyElement {
    let mut under = vec![when(Some(step.at), cx)];
    if let Some(why) = &step.resolution {
        under.push(cx.text(&format!("admin.identity.agents.step.why.{why}")));
    }
    under.extend(step.reason.clone().map(SharedString::from));
    if let (Some(code), None, None) = (&step.code, &step.resolution, &step.reason) {
        under.push(with("admin.identity.agents.step.code", "code", code, cx));
    }
    if step.attempts > 1 {
        let count = step.attempts as usize;
        under.push(counted("admin.identity.agents.step.attempts", count, cx));
    }
    if let Some(names) = step.recipients.as_ref().filter(|names| !names.is_empty()) {
        under.push(with(
            "admin.identity.agents.step.recipients",
            "names",
            names.join(", "),
            cx,
        ));
    }
    under.extend(step.capability.clone().map(SharedString::from));
    let undone = step.undo.undone_at.is_some();
    let state = outcome(if undone { "undone" } else { &step.outcome }, cx);
    line(None, step.title.clone(), under, vec![state], cx).into_any_element()
}

impl Sheet for Activity {
    type Read = ();

    fn read(&self, _: &Route, _: &App) -> Reading<()> {
        nothing()
    }
    fn title(&self, _: Option<&()>, cx: &App) -> SharedString {
        with(
            "admin.identity.agents.sa.activityOf",
            "name",
            &self.name,
            cx,
        )
    }
    fn draw(board: &Board<Self>, (): &(), _: &mut Window, _: &mut Context<Board<Self>>) -> Body {
        Body::Whole(board.sheet.tasks.clone().into_any_element())
    }
}
