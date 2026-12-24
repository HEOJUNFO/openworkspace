//! Security, Alert center: what the workspace noticed by itself. Alerts of security, incidents that several signals
//! were put together to, the daily patrol, and the stop that holds back every program that acts on its own.

use super::incident::{self, Detail};
use crate::common::*;
use ows_api::admin::{
    AlertEvaluate, AlertEvaluateInput, AlertList, AlertListInput, AlertUpdate, AlertUpdateInput,
    EmergencystopActivate, EmergencystopActivateInput, EmergencystopGet, EmergencystopGetInput,
    EmergencystopGetOutput, EmergencystopLift, EmergencystopLiftInput, PatrolList, PatrolListInput,
    PatrolRun, PatrolRunInput,
    alert_get::{Alert, AuditFilter},
    incident_get::Incident,
    patrol_list::Patrol,
};

const STATES: [&str; 4] = ["open", "acknowledged", "resolved", "dismissed"];
const SEVERITIES: [&str; 4] = ["low", "medium", "high", "critical"];
const KINDS: [&str; 6] = [
    "brute_force_signin",
    "saml_sso_failure",
    "admin_privilege_granted",
    "untrusted_domain_sharing_refused",
    "mass_download",
    "data_export_requested",
];

pub struct Alerts {
    alerts: Entity<Records<Alert>>,
    pub incidents: Entity<Records<Incident>>,
}
/// What only some of those who open the page may read is left out for the others.
pub struct Now {
    stop: Option<EmergencystopGetOutput>,
    patrols: Vec<Patrol>,
}

pub fn severity(value: &str) -> Tone {
    match value {
        "critical" | "high" | "p0" | "p1" => Tone::Bad,
        "medium" | "p2" => Tone::Look,
        _ => Tone::Plain,
    }
}
fn severity_text(value: &str, cx: &App) -> SharedString {
    cx.text(&format!("admin.alerts.severity.{value}"))
}
fn kind_text(value: &str, cx: &App) -> SharedString {
    cx.text(&format!("admin.alerts.kind.{value}"))
}
fn state_text(value: &str, cx: &App) -> SharedString {
    cx.text(&format!("admin.alerts.status.{value}"))
}
fn state_tone(value: &str) -> Tone {
    match value {
        "open" => Tone::Bad,
        "acknowledged" => Tone::Look,
        "resolved" => Tone::Good,
        _ => Tone::Plain,
    }
}

impl Made for Alerts {
    fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let opened = on(cx, |board: &mut Board<Self>, alert: Alert, window, cx| {
            let list = &board.sheet.alerts;
            list.update(cx, |list, cx| list.mark(Some(alert.id.clone()), cx));
            board.beside::<One>(alert.id.clone(), window, cx, |_, _| One { alert });
        });
        let look = on(cx, open_incident);
        let states = choices("admin.alerts.status.", STATES, cx);
        let states = all_and("admin.alerts.anyStatus", states, cx);
        let severities = choices("admin.alerts.severity.", SEVERITIES, cx);
        let severities = all_and("admin.alerts.anySeverity", severities, cx);
        let kinds = choices("admin.alerts.kind.", KINDS, cx);
        let kinds = all_and("admin.alerts.anyKind", kinds, cx);
        let alerts = cx.new(|cx| {
            Records::<Alert>::new(
                |alert| alert.id.clone(),
                |api, query| {
                    let input = AlertListInput {
                        status: query.get("status"),
                        severity: query.get("severity"),
                        kind: query.get("kind"),
                        limit: Some(100),
                        ..Default::default()
                    };
                    Ok(api.call::<AlertList>(&input)?.into())
                },
                window,
                cx,
            )
            .column("admin.alerts.alert", |alert, _| alert.title.clone().into())
            .drawn(|alert, cx| two(alert.title.clone(), alert.summary.clone(), cx))
            .column("admin.alerts.severity", |alert, cx| {
                severity_text(&alert.severity, cx)
            })
            .drawn(|alert, cx| {
                let words = severity_text(&alert.severity, cx);
                chip_in(words, severity(&alert.severity), cx)
            })
            .wide(110.)
            .column("admin.alerts.status", |alert, cx| {
                state_text(&alert.status, cx)
            })
            .drawn(|alert, cx| {
                chip_in(state_text(&alert.status, cx), state_tone(&alert.status), cx)
            })
            .wide(120.)
            .column("admin.alerts.events", |alert, _| {
                alert.event_count.to_string().into()
            })
            .by(|alert| alert.event_count as f64)
            .wide(80.)
            .column("admin.alerts.lastSeen", |alert, cx| {
                when(Some(alert.last_seen_at), cx)
            })
            .by(|alert| alert.last_seen_at)
            .wide(170.)
            .filtered("status", states)
            .filtered("severity", severities)
            .filtered("kind", kinds)
            .opens(move |alert, window, cx| opened(alert.clone(), window, cx))
            .says("shield", "admin.alerts.none", None)
        });
        let incidents = incident::list(move |id, window, cx| look(id, window, cx), window, cx);
        Self { alerts, incidents }
    }
}

