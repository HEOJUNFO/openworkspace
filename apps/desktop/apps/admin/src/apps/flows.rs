//! Flows of the organization: whom each runs as, how its last runs went, and what they cost in time. An administrator
//! can pause one and says why; only its owner turns it on again.

use crate::common::*;
use ows_api::automation::{
    AdminFlowList, AdminFlowListInput, AdminFlowPause, AdminFlowPauseInput, OutcomesSummary,
    OutcomesSummaryInput, OutcomesSummaryOutput as Outcomes, StagesSummary, StagesSummaryInput,
    StagesSummaryOutput as Stages, admin_flow_list::Flow,
};

type Page = Board<Flows>;
const GRADES: [&str; 5] = [
    "sent",
    "accepted",
    "stored",
    "completed_in_business_terms",
    "unknown",
];

pub struct Flows {
    list: Entity<Records<Flow>>,
}
pub struct Read {
    stages: Stages,
    outcomes: Outcomes,
}

fn state_of(flow: &Flow) -> (&'static str, Tone) {
    if flow.enabled {
        ("admin.flows.editor.on", Tone::Good)
    } else if flow.paused.is_some() {
        ("admin.flows.admin.paused", Tone::Look)
    } else {
        ("admin.flows.editor.off", Tone::Plain)
    }
}
/// How long something took, in the largest unit that says it well.
fn took(ms: i64, cx: &App) -> SharedString {
    let (unit, of) = match ms {
        3_600_000.. => ("hours", 3_600_000.),
        60_000.. => ("minutes", 60_000.),
        1000.. => ("seconds", 1000.),
        _ => return with("admin.flowsRun.took.ms", "count", ms.to_string(), cx),
    };
    let count = format!("{:.1}", ms as f64 / of);
    with(&format!("admin.flowsRun.took.{unit}"), "count", count, cx)
}

