//! Apps, Notifications: when a mention is told, what may interrupt someone and how often, the alerts where that was
//! too much, how the organization answers, and the services that reach phones.

use crate::{common::*, settings};
use ows_api::notifications::{
    AttentionCapalertAck, AttentionCapalertAckInput, AttentionCapalerts, AttentionCapalertsInput,
    AttentionKinds, AttentionKindsInput, AttentionMetrics, AttentionMetricsInput,
    AttentionMetricsOutput as Answers, AttentionSweep, AttentionSweepInput, GatewayCheck,
    GatewayCheckInput, NotificationTest, NotificationTestInput, StatusGet, StatusGetInput,
    StatusGetOutput as Status, attention_capalerts::Attention as Alert, attention_kinds::Kind,
    status_get::Services,
};
use serde_json::json;
use std::{collections::BTreeMap, thread, time::Duration};

const GENERAL: &[&str] = &[
    "notifications.mention.delaySeconds",
    "notifications.attention.cardsEnabled",
    "notifications.retentionDays",
    "notifications.mail.enabled",
];
const ATTENTION: &[&str] = &[
    "notifications.attention.p0DailyCap",
    "notifications.attention.p0EscalationMinutes",
    "notifications.attention.cardCollapseSeconds",
];
const PUSH: &[&str] = &[
    "notifications.push.",
    "notifications.apns.",
    "notifications.fcm.",
    "notifications.huawei.",
    "notifications.honor.",
    "notifications.xiaomi.",
    "notifications.oppo.",
    "notifications.vivo.",
    "notifications.oemCalls.",
];
const OVERRIDES: &str = "notifications.attention.kindOverrides";
const LEVELS: [&str; 4] = ["P0", "P1", "P2", "P3"];
/// The services that reach phones, by the names they are known by.
const SERVICES: [(&str, &str); 7] = [
    ("apns", "Apple (APNs)"),
    ("fcm", "FCM"),
    ("huawei", "Huawei"),
    ("honor", "Honor"),
    ("xiaomi", "Xiaomi"),
    ("oppo", "OPPO"),
    ("vivo", "vivo"),
];
/// How often the outcome of a test is asked for, and how long to wait between.
const TRIES: usize = 12;
const PAUSE: Duration = Duration::from_millis(1200);

fn is_set_up(services: &Services, service: &str) -> bool {
    match service {
        "apns" => services.apns,
        "fcm" => services.fcm,
        "huawei" => services.huawei,
        "honor" => services.honor,
        "xiaomi" => services.xiaomi,
        "oppo" => services.oppo,
        _ => services.vivo,
    }
}
fn service_name(service: &str) -> &str {
    let known = SERVICES.iter().find(|(id, _)| *id == service);
    known.map_or(service, |(_, name)| name)
}
/// A kind of notification in words: the page's own, or what its module says of it.
fn kind_name(kind: &Kind, cx: &App) -> SharedString {
    let key = format!("admin.workspace.attention.kindName.{}", kind.id);
    let words = cx.language().text_if(&key);
    words.unwrap_or_else(|| kind.description.clone().into())
}

/// What the organization sets for a kind in place of the module: `kind:level:minutes`, either of them empty.
#[derive(Clone, Default)]
struct Override {
    level: String,
    minutes: Option<i64>,
}
fn overrides(cx: &App) -> BTreeMap<String, Override> {
    let setting = settings::find(OVERRIDES, cx);
    let values = setting.and_then(|setting| setting.effective.value);
    let values = values
        .as_ref()
        .and_then(Value::as_array)
        .into_iter()
        .flatten();
    let values = values.filter_map(Value::as_str).map(|value| {
        let mut parts = value.split(':');
        let kind = parts.next().unwrap_or_default().to_owned();
        let level = parts.next().unwrap_or_default().to_owned();
        let minutes = parts.next().and_then(|minutes| minutes.parse().ok());
        (kind, Override { level, minutes })
    });
    values.collect()
}
fn written(overrides: &BTreeMap<String, Override>) -> Value {
    let set = overrides
        .iter()
        .filter(|(_, one)| !one.level.is_empty() || one.minutes.is_some());
    let set = set.map(|(kind, one)| match one.minutes {
        Some(minutes) => format!("{kind}:{}:{minutes}", one.level),
        None => format!("{kind}:{}", one.level),
    });
    json!(set.collect::<Vec<_>>())
}