fn open_incident(
    board: &mut Board<Alerts>,
    id: String,
    window: &mut Window,
    cx: &mut Context<Board<Alerts>>,
) {
    board
        .sheet
        .incidents
        .update(cx, |list, cx| list.mark(Some(id.clone()), cx));
    let stopped = board.read.ready().and_then(|now| now.stop.as_ref());
    let stopped = stopped.is_some_and(|stop| stop.active);
    board.beside::<Detail>(id.clone(), window, cx, |_, _| Detail { id, stopped });
}

impl Sheet for Alerts {
    type Read = Now;
    const FOLLOWS: &'static [&'static str] = &[admin!("alert."), admin!("incident.")];

    fn read(&self, _: &Route, _: &App) -> Reading<Now> {
        reading(|api| {
            Ok(Now {
                stop: api.call::<EmergencystopGet>(&EmergencystopGetInput {}).ok(),
                patrols: api
                    .call::<PatrolList>(&PatrolListInput { limit: Some(10) })
                    .unwrap_or_default(),
            })
        })
    }
    fn title(&self, _: Option<&Now>, cx: &App) -> SharedString {
        cx.text("admin.alerts.title")
    }
    fn lead(&self, cx: &App) -> Option<SharedString> {
        Some(cx.text("admin.alerts.lead"))
    }
    fn width(&self) -> f32 {
        1080.
    }
    fn tabs(&self, now: &Now) -> Vec<(&'static str, &'static str)> {
        let mut tabs = vec![
            ("alerts", "admin.alerts.securityHeading"),
            ("incidents", "admin.alerts.incidents"),
            ("patrol", "admin.aiops.patrol.latestTitle"),
        ];
        if now.stop.is_some() {
            tabs.push(("stop", "admin.alerts.stop"));
        }
        tabs
    }
    fn actions(board: &Board<Self>, _: &Now, cx: &mut Context<Board<Self>>) -> Parts {
        match board.tab() {
            "alerts" => {
                vec![first(
                    "evaluate",
                    "admin.alerts.evaluate",
                    cx,
                    |board, window, cx| {
                        let input = AlertEvaluateInput {
                            window_minutes: Some(60),
                        };
                        let work = move |api: &Api| api.call::<AlertEvaluate>(&input);
                        board.act_then(window, cx, work, |_, answer, window, cx| {
                            let counts = [
                                ("count", answer.raised.len().into()),
                                ("open", answer.total_open.into()),
                            ];
                            let said = cx.text_with("admin.alerts.evaluatedNotice", &counts);
                            toast(said, window, cx);
                        });
                    },
                )]
            }
            "patrol" => vec![first("patrol", "admin.aiops.patrol.run", cx, run_patrol)],
            _ => vec![],
        }
    }
    fn draw(board: &Board<Self>, now: &Now, _: &mut Window, cx: &mut Context<Board<Self>>) -> Body {
        let stopped = now.stop.as_ref().filter(|stop| stop.active);
        let mut above: Parts = vec![];
        if let Some(stop) = stopped.filter(|_| board.tab() != "stop") {
            let reason = reason(stop, cx);
            let words = with(
                "admin.aiops.emergencyStop.activeSummary",
                "reason",
                reason,
                cx,
            );
            above.push(note("warning", words, Tone::Bad, cx).into_any_element());
        }
        match board.tab() {
            "incidents" => {
                above.push(lead("admin.aiops.sectionLead", cx));
                filling(above, board.sheet.incidents.clone())
            }
            "patrol" => {
                above.extend(draw_patrol(now.patrols.first(), cx));
                Body::Parts(above)
            }
            "stop" => {
                above.extend(now.stop.as_ref().map(|stop| draw_stop(stop, cx)));
                Body::Parts(above)
            }
            _ => filling(above, board.sheet.alerts.clone()),
        }
    }
    /// A link names an incident.
    fn went(board: &mut Board<Self>, window: &mut Window, cx: &mut Context<Board<Self>>) {
        let asked = board.at.get("incident").map(str::to_owned);
        if let Some(id) = asked {
            board.at = Route::of(["incidents"]);
            open_incident(board, id, window, cx);
        }
    }
    fn again(&mut self, cx: &mut Context<Board<Self>>) {
        self.alerts.update(cx, |list, cx| list.again(cx));
        self.incidents.update(cx, |list, cx| list.again(cx));
    }
}

