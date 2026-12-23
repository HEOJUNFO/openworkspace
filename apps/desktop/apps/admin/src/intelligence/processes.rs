//! Reporting, Processes: the work that runs through several apps, how long each step of it takes, what the models
//! cost in it, and the calls to them with what is private taken out.

use super::{
    count_at, is_at, list_at, number_at, or_nothing, percent,
    standards::{export, import},
    text_at,
};
use crate::common::*;
use ows_api::models::{
    ProcessDiscover, ProcessDiscoverInput, ProcessList, ProcessListInput, ProcessMap,
    ProcessMapInput, ProcessMapOutput as Map, ProcessSloSet, ProcessSloSetInput,
    ProcessStandardsListImports, ProcessStandardsListImportsInput, TraceGet, TraceGetInput,
    TraceList, TraceListInput, process_slo_set::Slo,
};
use ows_client::api::Answer;

const HOUR: f64 = 3_600_000.;
const STAGES: [&str; 6] = [
    "model_processing",
    "outside_call",
    "waiting_for_person",
    "waiting_for_approval",
    "waiting_for_outside_system",
    "queued",
];
const TRACE_STATES: [&str; 4] = ["done", "fallback_done", "failed", "degraded_rules_only"];

pub struct Processes {
    list: Entity<Records<Value>>,
    traces: Entity<Records<Value>>,
}
pub struct Read {
    pub(super) processes: Vec<Choice>,
    imports: Vec<Value>,
}
fn long(ms: f64) -> String {
    if ms >= HOUR {
        format!("{:.1} h", ms / HOUR)
    } else if ms >= 60_000. {
        format!("{:.1} m", ms / 60_000.)
    } else {
        format!("{:.0} s", ms / 1000.)
    }
}
fn money(amount: f64) -> String {
    if amount.abs() < 0.01 && amount != 0. {
        format!("${amount:.4}")
    } else {
        format!("${amount:.2}")
    }
}
fn slug(process: &Value) -> String {
    text_at(process, "/slug").to_owned()
}
fn all(api: &Api) -> Answer<Vec<Value>> {
    Ok(api.call::<ProcessList>(&ProcessListInput {})?.processes)
}

