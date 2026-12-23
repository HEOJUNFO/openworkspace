//! Connections for flows, Health: how each service answered of late, and what outside agents did.

use super::services::ServicesForFlows;
use crate::common::*;
use ows_api::automation::{
    HealthConfigureSteward, HealthConfigureStewardInput, HealthProbe, HealthProbeInput,
    HealthResetBreaker, HealthResetBreakerInput, health_configure_steward::OutsideContact,
    health_list::Connection as Health, outside_agents_telemetry_summary::Agent,
};

type Page = Board<ServicesForFlows>;

fn percent(rate: Option<f64>) -> String {
    rate.map_or_else(
        || "\u{2014}".into(),
        |rate| format!("{}%", (rate * 1000.).round() / 10.),
    )
}
fn name_of(health: &Health) -> String {
    let name = health.connection_name.clone();
    name.unwrap_or_else(|| health.connection_id.clone())
}

pub fn draw(board: &Page, all: &[Health], cx: &mut Context<Page>) -> Parts {
    let mut parts = vec![lead("admin.flows.health.lead", cx)];
    if all.is_empty() {
        let none = quiet(cx.text("admin.flows.health.empty"), cx);
        parts.push(none.into_any_element());
    }
    parts.extend(all.iter().map(|health| draw_one(board, health, cx)));
    parts
}
fn draw_one(board: &Page, health: &Health, cx: &mut Context<Page>) -> AnyElement {
    let tone = match health.breaker_state.as_str() {
        "closed" => Tone::Good,
        "open" => Tone::Bad,
        _ => Tone::Look,
    };
    let breaker = format!("admin.flows.health.breaker.{}", health.breaker_state);
    let mut actions = vec![state(cx.text(&breaker), tone, cx).into_any_element()];
    let id = health.connection_id.clone();
    let probe = (id.clone(), name_of(health));
    let label = "admin.flows.health.probeNow";
    actions.push(tool(
        format!("probe {id}"),
        "sync",
        label,
        board,
        cx,
        move |board, window, cx| {
            probe_now(board, &probe.0, probe.1.clone(), window, cx);
        },
    ));
    if health.breaker_state != "closed" {
        let one = (id.clone(), name_of(health));
        let label = "admin.flows.health.resetBreaker";
        actions.push(tool(
            format!("reset {id}"),
            "undo",
            label,
            board,
            cx,
            move |board, window, cx| {
                reset(board, &one.0, one.1.clone(), window, cx);
            },
        ));
    }
    let one = health.clone();
    let label = "admin.services.stewards";
    actions.push(tool(
        format!("stewards {id}"),
        "person",
        label,
        board,
        cx,
        move |board, window, cx| {
            set_stewards(board, &one, window, cx);
        },
    ));
    let failures = [
        ("count", health.consecutive_failures.to_string().into()),
        ("threshold", health.failure_threshold.to_string().into()),
    ];
    let held = health.held_runs_count.to_string();
    let latency = match health.average_latency_ms {
        Some(ms) => with("admin.flows.health.latencyMs", "ms", ms.to_string(), cx),
        None => cx.text("admin.flows.health.latencyNone"),
    };
    let rate = percent(Some(health.error_rate));
    let rate = with("admin.flows.health.errorRate", "percent", rate, cx);
    let credentials = format!("admin.flows.health.cred.{}", health.credential_issue_kind);
    let mut signals = vec![cx.text(&credentials)];
    if health.overdue_callback_count > 0 {
        let count = health.overdue_callback_count.to_string();
        signals.push(with(
            "admin.flows.health.overdueCallbacks",
            "count",
            count,
            cx,
        ));
    }
    if let Some(ms) = health.sync_lag_ms {
        signals.push(with("admin.flows.health.syncLag", "ms", ms.to_string(), cx));
    }
    let stewards = health.stewards.iter().flatten();
    let stewards = stewards.map(|one| one.name.clone().unwrap_or_else(|| one.user_id.clone()));
    let stewards = stewards.collect::<Vec<_>>().join(", ");
    let stewards = if stewards.is_empty() {
        cx.text("admin.flows.health.noSteward")
    } else {
        stewards.into()
    };
    let mut told = vec![
        (
            cx.text("admin.flows.health.breakerCol"),
            format!(
                "{} \u{b7} {}",
                cx.text_with("admin.flows.health.consecutiveFailures", &failures),
                with("admin.flows.health.heldCount", "count", held, cx)
            )
            .into(),
        ),
        (
            cx.text("admin.flows.health.metricsCol"),
            format!("{rate} \u{b7} {latency}").into(),
        ),
        (
            cx.text("admin.flows.health.signalsCol"),
            signals.join(" \u{b7} ").into(),
        ),
        (cx.text("admin.flows.health.stewardsCol"), stewards),
    ];
    if let Some(contact) = &health.outside_contact {
        let contact = [&contact.name, &contact.email, &contact.note];
        let contact = contact
            .into_iter()
            .flatten()
            .cloned()
            .collect::<Vec<_>>()
            .join(" \u{b7} ");
        let only = cx.text("admin.flows.health.manualContactOnly");
        let said = format!("{contact} ({only})").into();
        told.push((cx.text("admin.flows.health.outsideContactCol"), said));
    }
    let mut part = block(name_of(health), None, actions, cx).child(facts(told, cx));
    if let Some(error) = &health.last_error {
        part = part.child(note("error", error.clone(), Tone::Bad, cx));
    }
    if let Some(incident) = health.active_incident_id.clone() {
        let short: String = incident.chars().take(8).collect();
        let label = with("admin.flows.health.incidentLink", "id", short, cx);
        let button = Button::new(SharedString::from(format!("incident {incident}")))
            .link()
            .label(label)
            .on_click(move |_, window, cx| {
                let page = Route::of(["admin", "p", "console.alerts"]);
                open(page.with("incident", &incident), window, cx);
            });
        part = part.child(row().child(button));
    }
    part.into_any_element()
}
fn probe_now(
    board: &mut Page,
    id: &str,
    name: String,
    window: &mut Window,
    cx: &mut Context<Page>,
) {
    let input = HealthProbeInput {
        connection_id: id.to_owned(),
        ..Default::default()
    };
    let work = move |api: &Api| api.call::<HealthProbe>(&input);
    board.act_then(window, cx, work, move |board, answer, window, cx| {
        let said = if answer.ok {
            let given = [
                ("name", name.into()),
                ("resumed", answer.resumed_runs_count.to_string().into()),
            ];
            cx.text_with("admin.flows.health.probeRecovered", &given)
        } else {
            let why = answer.error.unwrap_or_default();
            let failed = with("admin.flows.health.probeFailed", "name", name, cx);
            format!("{failed} {why}").into()
        };
        toast(said, window, cx);
        board.touched(cx);
    });
}
fn reset(board: &mut Page, id: &str, name: String, window: &mut Window, cx: &mut Context<Page>) {
    let input = HealthResetBreakerInput {
        connection_id: id.to_owned(),
        reason: None,
    };
    let work = move |api: &Api| api.call::<HealthResetBreaker>(&input);
    board.act_then(window, cx, work, move |board, answer, window, cx| {
        let given = [
            ("name", name.into()),
            ("resumed", answer.resumed_runs_count.to_string().into()),
        ];
        toast(
            cx.text_with("admin.flows.health.resetDone", &given),
            window,
            cx,
        );
        board.touched(cx);
    });
}
/// Who looks after a connection in the organization, and whom to call at the service.
fn set_stewards(board: &mut Page, health: &Health, window: &mut Window, cx: &mut Context<Page>) {
    let chosen = whom(&health.steward_user_ids, &health.steward_group_ids, cx);
    let contact = health.outside_contact.clone().unwrap_or_default();
    let threshold = health.failure_threshold;
    let form = Form::new(window, cx, |form| {
        let text = |value: &Option<String>| value.clone().unwrap_or_default();
        form.people("who", "admin.flows.health.stewardsCol", |people| {
            people
                .finds(&["person", "group"], &["directory", "group"])
                .having(chosen)
        })
        .heading("admin.flows.health.outsideContactCol")
        .note("admin.flows.health.manualContactOnly")
        .line("name", "admin.flows.mine.name", &text(&contact.name))
        .line("email", "admin.services.email", &text(&contact.email))
        .line("note", "admin.services.note", &text(&contact.note))
        .number("failures", "admin.services.failures", Some(threshold));
    });
    let ask = Ask::new(name_of(health), cx.text("ui.save"));
    let id = health.connection_id.clone();
    board.ask(ask, form, "ui.saved", window, cx, move |api, given| {
        let (people, groups) = people_and_groups(given.people("who"));
        let contact = OutsideContact {
            name: given.some("name"),
            email: given.some("email"),
            note: given.some("note"),
        };
        let any = contact.name.is_some() || contact.email.is_some() || contact.note.is_some();
        api.call::<HealthConfigureSteward>(&HealthConfigureStewardInput {
            connection_id: id.clone(),
            steward_user_ids: Some(people),
            steward_group_ids: Some(groups),
            outside_contact: Some(any.then_some(contact)),
            failure_threshold: given.whole("failures"),
            open_duration_ms: None,
        })
    });
}