fn run_patrol(board: &mut Board<Alerts>, window: &mut Window, cx: &mut Context<Board<Alerts>>) {
    let work = |api: &Api| api.call::<PatrolRun>(&PatrolRunInput::default());
    board.act_then(window, cx, work, |_, run, window, cx| {
        let said = if run.status == "paused_emergency_stop" {
            cx.text("admin.aiops.patrol.pausedNotice")
        } else {
            let counts = [
                ("count", run.incidents_opened.into()),
                ("predictions", run.predictions.len().into()),
            ];
            cx.text_with("admin.aiops.patrol.ranNotice", &counts)
        };
        toast(said, window, cx);
    });
}
/// How a check came out, in the words both kinds of check have.
pub fn check_state(status: &str, cx: &App) -> AnyElement {
    let (id, tone) = match status {
        "fail" | "critical" => ("fail", Tone::Bad),
        "warn" | "warning" => ("warn", Tone::Look),
        "skipped" => ("skipped", Tone::Plain),
        _ => ("ok", Tone::Good),
    };
    state(cx.text(&format!("admin.aiops.check.{id}")), tone, cx).into_any_element()
}
fn draw_patrol(patrol: Option<&Patrol>, cx: &App) -> Parts {
    let Some(patrol) = patrol else {
        return vec![lead("admin.alerts.noPatrol", cx)];
    };
    let tone = match patrol.status.as_str() {
        "completed" | "done" | "ok" => Tone::Good,
        _ => Tone::Look,
    };
    let status = cx.text(&format!("admin.aiops.patrol.status.{}", patrol.status));
    let predictions = patrol.predictions.iter().map(|one| {
        let under = format!("{} \u{b7} {}", one.projected_at, one.required_privilege);
        let back = state(one.severity.to_uppercase(), severity(&one.severity), cx);
        let under = [under.into()];
        line(
            None,
            one.summary.clone(),
            under,
            vec![back.into_any_element()],
            cx,
        )
        .into_any_element()
    });
    let predictions: Parts = predictions.collect();
    let checks = patrol.checks.iter().map(|check| {
        let under = [check.summary.clone().into()];
        let back = vec![check_state(&check.status, cx)];
        line(None, check.title.clone(), under, back, cx).into_any_element()
    });
    let checks = checks.collect();
    let mut parts = vec![
        row()
            .gap(px(10.))
            .child(state(status, tone, cx))
            .child(quiet(when(Some(patrol.ran_at as f64), cx), cx))
            .into_any_element(),
    ];
    if !predictions.is_empty() {
        parts.push(
            block(cx.text("admin.alerts.predictions"), None, vec![], cx)
                .child(lines(predictions, cx))
                .into_any_element(),
        );
    }
    parts.push(
        block(cx.text("admin.alerts.checks"), None, vec![], cx)
            .child(lines(checks, cx))
            .into_any_element(),
    );
    parts
}

