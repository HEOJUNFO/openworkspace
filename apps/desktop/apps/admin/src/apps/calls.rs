//! Apps, Calls: the service that carries audio and video, the relays people behind a firewall reach it through, and
//! what the workspace found when it checked both.

use crate::common::*;
use ows_api::rtc::{
    DeploymentCheck, DeploymentCheckInput, DeploymentCheckOutput as Report, RelayGet,
    RelayGetInput, RelayGetOutput as Relays, RelayUpdate, RelayUpdateInput, TurnTest,
    TurnTestInput, TurnTestOutput as Probes, deployment_check::Check, relay_update::Versions,
    turn_test::Result as Probe,
};

const SAVED: &str = "admin.calls.relays.saved";

pub struct Calls {
    settings: Entity<Settings>,
    probes: Option<Probes>,
}
pub struct Read {
    report: Report,
    /// Only whoever runs the installation sees and changes them.
    relays: Option<Relays>,
}
impl Made for Calls {
    fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        Self {
            settings: Settings::of_module("rtc", &[], window, cx),
            probes: None,
        }
    }
}
fn versions(relays: &Relays) -> Versions {
    Versions {
        urls: relays.versions.urls,
        secret: relays.versions.secret,
        lifetime: relays.versions.lifetime,
    }
}
fn change_relays(
    board: &mut Board<Calls>,
    relays: &Relays,
    window: &mut Window,
    cx: &mut Context<Board<Calls>>,
) {
    let secret = if relays.secret_set {
        "admin.calls.relays.hasKey"
    } else {
        "admin.calls.relays.needsKey"
    };
    let (urls, lifetime) = (relays.urls.join("\n"), relays.lifetime);
    let form = Form::new(window, cx, |form| {
        form.lines("urls", "admin.calls.relays.addresses", &urls)
            .help("admin.calls.relays.tls443Hint")
            .secret("secret", "admin.calls.relays.key")
            .help(secret)
            .number("lifetime", "admin.calls.relays.lifetime", Some(lifetime))
            .needed()
            .check(
                "test",
                "admin.calls.relays.test",
                |api, given| {
                    let urls = Some(given.apart("urls")).filter(|urls| !urls.is_empty());
                    api.call::<TurnTest>(&TurnTestInput { urls })
                },
                |probes, cx| summary(&probes, cx),
            );
    });
    let ask = asking("admin.calls.relays.title", "admin.calls.relays.save", cx).width(580.);
    let versions = versions(relays);
    board.ask(ask, form, SAVED, window, cx, move |api, given| {
        api.call::<RelayUpdate>(&RelayUpdateInput {
            versions: versions.clone(),
            inherit: None,
            urls: Some(given.apart("urls")),
            lifetime: given.whole("lifetime"),
            secret: given.some("secret"),
        })
    });
}
fn inherit(
    board: &mut Board<Calls>,
    relays: &Relays,
    window: &mut Window,
    cx: &mut Context<Board<Calls>>,
) {
    let words_of = (
        cx.text("admin.calls.inheritTitle"),
        cx.text("admin.calls.inheritLead"),
        cx.text("admin.calls.relays.inherit"),
    );
    let input = RelayUpdateInput {
        versions: versions(relays),
        inherit: Some(true),
        ..Default::default()
    };
    board.sure(words_of, false, SAVED, window, cx, move |api| {
        api.call::<RelayUpdate>(&input)
    });
}
fn probe(board: &mut Board<Calls>, window: &mut Window, cx: &mut Context<Board<Calls>>) {
    let work = |api: &Api| api.call::<TurnTest>(&TurnTestInput::default());
    board.act_then(window, cx, work, |board, probes, _, cx| {
        board.sheet.probes = Some(probes);
        cx.notify();
    });
}
fn summary(probes: &Probes, cx: &App) -> SharedString {
    if probes.results.is_empty() {
        return cx.text("admin.calls.relays.testEmpty");
    }
    let given = [
        ("ok", probes.summary.ok.into()),
        ("total", probes.summary.total.into()),
    ];
    let reached = cx.text_with("admin.calls.relays.testSummary", &given);
    let encrypted = if probes.summary.tls443ok {
        "admin.calls.relays.tls443Ready"
    } else {
        "admin.calls.relays.tls443Missing"
    };
    format!("{reached} {}", cx.text(encrypted)).into()
}

