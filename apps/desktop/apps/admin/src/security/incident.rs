//! An incident: signals that belong together, what the workspace found out about them, and the steps it proposes,
//! none of which it takes before someone agrees.

use super::alerts::{check_state, severity};
use crate::common::*;
use ows_api::admin::{
    IncidentAcknowledge, IncidentAcknowledgeInput, IncidentAssign, IncidentAssignInput,
    IncidentDiagnose, IncidentDiagnoseInput, IncidentDiagnoseOutput, IncidentGet, IncidentGetInput,
    IncidentList, IncidentListInput, IncidentRemediate, IncidentRemediateInput, IncidentResolve,
    IncidentResolveInput,
    incident_diagnose::ProposedPlanItem as Step,
    incident_get::{Incident, RunbookStats},
};

const STATES: [&str; 4] = ["open", "investigating", "mitigated", "resolved"];

fn state_text(incident: &Incident, cx: &App) -> SharedString {
    cx.text(&format!("admin.aiops.state.{}", incident.state))
}
fn state_tone(incident: &Incident) -> Tone {
    match incident.state.as_str() {
        "open" => Tone::Bad,
        "resolved" => Tone::Good,
        _ => Tone::Look,
    }
}

pub fn list<S: Sheet>(
    opened: impl Fn(String, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut Context<Board<S>>,
) -> Entity<Records<Incident>> {
    let acknowledge = on_one(cx, |board: &mut Board<S>, one: Incident, window, cx| {
        board.act("admin.aiops.acknowledgedNotice", window, cx, move |api| {
            let input = IncidentAcknowledgeInput {
                id: one.id,
                note: None,
            };
            api.call::<IncidentAcknowledge>(&input)
        });
    });
    let states = choices("admin.aiops.state.", STATES, cx);
    let states = all_and("admin.aiops.anyState", states, cx);
    let severities = ["p0", "p1", "p2"].map(|value| Choice::from((value, value.to_uppercase())));
    let severities = all_and("admin.aiops.anySeverity", severities, cx);
    cx.new(|cx| {
        Records::<Incident>::new(
            |one| one.id.clone(),
            |api, query| {
                let input = IncidentListInput {
                    state: query.get("state"),
                    severity: query.get("severity"),
                    limit: Some(100),
                    ..Default::default()
                };
                Ok(api.call::<IncidentList>(&input)?.into())
            },
            window,
            cx,
        )
        .column("admin.aiops.incident", |one, _| one.title.clone().into())
        .drawn(|one, cx| {
            let words = one.diagnosis_summary.clone();
            two(
                one.title.clone(),
                words.unwrap_or_else(|| one.component.clone()),
                cx,
            )
        })
        .column("admin.aiops.severity", |one, _| {
            one.severity.to_uppercase().into()
        })
        .drawn(|one, cx| chip_in(one.severity.to_uppercase(), severity(&one.severity), cx))
        .wide(90.)
        .column("admin.aiops.state", state_text)
        .drawn(|one, cx| chip_in(state_text(one, cx), state_tone(one), cx))
        .wide(120.)
        .column("admin.aiops.privilege", |one, _| {
            one.required_privilege.clone().into()
        })
        .wide(200.)
        .column("admin.aiops.updated", |one, cx| {
            when(Some(one.updated_at as f64), cx)
        })
        .by(|one| one.updated_at as f64)
        .wide(170.)
        .filtered("state", states)
        .filtered("severity", severities)
        .act(
            "acknowledge",
            "check",
            "admin.aiops.acknowledge",
            acknowledge,
        )
        .may(|one, _| one.state == "open")
        .opens(move |one, window, cx| opened(one.id.clone(), window, cx))
        .says("warning", "admin.aiops.none", None)
    })
}

/// An incident, beside the list. It is looked into while it is opened, which changes nothing.
pub struct Detail {
    pub id: String,
    /// While everything that acts by itself is held back, no step can be taken either.
    pub stopped: bool,
}
pub struct Whole {
    incident: Incident,
    stats: Option<RunbookStats>,
    diagnosis: Option<IncidentDiagnoseOutput>,
}
impl Sheet for Detail {
    type Read = Whole;
    const FOLLOWS: &'static [&'static str] = &[admin!("incident.")];

    fn read(&self, _: &Route, _: &App) -> Reading<Whole> {
        let id = self.id.clone();
        reading(move |api| {
            let found = api.call::<IncidentGet>(&IncidentGetInput { id: id.clone() })?;
            let diagnosis = api
                .call::<IncidentDiagnose>(&IncidentDiagnoseInput { id })
                .ok();
            Ok(Whole {
                incident: found.incident,
                stats: found.runbook_stats,
                diagnosis,
            })
        })
    }
    fn title(&self, read: Option<&Whole>, _: &App) -> SharedString {
        read.map(|read| read.incident.title.clone().into())
            .unwrap_or_default()
    }
    fn draw(
        board: &Board<Self>,
        read: &Whole,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let mut parts = vec![draw_facts(read, cx), draw_evidence(&read.incident, cx)];
        if let Some(diagnosis) = &read.diagnosis {
            parts.push(draw_diagnosis(diagnosis, cx));
            if !diagnosis.proposed_plan.is_empty() {
                parts.push(draw_plan(&diagnosis.proposed_plan, board.sheet.stopped, cx));
            }
        }
        parts.push(draw_timeline(&read.incident, cx));
        Body::Parts(parts)
    }
}