pub struct Notifications {
    kinds: Entity<Records<Kind>>,
    alerts: Entity<Records<Alert>>,
    general: Entity<Settings>,
    attention: Entity<Settings>,
    push: Entity<Settings>,
    /// The test that was sent last, whose outcome is shown.
    test: Option<Status>,
    gateway: Option<String>,
}
pub struct Read {
    answers: Answers,
    status: Status,
}
impl Made for Notifications {
    fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let known = Known::entity(cx);
        cx.observe(&known, |board, _, cx| {
            board.sheet.kinds.update(cx, |_, cx| cx.notify());
        })
        .detach();
        let opened = on(cx, |board: &mut Board<Self>, kind: Kind, window, cx| {
            override_kind(board, &kind, window, cx);
        });
        let edit = on_one(cx, |board: &mut Board<Self>, kind: Kind, window, cx| {
            override_kind(board, &kind, window, cx);
        });
        let kinds = cx.new(|cx| {
            Records::<Kind>::new(
                |kind| kind.id.clone(),
                |api, _| {
                    Ok(api
                        .call::<AttentionKinds>(&AttentionKindsInput {})?
                        .kinds
                        .into())
                },
                window,
                cx,
            )
            .column("admin.notifications.admin.colKind", kind_name)
            .drawn(|kind, cx| two(kind_name(kind, cx), kind.p0criteria.clone(), cx))
            .column("admin.notifications.admin.colDefaultLevel", |kind, _| {
                kind.default_level.clone().into()
            })
            .wide(110.)
            .column("admin.notifications.admin.colOverrideLevel", |kind, cx| {
                let set = overrides(cx).remove(&kind.id).unwrap_or_default();
                set.level.into()
            })
            .wide(130.)
            .column(
                "admin.notifications.admin.colOverrideEscalation",
                |kind, cx| {
                    let set = overrides(cx).remove(&kind.id).unwrap_or_default();
                    set.minutes
                        .map(|minutes| minutes.to_string())
                        .unwrap_or_default()
                        .into()
                },
            )
            .wide(130.)
            .searched("admin.notifications.admin.findKind", window, cx)
            .act("override", "edit", "admin.change", edit)
            .opens(move |kind, window, cx| opened(kind.clone(), window, cx))
        });
        let acknowledge = on_one(cx, |board: &mut Board<Self>, alert: Alert, window, cx| {
            let input = AttentionCapalertAckInput { id: alert.id };
            let said = "admin.notifications.admin.alertAcked";
            board.act(said, window, cx, move |api| {
                api.call::<AttentionCapalertAck>(&input)
            });
        });
        let alerts = cx.new(|cx| {
            Records::<Alert>::new(
                |alert| alert.id.clone(),
                |api, _| {
                    let alerts = api.call::<AttentionCapalerts>(&AttentionCapalertsInput {
                        unacknowledged_only: None,
                        limit: Some(50),
                    })?;
                    Ok(alerts.into())
                },
                window,
                cx,
            )
            .column("admin.notifications.admin.colDay", |alert, _| {
                alert.day.clone().into()
            })
            .wide(130.)
            .column("admin.notifications.admin.colP0Count", |alert, _| {
                format!("{} / {}", alert.p0count, alert.cap).into()
            })
            .wide(130.)
            .column("admin.notifications.admin.colTopKinds", |alert, _| {
                alert.top_kinds.join(", ").into()
            })
            .column(
                "admin.notifications.admin.colStatus",
                |alert, cx| match alert.acknowledged_at {
                    Some(at) => {
                        let at = when(Some(at), cx);
                        with("admin.notifications.admin.ackedAt", "when", at, cx)
                    }
                    None => cx.text("admin.notifications.admin.unacknowledged"),
                },
            )
            .act(
                "acknowledge",
                "check",
                "admin.notifications.admin.acknowledge",
                acknowledge,
            )
            .may(|alert, _| alert.acknowledged_at.is_none())
            .says(
                "notifications",
                "admin.notifications.admin.capAlertsEmpty",
                None,
            )
        });
        Self {
            kinds,
            alerts,
            general: Settings::named(GENERAL, window, cx),
            attention: Settings::named(ATTENTION, window, cx),
            push: Settings::named(PUSH, window, cx),
            test: None,
            gateway: None,
        }
    }
}
fn override_kind(
    board: &mut Board<Notifications>,
    kind: &Kind,
    window: &mut Window,
    cx: &mut Context<Board<Notifications>>,
) {
    let Some(setting) = settings::find(OVERRIDES, cx) else {
        return;
    };
    let all = overrides(cx);
    let now = all.get(&kind.id).cloned().unwrap_or_default();
    let mut levels = vec![Choice::from((
        "",
        cx.text("admin.notifications.admin.useDefault"),
    ))];
    levels.extend(LEVELS.map(|level| Choice::from((level, level))));
    let criteria = kind.p0criteria.clone();
    let form = Form::new(window, cx, |form| {
        form.one(
            "level",
            "admin.notifications.admin.colOverrideLevel",
            &now.level,
            levels,
        )
        .number(
            "minutes",
            "admin.notifications.admin.colOverrideEscalation",
            now.minutes,
        )
        .help("admin.notify.minutesHelp");
        if !criteria.is_empty() {
            form.note_of(criteria);
        }
    });
    let ask = Ask::new(kind_name(kind, cx), cx.text("admin.save")).width(520.);
    let (id, said) = (kind.id.clone(), "admin.notifications.admin.overridesSaved");
    board.ask(ask, form, said, window, cx, move |api, given| {
        let mut all = all.clone();
        let minutes = given.whole("minutes").map(|minutes| minutes.clamp(1, 240));
        let level = given.text("level");
        all.insert(id.clone(), Override { level, minutes });
        settings::set(api, &setting, written(&all))
    });
}
fn sweep(
    board: &mut Board<Notifications>,
    window: &mut Window,
    cx: &mut Context<Board<Notifications>>,
) {
    let work = |api: &Api| api.call::<AttentionSweep>(&AttentionSweepInput {});
    board.act_then(window, cx, work, |board, done, window, cx| {
        let given = [
            ("repushed", done.repushed.into()),
            ("escalated", done.escalated_to_delegate.into()),
            ("woken", done.woken_from_snooze.into()),
            ("expired", done.expired.into()),
        ];
        let said = cx.text_with("admin.notifications.admin.sweepDone", &given);
        ows_ui::parts::toast(said, window, cx);
        board.again(cx);
    });
}
/// Sends a test to the person's own phones and waits until each service answered.
fn send_test(
    board: &mut Board<Notifications>,
    window: &mut Window,
    cx: &mut Context<Board<Notifications>>,
) {
    let work = |api: &Api| {
        let test = api
            .call::<NotificationTest>(&NotificationTestInput {})?
            .notification;
        if test.is_empty() {
            return Ok(None);
        }
        let input = StatusGetInput { test: Some(test) };
        let mut status = api.call::<StatusGet>(&input)?;
        for _ in 0..TRIES {
            let waiting = status
                .test
                .iter()
                .flatten()
                .any(|one| one.state == "pending");
            if !waiting {
                break;
            }
            thread::sleep(PAUSE);
            status = api.call::<StatusGet>(&input)?;
        }
        Ok(Some(status))
    };
    board.act_then(window, cx, work, |board, status, window, cx| {
        if status.is_none() {
            let words = cx.text("admin.notifications.push.testNotCreated");
            return ows_ui::parts::toast(words, window, cx);
        }
        board.sheet.test = status;
        cx.notify();
    });
}