impl Sheet for Calls {
    type Read = Read;
    const FOLLOWS: &'static [&'static str] = &[];

    fn read(&self, _: &Route, cx: &App) -> Reading<Read> {
        let runs_it = Known::is_deployment(cx);
        reading(move |api| {
            let relays = runs_it.then(|| api.call::<RelayGet>(&RelayGetInput {}));
            Ok(Read {
                relays: relays.transpose()?,
                report: api.call::<DeploymentCheck>(&DeploymentCheckInput {})?,
            })
        })
    }
    fn title(&self, _: Option<&Read>, cx: &App) -> SharedString {
        cx.text("admin.calls.title")
    }
    fn lead(&self, cx: &App) -> Option<SharedString> {
        Some(cx.text("admin.calls.lead"))
    }
    fn actions(_: &Board<Self>, _: &Read, cx: &mut Context<Board<Self>>) -> Parts {
        vec![also("again", "admin.calls.again", cx, |board, _, cx| {
            board.again(cx);
        })]
    }
    fn draw(
        board: &Board<Self>,
        read: &Read,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let mut parts = Vec::new();
        if let Some(relays) = &read.relays {
            parts.push(draw_relays(board, relays, cx));
        }
        parts.push(draw_provider(&read.report, cx));
        parts.push(draw_checks(&read.report.checks, cx));
        parts.extend(managed(&board.sheet.settings, cx));
        Body::Parts(parts)
    }
}
fn draw_relays(
    board: &Board<Calls>,
    relays: &Relays,
    cx: &mut Context<Board<Calls>>,
) -> AnyElement {
    let mut actions = Vec::new();
    if relays.managed {
        let relays = relays.clone();
        let label = "admin.calls.relays.inherit";
        actions.push(also("inherit", label, cx, move |board, window, cx| {
            inherit(board, &relays, window, cx);
        }));
    }
    actions.push(also("probe", "admin.calls.relays.test", cx, probe));
    let now = relays.clone();
    actions.push(also(
        "relays",
        "admin.change",
        cx,
        move |board, window, cx| {
            change_relays(board, &now, window, cx);
        },
    ));
    let lead = if relays.managed {
        "admin.calls.relays.managed"
    } else {
        "admin.calls.relays.host"
    };
    let secret = if relays.secret_set {
        "admin.calls.secretSet"
    } else {
        "admin.calls.secretNone"
    };
    let urls = if relays.urls.is_empty() {
        cx.text("admin.calls.noRelays")
    } else {
        relays.urls.join("\n").into()
    };
    let lifetime = counted("admin.notify.seconds", relays.lifetime.max(0) as usize, cx);
    let title = cx.text("admin.calls.relays.title");
    let mut part = block(title, Some(cx.text(lead)), actions, cx).child(facts(
        vec![
            (cx.text("admin.calls.relays.col.url"), urls),
            (cx.text("admin.calls.relays.key"), cx.text(secret)),
            (cx.text("admin.calls.relayLifetime"), lifetime),
        ],
        cx,
    ));
    if let Some(probes) = &board.sheet.probes {
        part = part.child(words(summary(probes, cx)));
        if !probes.results.is_empty() {
            part = part.child(draw_probes(&probes.results, cx));
        }
    }
    part.into_any_element()
}
fn draw_probes(probes: &[Probe], cx: &App) -> AnyElement {
    let columns = [
        ("admin.calls.relays.col.url", None),
        ("admin.calls.relays.col.transport", Some(110.)),
        ("admin.calls.relays.col.state", Some(110.)),
        ("admin.calls.relays.col.latency", Some(90.)),
        ("admin.calls.relays.col.detail", None),
    ];
    let rows = probes.iter().map(|probe| {
        let latency = probe.latency_ms.to_string();
        vec![
            words(probe.url.clone()),
            words(format!("{}:{}", probe.transport.to_uppercase(), probe.port)),
            works(if probe.ok { "ok" } else { "failed" }, cx),
            words(with("admin.calls.relays.latencyMs", "ms", latency, cx)),
            words(probe.detail.clone()),
        ]
    });
    table(heads(&columns, cx), rows.collect(), cx).into_any_element()
}
fn works(state: &str, cx: &App) -> AnyElement {
    let tone = match state {
        "ok" => Tone::Good,
        "degraded" => Tone::Look,
        _ => Tone::Bad,
    };
    chip_in(
        cx.text(&format!("admin.operations.state.{state}")),
        tone,
        cx,
    )
}
fn draw_provider(report: &Report, cx: &App) -> AnyElement {
    let provider = &report.provider;
    let version = provider.protocols.media.to_string();
    let media = with("admin.calls.mediaProtocol", "version", version, cx);
    let node = report.node.as_ref().map(|node| {
        let engine = node.engine.clone().unwrap_or_default();
        let (name, version) = (
            engine.name.unwrap_or_default(),
            engine.version.unwrap_or_default(),
        );
        let capacity = node.capacity.clone().unwrap_or_default();
        let given = [
            ("engine", format!("{name} {version}").into()),
            ("rooms", node.rooms.unwrap_or_default().into()),
            ("workers", capacity.workers.unwrap_or_default().into()),
        ];
        cx.text_with("admin.calls.node", &given)
    });
    let outside = if provider.interoperation.is_empty() {
        cx.text("admin.calls.noInteroperation")
    } else {
        provider.interoperation.join(", ").into()
    };
    block(cx.text("admin.calls.provider"), None, vec![], cx)
        .child(facts(
            vec![
                (cx.text("admin.calls.engine"), provider.name.clone().into()),
                (
                    cx.text("admin.calls.protocols"),
                    format!("{} \u{b7} {media}", provider.protocols.signaling).into(),
                ),
                (
                    cx.text("admin.calls.answers"),
                    node.unwrap_or_else(|| cx.text("admin.calls.noNode")),
                ),
                (cx.text("admin.calls.interoperation"), outside),
            ],
            cx,
        ))
        .into_any_element()
}
fn draw_checks(checks: &[Check], cx: &App) -> AnyElement {
    let columns = [
        ("admin.operations.check", Some(230.)),
        ("admin.operations.state", Some(110.)),
        ("admin.operations.affects", Some(120.)),
        ("admin.operations.says", None),
    ];
    let rows = checks.iter().map(|check| {
        let said = |id: &str| {
            let key = format!("admin.calls.{id}.{}", check.id);
            let words = cx.text(&key);
            (words != key).then_some(words)
        };
        let name = said("check").unwrap_or_else(|| check.id.clone().into());
        vec![
            two(name, said("checkHelp").unwrap_or_default(), cx),
            works(&check.state, cx),
            words(cx.text(&format!("admin.operations.affects.{}", check.affects))),
            words(check.message.clone()),
        ]
    });
    block(cx.text("admin.calls.checks"), None, vec![], cx)
        .child(table(heads(&columns, cx), rows.collect(), cx))
        .into_any_element()
}