impl Made for Processes {
    fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let opened = on(cx, |board: &mut Board<Self>, slug: String, window, cx| {
            let marked = Some(slug.clone());
            board
                .sheet
                .list
                .update(cx, |list, cx| list.mark(marked, cx));
            board.beside::<One>(slug.clone(), window, cx, |_, _| One {
                slug,
                department: String::new(),
            });
        });
        let list = cx.new(|cx| {
            Records::<Value>::new(slug, |api, _| Ok(all(api)?.into()), window, cx)
                .column("admin.models.name", |process, _| {
                    text_at(process, "/name").to_owned().into()
                })
                .drawn(|process, cx| {
                    let name = text_at(process, "/name").to_owned();
                    two(name, SharedString::from(slug(process)), cx)
                })
                .column("admin.processes.steps", |process, cx| {
                    let steps = list_at(process, "/steps").len() as i64;
                    let given = [("count", steps.into())];
                    cx.text_with("admin.models.processes.stepsCount", &given)
                })
                .wide(130.)
                .column("admin.models.processes.source", |process, _| {
                    text_at(process, "/sourceKind").to_owned().into()
                })
                .wide(160.)
                .searched("ui.search", window, cx)
                .opens(move |process, window, cx| opened(slug(process), window, cx))
                .says(
                    "account_tree",
                    "admin.processes.none",
                    Some("admin.processes.noneLead"),
                )
        });
        let trace = on(cx, |board: &mut Board<Self>, id: String, window, cx| {
            let input = TraceGetInput { id };
            let work = move |api: &Api| api.call::<TraceGet>(&input);
            board.act_then(window, cx, work, |_, found, window, cx| {
                let title = cx.text("admin.models.processes.traceDetailTitle");
                let trace = found.trace;
                tell(title, 600., move |_, cx| draw_trace(&trace, cx), window, cx);
            });
        });
        let traces = cx.new(|cx| Self::traces(trace, window, cx));
        Self { list, traces }
    }
}
type Opens = std::rc::Rc<dyn Fn(String, &mut Window, &mut App)>;
impl Processes {
    fn traces(
        opens: impl Fn(String, &mut Window, &mut App) + 'static,
        window: &mut Window,
        cx: &mut Context<Records<Value>>,
    ) -> Records<Value> {
        let opens: Opens = std::rc::Rc::new(opens);
        let states = choices("admin.models.processes.traceStatus.", TRACE_STATES, cx);
        let states = all_and("admin.models.processes.tracesAllStatuses", states, cx);
        let departments = Known::of(cx).departments.clone();
        let departments = all_and("admin.models.learning.allDepartments", departments, cx);
        Records::<Value>::new(
            |trace| text_at(trace, "/id").to_owned(),
            |api, query| {
                let input = TraceListInput {
                    status: query.get("status"),
                    department_id: query.get("department"),
                    limit: Some(50),
                    ..Default::default()
                };
                Ok(api.call::<TraceList>(&input)?.traces.into())
            },
            window,
            cx,
        )
        .column("admin.models.processes.traceTime", |trace, cx| {
            when(number_at(trace, "/createdAt"), cx)
        })
        .wide(170.)
        .column("admin.models.learning.useId", |trace, _| {
            text_at(trace, "/useId").to_owned().into()
        })
        .column("admin.models.processes.traceModel", |trace, _| {
            text_at(trace, "/modelId").to_owned().into()
        })
        .wide(170.)
        .column("admin.models.processes.traceLatency", |trace, cx| {
            let given = [("ms", count_at(trace, "/latencyMs").into())];
            cx.text_with("admin.models.processes.traceLatencyValue", &given)
        })
        .wide(100.)
        .column("admin.models.processes.traceCost", |trace, _| {
            money(number_at(trace, "/costUsd").unwrap_or_default()).into()
        })
        .wide(90.)
        .column("admin.models.connections.status", trace_state)
        .drawn(|trace, cx| {
            let tone = match text_at(trace, "/status") {
                "done" => Tone::Good,
                "failed" => Tone::Bad,
                _ => Tone::Look,
            };
            chip_in(trace_state(trace, cx), tone, cx)
        })
        .wide(160.)
        .filtered("status", states)
        .filtered("department", departments)
        .opens(move |trace, window, cx| opens(text_at(trace, "/id").to_owned(), window, cx))
        .says("receipt_long", "admin.processes.noTraces", None)
    }
}
fn trace_state(trace: &Value, cx: &App) -> SharedString {
    let status = text_at(trace, "/status");
    cx.text(&format!("admin.models.processes.traceStatus.{status}"))
}
fn draw_trace(trace: &Value, cx: &App) -> AnyElement {
    let model = format!(
        "{}/{}",
        text_at(trace, "/connectionId"),
        text_at(trace, "/modelId")
    );
    let given = [
        ("model", model.into()),
        ("tokensIn", count_at(trace, "/tokensIn").into()),
        ("tokensOut", count_at(trace, "/tokensOut").into()),
        ("latency", count_at(trace, "/latencyMs").into()),
        (
            "cost",
            money(number_at(trace, "/costUsd").unwrap_or_default()).into(),
        ),
    ];
    let meta = cx.text_with("admin.models.processes.traceMeta", &given);
    let mut told = vec![
        (
            cx.text("admin.models.processes.traceTime"),
            when(number_at(trace, "/createdAt"), cx),
        ),
        (
            cx.text("admin.models.learning.useId"),
            text_at(trace, "/useId").to_owned().into(),
        ),
        (
            cx.text("admin.models.connections.status"),
            trace_state(trace, cx),
        ),
    ];
    if is_at(trace, "/fallbackUsed") {
        let used = cx.text("admin.models.processes.traceFallbackUsed");
        told.push((SharedString::default(), used));
    }
    let mut body = column()
        .gap(px(12.))
        .child(words(meta))
        .child(facts(told, cx));
    if trace.get("redactedIo").is_none_or(Value::is_null) {
        let withheld = cx.text("admin.models.processes.traceIoWithheld");
        return body.child(quiet(withheld, cx)).into_any_element();
    }
    for (label, place) in [
        (
            "admin.models.processes.tracePrompt",
            "/redactedIo/promptSummary",
        ),
        (
            "admin.models.processes.traceOutput",
            "/redactedIo/outputSummary",
        ),
    ] {
        let summary = text_at(trace, place).to_owned();
        if !summary.is_empty() {
            body = body.child(quiet(cx.text(label), cx)).child(words(summary));
        }
    }
    body.into_any_element()
}