impl Sheet for Notifications {
    type Read = Read;
    const FOLLOWS: &'static [&'static str] = &["notifications.attention"];

    fn read(&self, _: &Route, _: &App) -> Reading<Read> {
        reading(|api| {
            Ok(Read {
                answers: api.call::<AttentionMetrics>(&AttentionMetricsInput::default())?,
                status: api.call::<StatusGet>(&StatusGetInput::default())?,
            })
        })
    }
    fn title(&self, _: Option<&Read>, cx: &App) -> SharedString {
        cx.text("admin.page.notifications.settings")
    }
    fn tabs(&self, _: &Read) -> Vec<(&'static str, &'static str)> {
        vec![
            ("general", "admin.notifications.admin.tabs.general"),
            ("attention", "admin.notifications.admin.tabs.attention"),
            ("alerts", "admin.notifications.admin.tabs.alerts"),
            ("metrics", "admin.notifications.admin.tabs.metrics"),
            ("push", "admin.notifications.admin.tabs.push"),
        ]
    }
    fn actions(board: &Board<Self>, _: &Read, cx: &mut Context<Board<Self>>) -> Parts {
        match board.tab() {
            "alerts" => vec![also(
                "sweep",
                "admin.notifications.admin.runSweep",
                cx,
                sweep,
            )],
            _ => vec![],
        }
    }
    fn draw(
        board: &Board<Self>,
        read: &Read,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let sheet = &board.sheet;
        match board.tab() {
            "attention" => filling(
                vec![
                    lead("admin.notifications.admin.policyLead", cx),
                    sheet.attention.clone().into_any_element(),
                ],
                sheet.kinds.clone(),
            ),
            "alerts" => {
                let above = vec![lead("admin.notifications.admin.capAlertsLead", cx)];
                filling(above, sheet.alerts.clone())
            }
            "metrics" => Body::Parts(vec![draw_answers(&read.answers, cx)]),
            "push" => Body::Parts(vec![
                draw_services(board, &read.status, cx),
                draw_test(board, &read.status, cx),
                sheet.push.clone().into_any_element(),
            ]),
            _ => Body::Parts(vec![
                lead("admin.notifications.admin.mentionsLead", cx),
                sheet.general.clone().into_any_element(),
            ]),
        }
    }
    fn again(&mut self, cx: &mut Context<Board<Self>>) {
        self.kinds.update(cx, |list, cx| list.again(cx));
        self.alerts.update(cx, |list, cx| list.again(cx));
    }
}

