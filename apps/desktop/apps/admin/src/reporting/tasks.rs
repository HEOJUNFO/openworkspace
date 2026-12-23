//! Reporting, Tasks: the work the workspace does apart from people's requests, and the queues it waits in.

use crate::common::*;
use ows_api::admin::{
    QueueList, QueueListInput, TaskCancel, TaskCancelInput, TaskList, TaskListInput, TaskRetry,
    TaskRetryInput, queue_list::Queue, task_list::Task,
};

pub struct Tasks {
    list: Entity<Records<Task>>,
}

const STATES: [&str; 7] = [
    "queued",
    "waiting",
    "running",
    "retrying",
    "done",
    "failed",
    "cancelled",
];
fn state_text(task: &Task, cx: &App) -> SharedString {
    cx.text(&format!("admin.task.state.{}", task.state))
}
fn is_over(task: &Task) -> bool {
    matches!(task.state.as_str(), "done" | "failed" | "cancelled")
}
fn asker(task: &Task, cx: &App) -> SharedString {
    if task.actor.kind.as_deref() == Some("system") {
        cx.text("admin.audit.system")
    } else {
        task.actor.name.clone().unwrap_or_default().into()
    }
}
fn detail(task: &Task, cx: &App) -> String {
    let error = task.error.as_ref().and_then(|error| error.message.clone());
    let place = task.position.map(|position| {
        let position = [("position", (position + 1).into())];
        cx.text_with("admin.tasks.position", &position).to_string()
    });
    error
        .or(task.waiting_for.clone())
        .or(place)
        .unwrap_or_default()
}

impl Made for Tasks {
    fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let states = choices("admin.task.state.", STATES, cx);
        let cancel = on_one(cx, |board: &mut Board<Self>, task: Task, window, cx| {
            let id = task.id;
            board.act("admin.tasks.cancelled", window, cx, move |api| {
                api.call::<TaskCancel>(&TaskCancelInput { id })
            });
        });
        let retry = on_one(cx, |board: &mut Board<Self>, task: Task, window, cx| {
            let id = task.id;
            board.act("admin.tasks.retried", window, cx, move |api| {
                api.call::<TaskRetry>(&TaskRetryInput { id })
            });
        });
        let every = all_and("admin.tasks.anyState", states, cx);
        let list = cx.new(|cx| {
            Records::<Task>::new(
                |task| task.id.clone(),
                |api, query| {
                    let input = TaskListInput {
                        states: query.get("state").map(|state| vec![state]),
                        limit: Some(200),
                        ..Default::default()
                    };
                    Ok(api.call::<TaskList>(&input)?.into())
                },
                window,
                cx,
            )
            .column("admin.tasks.what", |task, _| task.kind.clone().into())
            .drawn(|task, cx| two(task.kind.clone(), detail(task, cx), cx))
            .column("admin.tasks.state", state_text)
            .drawn(|task, cx| {
                let tone = match task.state.as_str() {
                    "done" => Tone::Good,
                    "failed" => Tone::Bad,
                    "retrying" | "waiting" => Tone::Look,
                    _ => Tone::Plain,
                };
                chip_in(state_text(task, cx), tone, cx)
            })
            .wide(130.)
            .column("admin.audit.who", asker)
            .wide(150.)
            .column("admin.tasks.asked", |task, cx| {
                when(Some(task.created_at), cx)
            })
            .by(|task| task.created_at)
            .wide(170.)
            .column("admin.tasks.attempts", |task, cx| {
                let of = [
                    ("attempts", task.attempts.into()),
                    ("most", task.max_attempts.into()),
                ];
                cx.text_with("admin.tasks.attemptsOf", &of)
            })
            .wide(90.)
            .searched("admin.tasks.search", window, cx)
            .filtered("state", every)
            .act("cancel", "close", "admin.cancel", cancel)
            .may(|task, _| !is_over(task) && task.cancel_requested != Some(true))
            .many()
            .act("retry", "refresh", "admin.tasks.retry", retry)
            .may(|task, _| matches!(task.state.as_str(), "failed" | "cancelled"))
            .many()
            .opens(show)
            .says("checklist", "admin.tasks.none", None)
        });
        Self { list }
    }
}
fn show(task: &Task, window: &mut Window, cx: &mut App) {
    let task = task.clone();
    tell(
        task.kind.clone(),
        560.,
        move |_, cx| {
            let mut rows = vec![
                (cx.text("admin.tasks.state"), state_text(&task, cx)),
                (cx.text("admin.audit.who"), asker(&task, cx)),
                (cx.text("admin.tasks.queue"), task.queue.clone().into()),
                (
                    cx.text("admin.tasks.asked"),
                    when(Some(task.created_at), cx),
                ),
            ];
            let times = [
                ("admin.tasks.started", task.started_at),
                ("admin.tasks.ended", task.ended_at),
                ("admin.tasks.next", task.run_after),
            ];
            for (label, at) in times {
                if at.is_some() {
                    rows.push((cx.text(label), when(at, cx)));
                }
            }
            rows.push((cx.text("admin.audit.task"), task.id.clone().into()));
            let detail = detail(&task, cx);
            let tone = if task.error.is_some() {
                Tone::Bad
            } else {
                Tone::Plain
            };
            column()
                .gap(px(14.))
                .child(facts(rows, cx))
                .children((!detail.is_empty()).then(|| note("info", detail, tone, cx)))
                .into_any_element()
        },
        window,
        cx,
    );
}