pub fn draw_agents(agents: &[Agent], cx: &App) -> Parts {
    let lead = lead("admin.flows.health.telemetryLead", cx);
    if agents.is_empty() {
        let none = quiet(cx.text("admin.flows.health.telemetryEmpty"), cx);
        return vec![lead, none.into_any_element()];
    }
    let columns = [
        ("admin.flows.health.agentCol", None),
        ("admin.flows.health.callsCol", None),
        ("admin.flows.health.outcomesCol", None),
        ("admin.flows.health.feedbackCol", None),
        ("admin.flows.health.usageCol", None),
    ];
    let rows = agents.iter().map(|agent| {
        let telemetry = cx.text(match agent.telemetry_label.as_str() {
            "no internal telemetry" => "admin.flows.health.noInternalTelemetry",
            "otel_genai" => "admin.flows.health.otelGenAi",
            _ => "admin.flows.health.mixedTelemetry",
        });
        let calls = [
            ("ok", agent.ok_count.to_string().into()),
            ("err", agent.error_count.to_string().into()),
            ("refused", agent.refused_count.to_string().into()),
        ];
        let rated = [
            ("pos", agent.positive_feedback_count.to_string().into()),
            ("neg", agent.negative_feedback_count.to_string().into()),
        ];
        let unknown = agent.unknown_outcomes_count.to_string();
        let used = [
            ("input", agent.total_input_tokens.to_string().into()),
            ("output", agent.total_output_tokens.to_string().into()),
        ];
        let used = if agent.telemetry_present_count > 0 {
            cx.text_with("admin.flows.health.tokensSummary", &used)
        } else {
            "\u{2014}".into()
        };
        let cost = if agent.total_cost_usd > 0. {
            format!("${:.4}", agent.total_cost_usd)
        } else {
            String::new()
        };
        let total = agent.total_calls.to_string();
        let confirmed = percent(agent.outcome_success_rate);
        let positive = percent(agent.positive_feedback_rate);
        vec![
            two(agent.agent_id.clone(), telemetry, cx),
            two(
                with("admin.flows.health.totalCalls", "count", total, cx),
                cx.text_with("admin.flows.health.callBreakdown", &calls),
                cx,
            ),
            two(
                with("admin.flows.health.outcomeRate", "percent", confirmed, cx),
                with("admin.flows.health.unknownIsolated", "count", unknown, cx),
                cx,
            ),
            two(
                with("admin.flows.health.feedbackRate", "percent", positive, cx),
                cx.text_with("admin.flows.health.feedbackCounts", &rated),
                cx,
            ),
            two(used, cost, cx),
        ]
    });
    let rows = table(heads(&columns, cx), rows.collect(), cx);
    vec![lead, rows.into_any_element()]
}