fn reason(stop: &EmergencystopGetOutput, cx: &App) -> SharedString {
    let reason = stop.reason.clone().filter(|reason| !reason.is_empty());
    reason.map_or_else(|| cx.text("admin.aiops.emergencyStop.noReason"), Into::into)
}
/// The stop holds everywhere at once. Turning it on asks for the reason, which everyone who is held back reads.
fn draw_stop(stop: &EmergencystopGetOutput, cx: &mut Context<Board<Alerts>>) -> AnyElement {
    let may =
        Known::may(admin!("emergencystop.manage"), cx) || Known::may(admin!("security.manage"), cx);
    let mut actions: Parts = vec![];
    if may && stop.active {
        actions.push(also(
            "lift",
            "admin.aiops.emergencyStop.lift",
            cx,
            |board, window, cx| {
                let words = (
                    cx.text("admin.aiops.emergencyStop.lift"),
                    cx.text("admin.alerts.liftLead"),
                    cx.text("admin.aiops.emergencyStop.lift"),
                );
                let said = "admin.aiops.emergencyStop.liftedNotice";
                board.sure(words, false, said, window, cx, |api| {
                    api.call::<EmergencystopLift>(&EmergencystopLiftInput::default())
                });
            },
        ));
    } else if may {
        let label = "admin.aiops.emergencyStop.activate";
        actions.push(also("stop-all", label, cx, |board, window, cx| {
            let form = Form::new(window, cx, |form| {
                form.note("admin.aiops.emergencyStop.dialogLead")
                    .lines("reason", "admin.aiops.emergencyStop.reasonLabel", "")
                    .needed();
            });
            let title = cx.text("admin.aiops.emergencyStop.title");
            let ask = asking_twice(title, "admin.aiops.emergencyStop.confirmActivate", cx);
            let said = "admin.aiops.emergencyStop.activatedNotice";
            board.ask(ask, form, said, window, cx, |api, given| {
                let reason = given.text("reason");
                api.call::<EmergencystopActivate>(&EmergencystopActivateInput { reason })
            });
        }));
    }
    let (words, tone) = if stop.active {
        ("admin.aiops.emergencyStop.activeBadge", Tone::Bad)
    } else {
        ("admin.aiops.emergencyStop.inactiveBadge", Tone::Plain)
    };
    let title = cx.text("admin.aiops.emergencyStop.title");
    let lead = cx.text("admin.aiops.emergencyStop.lead");
    let since = stop.activated_at.map(|at| {
        let time = when(Some(at as f64), cx).to_string();
        quiet(
            with("admin.aiops.emergencyStop.activatedAt", "time", time, cx),
            cx,
        )
    });
    let hint = (!may).then(|| quiet(cx.text("admin.aiops.emergencyStop.restrictedHint"), cx));
    block(title, Some(lead), actions, cx)
        .child(chip_in(cx.text(words), tone, cx))
        .children(stop.active.then(|| div().child(reason(stop, cx))))
        .children(since.filter(|_| stop.active))
        .children(hint)
        .into_any_element()
}