impl Sheet for Tasks {
    /// The queues, which only who runs the server may see.
    type Read = Vec<Queue>;

    fn read(&self, _: &Route, cx: &App) -> Reading<Vec<Queue>> {
        let whole = Known::is_deployment(cx);
        reading(move |api| {
            if whole {
                api.call::<QueueList>(&QueueListInput {})
            } else {
                Ok(vec![])
            }
        })
    }
    fn title(&self, _: Option<&Vec<Queue>>, cx: &App) -> SharedString {
        cx.text("admin.tasks.title")
    }
    fn lead(&self, cx: &App) -> Option<SharedString> {
        Some(cx.text("admin.tasks.lead"))
    }
    fn width(&self) -> f32 {
        1080.
    }
    fn tabs(&self, queues: &Vec<Queue>) -> Vec<(&'static str, &'static str)> {
        if queues.is_empty() {
            return vec![];
        }
        vec![
            ("tasks", "admin.tasks.title"),
            ("queues", "admin.tasks.queues"),
        ]
    }
    fn actions(_: &Board<Self>, _: &Vec<Queue>, cx: &mut Context<Board<Self>>) -> Parts {
        vec![also(
            "refresh",
            "admin.reports.refresh",
            cx,
            |board, _, cx| {
                board.again(cx);
                board.touched(cx);
            },
        )]
    }
    fn draw(
        board: &Board<Self>,
        queues: &Vec<Queue>,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        if board.tab() == "queues" {
            Body::Parts(vec![draw_queues(queues, cx)])
        } else {
            filling(vec![], board.sheet.list.clone())
        }
    }
    fn again(&mut self, cx: &mut Context<Board<Self>>) {
        self.list.update(cx, |list, cx| list.again(cx));
    }
}
fn draw_queues(queues: &[Queue], cx: &App) -> AnyElement {
    let titles = vec![
        (cx.text("admin.tasks.queue"), None),
        (cx.text("admin.tasks.waiting"), Some(90.)),
        (cx.text("admin.tasks.running"), Some(90.)),
        (cx.text("admin.tasks.failed"), Some(90.)),
        (cx.text("admin.tasks.limits"), Some(320.)),
    ];
    let rows = queues.iter().map(|one| {
        let count = |state: &str| one.counts[state].as_i64().unwrap_or(0);
        let waiting = count("queued") + count("waiting") + count("retrying");
        let limits = [
            (
                "concurrency",
                one.queue["concurrency"].as_i64().unwrap_or(0).into(),
            ),
            (
                "share",
                one.queue["organizationShare"].as_i64().unwrap_or(0).into(),
            ),
            (
                "waiting",
                one.queue["maxWaiting"].as_i64().unwrap_or(0).into(),
            ),
        ];
        let resting = one.resting_until.map(|_| cx.text("admin.tasks.resting"));
        let name = one.queue["name"].as_str().unwrap_or_default().to_owned();
        vec![
            two(name, resting.unwrap_or_default(), cx),
            words(waiting.to_string()),
            words(count("running").to_string()),
            words(count("failed").to_string()),
            words(cx.text_with("admin.tasks.limitsOf", &limits)),
        ]
    });
    table(titles, rows.collect(), cx).into_any_element()
}