fn draw_facts(read: &Whole, cx: &mut Context<Board<Detail>>) -> AnyElement {
    let incident = &read.incident;
    let mut rows = vec![
        (
            cx.text("admin.aiops.component"),
            incident.component.clone().into(),
        ),
        (
            cx.text("admin.aiops.privilege"),
            incident.required_privilege.clone().into(),
        ),
        (
            cx.text("admin.aiops.runbook"),
            incident.runbook_skill.clone().into(),
        ),
        (
            cx.text("admin.aiops.updated"),
            when(Some(incident.updated_at as f64), cx),
        ),
    ];
    if let Some(owner) = &incident.owner_user_id {
        rows.push((cx.text("admin.alerts.assignee"), Known::person(owner, cx)));
    }
    if let Some(stats) = &read.stats {
        let counts = [
            ("attempts", stats.attempts.into()),
            ("successes", stats.successes.into()),
            ("failures", stats.failures.into()),
        ];
        let words = cx.text_with("admin.aiops.runbookStatsSummary", &counts);
        rows.push((cx.text("admin.aiops.runbookStats"), words));
    }
    let mut actions = row().flex_wrap().gap(px(8.));
    if incident.state == "open" {
        let id = incident.id.clone();
        let label = "admin.aiops.acknowledge";
        actions = actions.child(first("acknowledge", label, cx, move |board, window, cx| {
            let input = IncidentAcknowledgeInput {
                id: id.clone(),
                note: None,
            };
            board.act("admin.aiops.acknowledgedNotice", window, cx, move |api| {
                api.call::<IncidentAcknowledge>(&input)
            });
        }));
    }
    if incident.state != "resolved" {
        let (id, owner) = (incident.id.clone(), incident.owner_user_id.clone());
        let assign = also(
            "assign",
            "admin.alerts.assign",
            cx,
            move |board, window, cx| {
                let people = Known::colleagues("", cx);
                let form = Form::new(window, cx, |form| {
                    let owner = owner.clone().unwrap_or_default();
                    form.pick("owner", "admin.alerts.assignee", &owner, people)
                        .needed();
                });
                let ask = asking("admin.alerts.assign", "admin.save", cx);
                let id = id.clone();
                board.ask(ask, form, "ui.saved", window, cx, move |api, given| {
                    api.call::<IncidentAssign>(&IncidentAssignInput {
                        id: id.clone(),
                        owner_user_id: given.text("owner"),
                        note: None,
                    })
                });
            },
        );
        let id = incident.id.clone();
        let resolve = also(
            "resolve",
            "admin.aiops.resolve",
            cx,
            move |board, window, cx| {
                let form = Form::new(window, cx, |form| {
                    form.lines("summary", "admin.alerts.resolutionNote", "");
                });
                let ask = asking("admin.aiops.resolve", "admin.aiops.resolve", cx);
                let id = id.clone();
                let said = "admin.aiops.resolvedNotice";
                board.ask(ask, form, said, window, cx, move |api, given| {
                    api.call::<IncidentResolve>(&IncidentResolveInput {
                        id: id.clone(),
                        state: None,
                        summary: given.some("summary"),
                    })
                });
            },
        );
        actions = actions.child(assign).child(resolve);
    }
    column()
        .gap(px(14.))
        .child(
            row()
                .gap(px(6.))
                .child(state(
                    incident.severity.to_uppercase(),
                    severity(&incident.severity),
                    cx,
                ))
                .child(state(state_text(incident, cx), state_tone(incident), cx)),
        )
        .child(facts(rows, cx))
        .child(actions)
        .into_any_element()
}
fn draw_evidence(incident: &Incident, cx: &App) -> AnyElement {
    let title = counted("admin.aiops.evidenceHeading", incident.evidence.len(), cx);
    let evidence = incident.evidence.iter().map(|one| {
        let at = when(Some(one.observed_at as f64), cx);
        let under = [
            one.summary.clone().into(),
            format!("{} \u{b7} {at}", one.source).into(),
        ];
        line(None, one.title.clone(), under, vec![], cx).into_any_element()
    });
    block(title, None, vec![], cx)
        .child(lines(evidence.collect(), cx))
        .into_any_element()
}
fn draw_diagnosis(diagnosis: &IncidentDiagnoseOutput, cx: &App) -> AnyElement {
    let said = diagnosis.incident.diagnosis_summary.clone();
    let without = diagnosis.model_configured == Some(false);
    let causes = diagnosis
        .likely_causes
        .iter()
        .map(|cause| div().child(cause.clone()));
    let checks = diagnosis.read_only_checks.iter().map(|check| {
        let under = [check.summary.clone().into()];
        let back = vec![check_state(&check.status, cx)];
        line(None, check.title.clone(), under, back, cx).into_any_element()
    });
    let checks = checks.collect();
    block(
        cx.text("admin.aiops.diagnosisHeading"),
        said.map(Into::into),
        vec![],
        cx,
    )
    .children(without.then(|| {
        note(
            "info",
            cx.text("admin.aiops.noModelNotice"),
            Tone::Plain,
            cx,
        )
    }))
    .children(causes)
    .child(lines(checks, cx))
    .into_any_element()
}
fn draw_plan(plan: &[Step], stopped: bool, cx: &mut Context<Board<Detail>>) -> AnyElement {
    let steps = plan.iter().map(|step| {
        let (one, name) = (step.clone(), format!("take {}", step.step_id));
        let take = Button::new(SharedString::from(name.clone()))
            .small()
            .outline()
            .disabled(stopped)
            .label(cx.text("admin.aiops.remediate.confirmStep"))
            .on_click(cx.listener(move |board, _, window, cx| {
                let one = one.clone();
                let words = (
                    one.title.clone().into(),
                    one.effect_preview.clone().into(),
                    cx.text("admin.aiops.remediate.confirmStep"),
                );
                let input = IncidentRemediateInput {
                    id: board.sheet.id.clone(),
                    step_id: one.step_id,
                    confirmed: true,
                    ..Default::default()
                };
                let said = "admin.alerts.stepTaken";
                board.sure(words, true, said, window, cx, move |api| {
                    api.call::<IncidentRemediate>(&input)
                });
            }))
            .named(name);
        let check = with(
            "admin.aiops.remediate.verifyLabel",
            "check",
            &step.verify_check,
            cx,
        );
        let under = [step.effect_preview.clone().into(), check];
        line(
            None,
            step.title.clone(),
            under,
            vec![take.into_any_element()],
            cx,
        )
        .into_any_element()
    });
    let steps = steps.collect();
    let held = stopped.then(|| {
        let words = cx.text("admin.aiops.remediate.blockedByStop");
        note("warning", words, Tone::Look, cx)
    });
    let lead = cx.text("admin.aiops.remediationsLead");
    block(
        cx.text("admin.aiops.remediationsHeading"),
        Some(lead),
        vec![],
        cx,
    )
    .children(held)
    .child(lines(steps, cx))
    .into_any_element()
}
/// What happened to it, the newest first, with what every step that was taken came to.
fn draw_timeline(incident: &Incident, cx: &App) -> AnyElement {
    let happened = incident.timeline.iter().rev().map(|one| {
        let at = when(Some(one.at as f64), cx);
        let by = Known::person(&one.actor_id, cx);
        let under = [format!("{by} \u{b7} {at}").into()];
        line(None, one.summary.clone(), under, vec![], cx).into_any_element()
    });
    block(cx.text("admin.alerts.timeline"), None, vec![], cx)
        .child(lines(happened.collect(), cx))
        .into_any_element()
}