impl Made for Flows {
    fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let pause = on_one(cx, |board: &mut Page, flow: Flow, window, cx| {
            let form = Form::new(window, cx, |form| {
                form.note("admin.flowsRun.pauseLead").line(
                    "reason",
                    "admin.flows.admin.reason",
                    "",
                );
            });
            let ask = Ask {
                danger: true,
                ..Ask::new(
                    with("admin.flowsRun.pauseTitle", "name", flow.name, cx),
                    cx.text("admin.flows.admin.pause"),
                )
            };
            let id = flow.id;
            board.ask(
                ask,
                form,
                "admin.flowsRun.paused",
                window,
                cx,
                move |api, given| {
                    api.call::<AdminFlowPause>(&AdminFlowPauseInput {
                        id: id.clone(),
                        reason: given.some("reason"),
                    })
                },
            );
        });
        let list = cx.new(|cx| {
            let states = ["on", "paused", "off"].map(|state| {
                let id = match state {
                    "paused" => "admin.flows.admin.paused".to_owned(),
                    _ => format!("admin.flows.editor.{state}"),
                };
                Choice::from((state, cx.text(&id)))
            });
            let states = all_and("admin.flowsRun.allStates", states, cx);
            Records::<Flow>::new(
                |flow| flow.id.clone(),
                |api, query| {
                    let wanted = query.get("state");
                    let all = api.call::<AdminFlowList>(&AdminFlowListInput {})?;
                    let fits = |flow: &Flow| match wanted.as_deref() {
                        Some("on") => flow.enabled,
                        Some("paused") => !flow.enabled && flow.paused.is_some(),
                        Some("off") => !flow.enabled && flow.paused.is_none(),
                        _ => true,
                    };
                    Ok(all.into_iter().filter(fits).collect::<Vec<_>>().into())
                },
                window,
                cx,
            )
            .column("admin.flows.mine.name", |flow, _| flow.name.clone().into())
            .drawn(|flow, cx| {
                let steps = flow.steps.to_string();
                let steps = with("admin.flows.admin.steps", "count", steps, cx);
                two(flow.name.clone(), steps, cx)
            })
            .column("admin.flows.admin.owner", |flow, _| {
                flow.owner.name.clone().into()
            })
            .drawn(|flow, cx| {
                let other = flow.enabled_by.as_ref().filter(|by| by.id != flow.owner.id);
                let under = other.map(|by| with("admin.flows.run.as", "name", by.name.clone(), cx));
                two(flow.owner.name.clone(), under.unwrap_or_default(), cx)
            })
            .wide(180.)
            .column("admin.flows.admin.status", |flow, cx| {
                cx.text(state_of(flow).0)
            })
            .drawn(|flow, cx| {
                let (words, tone) = state_of(flow);
                let paused = flow.paused.as_ref().filter(|_| !flow.enabled);
                let reason = paused.map(|paused| paused.reason.clone());
                column()
                    .items_start()
                    .child(chip_in(cx.text(words), tone, cx))
                    .children(reason.map(|reason| quiet(reason, cx).truncate()))
                    .into_any_element()
            })
            .wide(150.)
            .column("admin.flows.admin.builtFrom", |flow, _| {
                let from = flow.starter.iter().chain(&flow.functions).cloned();
                from.collect::<Vec<_>>().join(", ").into()
            })
            .column("admin.flows.admin.lastRuns", |flow, cx| {
                let run = |state: &str| cx.text(&format!("admin.flows.state.{state}")).to_string();
                let runs = flow.last_runs.iter().map(|one| run(&one.state));
                runs.collect::<Vec<_>>().join(" \u{b7} ").into()
            })
            .searched("ui.search", window, cx)
            .filtered("state", states)
            .act("pause", "pause", "admin.flows.admin.pause", pause)
            .may(|flow, _| flow.enabled)
            .says("account_tree", "admin.flows.admin.empty", None)
        });
        Self { list }
    }
}
impl Sheet for Flows {
    type Read = Read;
    const FOLLOWS: &'static [&'static str] = &["automation."];

    fn read(&self, _: &Route, _: &App) -> Reading<Read> {
        reading(|api| {
            Ok(Read {
                stages: api.call::<StagesSummary>(&StagesSummaryInput::default())?,
                outcomes: api.call::<OutcomesSummary>(&OutcomesSummaryInput::default())?,
            })
        })
    }
    fn title(&self, _: Option<&Read>, cx: &App) -> SharedString {
        cx.text("admin.page.automation.flows")
    }
    fn tabs(&self, _: &Read) -> Vec<(&'static str, &'static str)> {
        vec![
            ("flows", "admin.page.automation.flows"),
            ("times", "admin.flows.stages.heading"),
        ]
    }
    fn actions(board: &Page, _: &Read, cx: &mut Context<Page>) -> Parts {
        if board.tab() != "flows" {
            return vec![];
        }
        let label = "admin.flows.admin.settings";
        vec![also("limits", label, cx, |_, window, cx| {
            go("automation.settings", window, cx);
        })]
    }
    fn draw(board: &Page, read: &Read, _: &mut Window, cx: &mut Context<Page>) -> Body {
        if board.tab() == "times" {
            return Body::Parts(vec![
                lead("admin.flows.stages.lead", cx),
                draw_stages(&read.stages, cx),
                draw_outcomes(&read.outcomes, cx),
            ]);
        }
        filling(
            vec![lead("admin.flows.admin.lead", cx)],
            board.sheet.list.clone(),
        )
    }
    fn again(&mut self, cx: &mut Context<Board<Self>>) {
        self.list.update(cx, |list, cx| list.again(cx));
    }
}
fn draw_stages(stages: &Stages, cx: &App) -> AnyElement {
    let part = block(cx.text("admin.flows.stages.barLabel"), None, vec![], cx);
    if stages.suppressed == Some(true) {
        let count = stages.minimum_group_size.unwrap_or(5).to_string();
        let few = with("admin.flows.stages.suppressed", "count", count, cx);
        return part.child(quiet(few, cx)).into_any_element();
    }
    if stages.total_stages == 0 {
        let none = quiet(cx.text("admin.flows.stages.empty"), cx);
        return part.child(none).into_any_element();
    }
    let rows = stages.stage_time_breakdown.iter().map(|one| {
        let title = cx.text(&format!(
            "admin.flows.stages.class.{}",
            one.stage_time_class
        ));
        let share = div().w(px(180.)).child(meter(one.share, Tone::Good, cx));
        let back = vec![
            share.into_any_element(),
            words(took(one.total_duration_ms, cx)),
        ];
        line(None, title, [], back, cx).into_any_element()
    });
    let part = part.child(lines(rows.collect(), cx));
    let quality = &stages.llm_ops_quality;
    let given = [
        (
            "percent",
            format!("{:.0}", quality.ai_error_rate * 100.).into(),
        ),
        ("count", quality.ai_attributable_failures.to_string().into()),
    ];
    let waited = took(stages.human_waiting.total_human_waiting_ms, cx);
    let outside = stages.ai_ops_routing.outside_error_count.to_string();
    let mut told = vec![
        cx.text_with("admin.flows.stages.llmopsRate", &given),
        with("admin.flows.stages.aiopsErrors", "count", outside, cx),
        with(
            "admin.flows.stages.humanWait",
            "duration",
            waited.to_string(),
            cx,
        ),
    ];
    let failures = stages.failure_breakdown.iter().filter(|one| one.count > 0);
    told.extend(failures.map(|one| {
        let class = cx.text(&format!("admin.flows.stages.failure.{}", one.failure_class));
        format!("{class}: {}", one.count).into()
    }));
    let told = told.into_iter().map(|said| words(said));
    part.children(told).into_any_element()
}
fn draw_outcomes(outcomes: &Outcomes, cx: &App) -> AnyElement {
    let part = block(
        cx.text("admin.flows.stages.outcomesHeading"),
        None,
        vec![],
        cx,
    );
    if outcomes.total_outcomes == 0 {
        let none = quiet(cx.text("admin.flows.stages.outcomesEmpty"), cx);
        return part.child(none).into_any_element();
    }
    let unknown = [
        ("count", outcomes.unknown_count.to_string().into()),
        (
            "percent",
            format!("{:.0}", outcomes.unknown_rate * 100.).into(),
        ),
    ];
    let count = |id: &str, count: i64| words(with(id, "count", count.to_string(), cx));
    let by = &outcomes.by_grade;
    let counts = [
        by.sent,
        by.accepted,
        by.stored,
        by.completed_in_business_terms,
        by.unknown,
    ];
    let grades = GRADES.iter().zip(counts).map(|(grade, count)| {
        let grade = cx.text(&format!("admin.flows.stages.graded.{grade}"));
        (grade, count.to_string().into())
    });
    part.child(count(
        "admin.flows.stages.outcomesSucceeded",
        outcomes.succeeded_count,
    ))
    .child(count(
        "admin.flows.stages.outcomesFailed",
        outcomes.failed_count,
    ))
    .child(words(
        cx.text_with("admin.flows.stages.outcomesUnknown", &unknown),
    ))
    .child(quiet(cx.text("admin.flows.stages.outcomesUnknownHint"), cx))
    .child(facts(grades.collect(), cx))
    .into_any_element()
}