impl Sheet for Processes {
    type Read = Read;
    const FOLLOWS: &'static [&'static str] = &["models."];

    fn read(&self, _: &Route, _: &App) -> Reading<Read> {
        reading(|api| {
            let input = ProcessStandardsListImportsInput {
                limit: Some(20),
                ..Default::default()
            };
            let imports = or_nothing(api.call::<ProcessStandardsListImports>(&input))?;
            let processes = all(api)?;
            let processes = processes
                .iter()
                .map(|process| Choice::from((slug(process), text_at(process, "/name").to_owned())));
            Ok(Read {
                processes: processes.collect(),
                imports: imports.imports,
            })
        })
    }
    fn title(&self, _: Option<&Read>, cx: &App) -> SharedString {
        cx.text("admin.page.models.processes")
    }
    fn tabs(&self, _: &Read) -> Vec<(&'static str, &'static str)> {
        vec![
            ("catalog", "admin.models.processes.catalogTitle"),
            ("traces", "admin.processes.traces"),
            ("imports", "admin.models.processes.standards.recentImports"),
        ]
    }
    fn actions(board: &Board<Self>, _: &Read, cx: &mut Context<Board<Self>>) -> Parts {
        match board.tab() {
            "traces" => vec![],
            "imports" => {
                let label = "admin.models.processes.standards.importButton";
                vec![first("import", label, cx, import)]
            }
            _ => {
                let label = "admin.models.processes.standards.exportButton";
                let export = also("export", label, cx, export);
                let find = "admin.models.processes.discover";
                vec![export, first("discover", find, cx, discover)]
            }
        }
    }
    fn draw(
        board: &Board<Self>,
        read: &Read,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        match board.tab() {
            "traces" => filling(
                vec![lead("admin.models.processes.tracesPrivacyHint", cx)],
                board.sheet.traces.clone(),
            ),
            "imports" => Body::Parts(vec![
                lead("admin.models.processes.standards.importHint", cx),
                draw_imports(&read.imports, cx),
            ]),
            _ => filling(
                vec![lead("admin.models.processes.lead", cx)],
                board.sheet.list.clone(),
            ),
        }
    }
    fn again(&mut self, cx: &mut Context<Board<Self>>) {
        self.list.update(cx, |list, cx| list.again(cx));
        self.traces.update(cx, |list, cx| list.again(cx));
    }
}
fn discover(board: &mut Board<Processes>, window: &mut Window, cx: &mut Context<Board<Processes>>) {
    let work = |api: &Api| {
        api.call::<ProcessDiscover>(&ProcessDiscoverInput {
            include_simulated: Some(true),
            limit: None,
        })
    };
    board.act_then(window, cx, work, |board, found, window, cx| {
        let given = [("count", found.discovered_count.into())];
        toast(
            cx.text_with("admin.models.processes.discovered", &given),
            window,
            cx,
        );
        board.touched(cx);
    });
}
fn draw_imports(imports: &[Value], cx: &App) -> AnyElement {
    if imports.is_empty() {
        return quiet(cx.text("admin.processes.noImports"), cx).into_any_element();
    }
    let rows = imports.iter().map(|import| {
        let counts = format!(
            "{} / {} / {}",
            count_at(import, "/caseCount"),
            count_at(import, "/eventCount"),
            count_at(import, "/objectCount")
        );
        let format = text_at(import, "/format");
        let format = cx.text(&format!("admin.models.processes.standards.format.{format}"));
        let imported = match import.get("importedAt") {
            Some(Value::String(written)) => at(written, cx),
            _ => when(number_at(import, "/importedAt"), cx),
        };
        vec![
            words(text_at(import, "/sourceName").to_owned()),
            words(format),
            words(counts),
            words(imported),
        ]
    });
    let columns = [
        ("admin.models.processes.standards.colSource", None),
        ("admin.models.processes.standards.colFormat", None),
        ("admin.models.processes.standards.colSummary", Some(130.)),
        ("admin.models.processes.standards.colImportedAt", Some(170.)),
    ];
    table(heads(&columns, cx), rows.collect(), cx).into_any_element()
}