/// An alert, beside the list: what it says, and what became of it.
struct One {
    alert: Alert,
}
fn audit_of(filter: &AuditFilter) -> Route {
    let mut route = Route::of(["admin", "p", "console.audit"]);
    for (name, value) in [
        ("kind", &filter.kind),
        ("actor", &filter.actor),
        ("resource", &filter.resource),
        ("outcome", &filter.outcome),
    ] {
        if let Some(value) = value {
            route = route.with(name, value.clone());
        }
    }
    route
}
impl Sheet for One {
    type Read = ();
    fn read(&self, _: &Route, _: &App) -> Reading<()> {
        nothing()
    }
    fn title(&self, _: Option<&()>, _: &App) -> SharedString {
        self.alert.title.clone().into()
    }
    fn draw(board: &Board<Self>, _: &(), _: &mut Window, cx: &mut Context<Board<Self>>) -> Body {
        let alert = &board.sheet.alert;
        let mut rows = vec![
            (cx.text("admin.alerts.kind"), kind_text(&alert.kind, cx)),
            (
                cx.text("admin.alerts.events"),
                alert.event_count.to_string().into(),
            ),
            (
                cx.text("admin.alerts.firstSeen"),
                when(Some(alert.first_seen_at), cx),
            ),
            (
                cx.text("admin.alerts.lastSeen"),
                when(Some(alert.last_seen_at), cx),
            ),
        ];
        let name = alert.actor_name.as_ref().or(alert.actor_id.as_ref());
        for (label, value) in [
            ("admin.alerts.actor", name),
            ("admin.alerts.resource", alert.resource_id.as_ref()),
            (
                "admin.alerts.resolutionNote",
                alert.resolution_note.as_ref(),
            ),
        ] {
            if let Some(value) = value.filter(|value| !value.is_empty()) {
                rows.push((cx.text(label), value.clone().into()));
            }
        }
        if let Some(id) = alert.assignee.as_ref().filter(|id| !id.is_empty()) {
            rows.push((cx.text("admin.alerts.assignee"), Known::person(id, cx)));
        }
        let audit = audit_of(&alert.audit_filter);
        let chips = row()
            .gap(px(6.))
            .child(state(
                severity_text(&alert.severity, cx),
                severity(&alert.severity),
                cx,
            ))
            .child(state(
                state_text(&alert.status, cx),
                state_tone(&alert.status),
                cx,
            ));
        let actions = row()
            .gap(px(8.))
            .child(first("triage", "admin.alerts.triage", cx, triage))
            .child(also(
                "investigate",
                "admin.alerts.openAudit",
                cx,
                move |_, window, cx| {
                    open(audit.clone(), window, cx);
                },
            ));
        Body::Parts(vec![
            chips.into_any_element(),
            div().child(alert.summary.clone()).into_any_element(),
            facts(rows, cx).into_any_element(),
            actions.into_any_element(),
        ])
    }
}
fn triage(board: &mut Board<One>, window: &mut Window, cx: &mut Context<Board<One>>) {
    let alert = board.sheet.alert.clone();
    let now = match alert.status.as_str() {
        "open" => "acknowledged",
        other => other,
    };
    let states = choices("admin.alerts.status.", STATES, cx);
    let people = Known::colleagues("", cx);
    let text = |value: &Option<String>| value.clone().unwrap_or_default();
    let form = Form::new(window, cx, |form| {
        form.open("status", "admin.alerts.triageStatus", now, states)
            .pick(
                "assignee",
                "admin.alerts.assignee",
                &text(&alert.assignee),
                people,
            )
            .lines(
                "note",
                "admin.alerts.resolutionNote",
                &text(&alert.resolution_note),
            );
    });
    let ask = asking("admin.alerts.triage", "admin.save", cx);
    let id = alert.id;
    let work = move |api: &Api, given: &Given| {
        api.call::<AlertUpdate>(&AlertUpdateInput {
            id: id.clone(),
            status: given.text("status"),
            assignee: Some(given.text("assignee")),
            resolution_note: Some(given.text("note")),
        })
    };
    board.ask_then(ask, form, window, cx, work, |board, alert, window, cx| {
        board.sheet.alert = alert;
        toast(cx.text("admin.alerts.updatedNotice"), window, cx);
    });
}