/// How long something took, in the largest unit that says it.
fn lasted(ms: Option<i64>, cx: &App) -> SharedString {
    let Some(seconds) = ms.map(|ms| ms / 1000) else {
        return "\u{2014}".into();
    };
    match seconds {
        ..60 => counted("admin.notify.seconds", seconds.max(0) as usize, cx),
        60..3600 => counted("admin.notify.minutes", (seconds / 60) as usize, cx),
        _ => {
            let hours = format!("{:.1}", seconds as f64 / 3600.);
            with("admin.notify.hours", "count", hours, cx)
        }
    }
}
fn draw_answers(answers: &Answers, cx: &App) -> AnyElement {
    let least = answers.minimum_group_size.max(0) as usize;
    let given = [("min", (least as i64).into())];
    let lead = cx.text_with("admin.notifications.admin.metricsLead", &given);
    let title = cx.text("admin.notifications.admin.metricsHeading");
    let part = block(title, Some(lead), vec![], cx);
    if answers.groups.is_empty() {
        let none = quiet(cx.text("admin.notifications.admin.metricsEmpty"), cx);
        return part.child(none).into_any_element();
    }
    let columns = [
        ("admin.notifications.admin.colDepartment", None),
        ("admin.notifications.admin.colPeople", Some(56.)),
        ("admin.notifications.admin.colItems", Some(56.)),
        ("admin.notifications.admin.colAvgDecision", Some(76.)),
        ("admin.notifications.admin.colCardShare", Some(64.)),
        ("admin.notifications.admin.colOpenedShare", Some(64.)),
        ("admin.notifications.admin.colIgnoredShare", Some(72.)),
        ("admin.notifications.admin.colP0Rate", Some(68.)),
        ("admin.notifications.admin.colEscalationRate", Some(68.)),
    ];
    let share = |value: f64| words(format!("{:.0}%", value * 100.));
    let rows = answers.groups.iter().map(|group| {
        let name = group.department_name.clone().map(SharedString::from);
        let name = name.unwrap_or_else(|| cx.text("admin.notifications.admin.orgUnassigned"));
        let kind = group.kind.clone().unwrap_or_default();
        let known = format!("admin.workspace.attention.kindName.{kind}");
        let kind = cx.language().text_if(&known).unwrap_or(kind.into());
        let first = two(name, kind, cx);
        let Some(metrics) = group.metrics.as_ref().filter(|_| !group.suppressed) else {
            let given = [("count", (least as i64).into())];
            let few = cx.text_with("admin.notifications.admin.suppressedCohort", &given);
            return vec![first, words(few)];
        };
        vec![
            first,
            words(group.headcount.to_string()),
            words(metrics.count.to_string()),
            words(lasted(metrics.avg_time_to_decision_ms, cx)),
            share(metrics.decided_from_card_share),
            share(metrics.opened_before_decide_share),
            share(metrics.ignored_snoozed_expired_share),
            words(format!("{:.2}", metrics.p0per_person_per_day)),
            share(metrics.escalation_rate),
        ]
    });
    part.child(table(heads(&columns, cx), rows.collect(), cx))
        .into_any_element()
}
fn draw_services(
    board: &Board<Notifications>,
    status: &Status,
    cx: &mut Context<Board<Notifications>>,
) -> AnyElement {
    let rows = SERVICES.map(|(id, name)| {
        let (key, tone) = if is_set_up(&status.services, id) {
            ("admin.notifications.push.configured", Tone::Good)
        } else {
            ("admin.notifications.push.missing", Tone::Plain)
        };
        let state = state(cx.text(key), tone, cx).into_any_element();
        line(None, name.to_owned(), [], vec![state], cx).into_any_element()
    });
    let (words_of, tone) = if status.push {
        ("admin.notifications.push.enabled", Tone::Good)
    } else {
        ("admin.notifications.push.disabled", Tone::Look)
    };
    let calls = status.manufacturer_calls.as_ref();
    let calls = match calls {
        Some(calls) if calls.enabled && calls.configured => "admin.notifications.push.gatewayOn",
        Some(calls) if calls.enabled => "admin.notifications.push.gatewayMissing",
        _ => "admin.notifications.push.gatewayOff",
    };
    let label = "admin.notifications.push.gatewayCheck";
    let check = also("gateway", label, cx, |board, window, cx| {
        let work = |api: &Api| api.call::<GatewayCheck>(&GatewayCheckInput {});
        board.act_then(window, cx, work, |board, answer, _, cx| {
            board.sheet.gateway = Some(answer.state);
            cx.notify();
        });
    });
    let gateway = board.sheet.gateway.as_ref();
    let gateway =
        gateway.map(|state| cx.text(&format!("admin.notifications.push.gateway.{state}")));
    block(
        cx.text("admin.notifications.push.credentials"),
        Some(cx.text("admin.notifications.push.statusNote")),
        vec![check],
        cx,
    )
    .child(note("notifications", cx.text(words_of), tone, cx))
    .child(lines(rows.into(), cx))
    .child(quiet(cx.text(calls), cx))
    .children(gateway.map(|words_of| words(words_of)))
    .into_any_element()
}
fn draw_test(
    board: &Board<Notifications>,
    status: &Status,
    cx: &mut Context<Board<Notifications>>,
) -> AnyElement {
    let any = SERVICES
        .iter()
        .any(|(id, _)| is_set_up(&status.services, id));
    let actions = if any && status.push {
        vec![also(
            "send-test",
            "admin.notifications.test.send",
            cx,
            send_test,
        )]
    } else {
        vec![]
    };
    let mut part = block(
        cx.text("admin.notifications.push.testHeading"),
        Some(cx.text("admin.notifications.push.testNote")),
        actions,
        cx,
    );
    if !any {
        part = part.child(quiet(cx.text("admin.notifications.push.noService"), cx));
    }
    let Some(test) = board
        .sheet
        .test
        .as_ref()
        .and_then(|status| status.test.as_ref())
    else {
        return part.into_any_element();
    };
    if test.is_empty() {
        let none = quiet(cx.text("admin.notifications.push.noDevices"), cx);
        return part.child(none).into_any_element();
    }
    let rows = test.iter().map(|one| {
        let state = cx.text(&format!("admin.notifications.push.receipt.{}", one.state));
        let service = service_name(&one.service).to_owned().into();
        line(None, one.name.clone(), [service, state], vec![], cx).into_any_element()
    });
    part.child(lines(rows.collect(), cx)).into_any_element()
}