/// One process: its measures, where its time goes, its steps in their order, and what it is held to.
struct One {
    slug: String,
    department: String,
}
impl Sheet for One {
    type Read = Map;
    const FOLLOWS: &'static [&'static str] = &["models."];

    fn read(&self, _: &Route, _: &App) -> Reading<Map> {
        let input = ProcessMapInput {
            slug: Some(self.slug.clone()),
            department_id: Some(self.department.clone()).filter(|id| !id.is_empty()),
            ..Default::default()
        };
        reading(move |api| api.call::<ProcessMap>(&input))
    }
    fn title(&self, read: Option<&Map>, _: &App) -> SharedString {
        read.map_or_else(
            || self.slug.clone().into(),
            |map| text_at(&map.process, "/name").to_owned().into(),
        )
    }
    fn actions(_: &Board<Self>, _: &Map, cx: &mut Context<Board<Self>>) -> Parts {
        vec![
            also(
                "department",
                "admin.models.processes.filterDepartment",
                cx,
                of_department,
            ),
            also(
                "targets",
                "admin.models.processes.sloTitle",
                cx,
                set_targets,
            ),
        ]
    }
    fn draw(board: &Board<Self>, map: &Map, _: &mut Window, cx: &mut Context<Board<Self>>) -> Body {
        let whom = super::learning::department(Some(&board.sheet.department), cx);
        let mut parts = vec![quiet(whom, cx).into_any_element()];
        if map.suppressed {
            let few = super::learning::too_few(map.minimum_group_size, cx);
            parts.push(words(few));
            return Body::Parts(parts);
        }
        parts.extend(
            map.metrics
                .as_ref()
                .map(|metrics| draw_metrics(map, metrics, cx)),
        );
        parts.extend(draw_stages(map, cx));
        parts.push(draw_steps(map, cx));
        parts.extend(draw_targets(&map.process, cx));
        Body::Parts(parts)
    }
}
fn of_department(board: &mut Board<One>, window: &mut Window, cx: &mut Context<Board<One>>) {
    let all = cx.text("admin.models.learning.allDepartments");
    let mut departments = vec![Choice::from((String::new(), all))];
    departments.extend(Known::of(cx).departments.iter().cloned());
    let now = board.sheet.department.clone();
    let form = Form::new(window, cx, |form| {
        form.pick(
            "department",
            "admin.models.learning.department",
            &now,
            departments,
        );
    });
    let ask = asking("admin.models.processes.filterDepartment", "ui.done", cx);
    let work = |_: &Api, given: &Given| Ok(given.text("department"));
    board.ask_then(ask, form, window, cx, work, |board, department, _, cx| {
        board.sheet.department = department;
        board.again(cx);
    });
}
fn draw_metrics(map: &Map, metrics: &Value, cx: &App) -> AnyElement {
    let given = [
        ("name", text_at(&map.process, "/name").to_owned().into()),
        ("count", map.headcount.into()),
    ];
    let of = |place: &str| number_at(metrics, place).unwrap_or_default();
    let satisfaction = number_at(metrics, "/satisfactionScore");
    let told = [
        ("cycleTime", long(of("/cycleTimeMs"))),
        ("firstPassYield", percent(of("/firstPassYield"))),
        ("overdueShare", percent(of("/overdueShare"))),
        (
            "casesPerPersonWeek",
            of("/casesPerPersonPerWeek").to_string(),
        ),
        ("costPerCase", money(of("/costPerCaseUsd"))),
        (
            "satisfaction",
            satisfaction.map_or_else(|| "\u{2014}".into(), |score| score.to_string()),
        ),
    ];
    let told = told.map(|(label, value)| {
        (
            cx.text(&format!("admin.models.processes.{label}")),
            value.into(),
        )
    });
    let people = cx.text_with("admin.models.learning.cohortPeople", &given);
    column()
        .gap(px(8.))
        .child(quiet(people, cx))
        .child(facts(told.into(), cx))
        .into_any_element()
}
fn draw_stages(map: &Map, cx: &App) -> Option<AnyElement> {
    let mut part = block(
        cx.text("admin.models.processes.stagesHeading"),
        None,
        vec![],
        cx,
    );
    let stages = map
        .stage_breakdown
        .as_ref()
        .filter(|all| count_at(all, "/totalStages") > 0);
    let outcomes = map.graded_outcomes.as_ref();
    let outcomes = outcomes.filter(|all| count_at(all, "/totalOutcomes") > 0);
    if stages.is_none() && outcomes.is_none() {
        return None;
    }
    if let Some(stages) = stages {
        let total = number_at(stages, "/totalDurationMs").unwrap_or_default();
        for class in STAGES {
            let mut classes = list_at(stages, "/stageTimeBreakdown").iter();
            let found = classes.find(|one| text_at(one, "/stageTimeClass") == class);
            let took = found
                .and_then(|one| number_at(one, "/totalDurationMs"))
                .unwrap_or_default();
            if took <= 0. {
                continue;
            }
            let name = cx.text(&format!("admin.models.processes.stage.{class}"));
            part = part.child(share_of(name, took, total, Tone::Plain, cx));
        }
        let failures = [
            ("percent", {
                let rate = number_at(stages, "/llmOpsQuality/aiErrorRate").unwrap_or_default();
                ((rate * 100.).round() as i64).into()
            }),
            (
                "count",
                count_at(stages, "/llmOpsQuality/aiAttributableFailures").into(),
            ),
        ];
        let failures = cx.text_with("admin.models.processes.llmopsErrorRate", &failures);
        let outside = [(
            "count",
            count_at(stages, "/aiOpsRouting/outsideErrorCount").into(),
        )];
        let outside = cx.text_with("admin.models.processes.aiopsOutsideErrors", &outside);
        part = part.child(quiet(format!("{failures} \u{b7} {outside}"), cx));
    }
    if let Some(outcomes) = outcomes {
        let count = |place: &str| count_at(outcomes, place);
        let unknown = number_at(outcomes, "/unknownRate").unwrap_or_default();
        let said = [
            cx.text_with(
                "admin.models.processes.outcomesSucceeded",
                &[("count", count("/succeededCount").into())],
            ),
            cx.text_with(
                "admin.models.processes.outcomesFailed",
                &[("count", count("/failedCount").into())],
            ),
            cx.text_with(
                "admin.models.processes.outcomesUnknown",
                &[
                    ("count", count("/unknownCount").into()),
                    ("percent", ((unknown * 100.).round() as i64).into()),
                ],
            ),
        ];
        part = part.child(quiet(said.join(" \u{b7} "), cx));
    }
    Some(part.into_any_element())
}
/// How much of the whole something took, with its time beside its name.
fn share_of(name: SharedString, took: f64, total: f64, tone: Tone, cx: &App) -> Div {
    column()
        .w_full()
        .gap(px(4.))
        .child(
            row()
                .justify_between()
                .child(div().child(name))
                .child(quiet(long(took), cx)),
        )
        .child(meter(if total > 0. { took / total } else { 0. }, tone, cx))
}
fn draw_steps(map: &Map, cx: &App) -> AnyElement {
    let steps = map.nodes.as_deref().unwrap_or_default();
    let took = |step: &Value| number_at(step, "/avgDurationMs").unwrap_or_default();
    let longest = steps.iter().map(took).fold(0., f64::max);
    let mut part = block(cx.text("admin.models.processes.mapTitle"), None, vec![], cx);
    for (at, step) in steps.iter().enumerate() {
        if at > 0 {
            let paint = cx.paint();
            let arrow = symbol("arrow_downward").text_color(paint.on_surface_variant);
            part = part.child(row().justify_center().child(arrow));
        }
        let slowest = is_at(step, "/isSlowest");
        let mut chips = Vec::new();
        if slowest {
            let label = cx.text("admin.models.processes.slowestBadge");
            chips.push(chip_in(label, Tone::Look, cx));
        }
        let mut about = vec![SharedString::from(text_at(step, "/app").to_owned())];
        if is_at(step, "/hasAi") {
            chips.push(chip_in(
                cx.text("admin.models.processes.aiBadge"),
                Tone::Good,
                cx,
            ));
            let quality = number_at(step, "/qualityScore").unwrap_or(0.95);
            let given = [
                ("calls", count_at(step, "/aiCalls").into()),
                (
                    "cost",
                    money(number_at(step, "/aiCostUsd").unwrap_or_default()).into(),
                ),
                ("quality", ((quality * 100.).round() as i64).into()),
            ];
            about.push(cx.text_with("admin.models.processes.aiTaskSummary", &given));
        }
        let paint = cx.paint();
        let tone = if slowest { Tone::Look } else { Tone::Plain };
        let name = text_at(step, "/name").to_owned().into();
        part = part.child(
            column()
                .w_full()
                .gap(px(6.))
                .p(px(12.))
                .rounded(px(8.))
                .border_1()
                .border_color(paint.outline_variant)
                .child(row().gap(px(6.)).children(chips))
                .child(share_of(name, took(step), longest, tone, cx))
                .child(quiet(about.join(" \u{b7} "), cx)),
        );
    }
    if steps.is_empty() {
        part = part.child(quiet(cx.text("admin.processes.noSteps"), cx));
    }
    part.into_any_element()
}
fn draw_targets(process: &Value, cx: &App) -> Option<AnyElement> {
    let of = |place: &str| number_at(process, place);
    let told = [
        ("firstPassYield", of("/slo/minFirstPassYield").map(percent)),
        ("sloMaxCycleHours", of("/slo/maxCycleTimeMs").map(long)),
        ("overdueShare", of("/slo/maxOverdueShare").map(percent)),
        ("sloMaxCostUsd", of("/slo/maxCostPerCaseUsd").map(money)),
        (
            "satisfaction",
            of("/slo/minSatisfactionScore").map(|score| score.to_string()),
        ),
    ];
    let told = told.into_iter().filter_map(|(label, value)| {
        Some((
            cx.text(&format!("admin.models.processes.{label}")),
            value?.into(),
        ))
    });
    let told: Vec<_> = told.collect();
    if told.is_empty() {
        return None;
    }
    let title = cx.text("admin.models.processes.sloTitle");
    Some(
        block(title, None, vec![], cx)
            .child(facts(told, cx))
            .into_any_element(),
    )
}
fn set_targets(board: &mut Board<One>, window: &mut Window, cx: &mut Context<Board<One>>) {
    let Some(map) = board.read.ready() else {
        return;
    };
    let now = |place: &str| {
        let value = number_at(&map.process, place);
        value.map(|value| value.to_string()).unwrap_or_default()
    };
    let hours = number_at(&map.process, "/slo/maxCycleTimeMs");
    let hours = hours.map(|ms| ((ms / HOUR * 10.).round() / 10.).to_string());
    let form = Form::new(window, cx, |form| {
        let first = now("/slo/minFirstPassYield");
        form.line("yield", "admin.models.processes.firstPassYield", &first)
            .help("admin.processes.share")
            .line(
                "hours",
                "admin.models.processes.sloMaxCycleHours",
                hours.as_deref().unwrap_or_default(),
            )
            .line(
                "overdue",
                "admin.models.processes.overdueShare",
                &now("/slo/maxOverdueShare"),
            )
            .help("admin.processes.share")
            .line(
                "cost",
                "admin.models.processes.sloMaxCostUsd",
                &now("/slo/maxCostPerCaseUsd"),
            )
            .line(
                "satisfaction",
                "admin.models.processes.satisfaction",
                &now("/slo/minSatisfactionScore"),
            );
    });
    let slug = board.sheet.slug.clone();
    let said = "admin.models.processes.sloSaved";
    let ask = asking("admin.models.processes.sloTitle", "ui.save", cx);
    board.ask(ask, form, said, window, cx, move |api, given| {
        let hours = given.number("hours");
        api.call::<ProcessSloSet>(&ProcessSloSetInput {
            process_id: None,
            slug: Some(slug.clone()),
            slo: Slo {
                max_cycle_time_ms: hours.map(|hours| ((hours * HOUR).round() as i64).max(1)),
                min_first_pass_yield: given.number("yield"),
                max_overdue_share: given.number("overdue"),
                max_cost_per_case_usd: given.number("cost"),
                min_satisfaction_score: given.number("satisfaction"),
            },
        })
    });
}
