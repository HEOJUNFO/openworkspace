//! Account, HTTPS and device trust: the address of the workspace, the certificate it serves to the public, and the
//! devices of the local network that trust it.

use crate::{code::code, common::*};
use base64::Engine as _;
use ows_api::workspace::{
    AddressConfigure, AddressConfigureInput, AddressGet, AddressGetInput,
    AddressGetOutput as Address, HttpsConfigure, HttpsConfigureInput, HttpsDisable,
    HttpsDisableInput, HttpsEnroll, HttpsEnrollInput, HttpsGet, HttpsGetInput,
    HttpsGetOutput as Certificate, HttpsIssue, HttpsIssueInput, HttpsTrust, HttpsTrustInput,
};

/// The public part of the authority, for each system, and what each file is called here.
const TRUST: [(&str, &str); 6] = [
    ("mobileconfig", "admin.https.downloadMacProfile"),
    ("command", "admin.https.downloadMacScript"),
    ("ps1", "admin.https.downloadWinScript"),
    ("cer", "admin.https.downloadWinCert"),
    ("sh", "admin.https.downloadLinuxScript"),
    ("crt", "admin.https.downloadLinuxCert"),
];
/// Where the web service says that it is there.
const LIVE: &str = "/workspace-api/health/live";
const SAVED: &str = "ui.saved";

pub struct Https;
impl Made for Https {
    fn new(_: &mut Window, _: &mut Context<Board<Self>>) -> Self {
        Self
    }
}

fn change_address(
    board: &mut Board<Https>,
    now: &Address,
    window: &mut Window,
    cx: &mut Context<Board<Https>>,
) {
    let modes = vec![
        Choice::from(("auto", cx.text("admin.address.auto"))),
        Choice::from(("manual", cx.text("admin.address.manual"))),
    ];
    let locked = now.locked == Some(true);
    let origin = now.origin.clone().unwrap_or_else(|| now.active.clone());
    let aliases = now.aliases.clone().unwrap_or_default().join("\n");
    let proxies = now.trusted_proxies.clone().unwrap_or_default().join("\n");
    let (own_aliases, own_proxies) = (
        now.aliases_managed != Some(true),
        now.proxies_managed != Some(true),
    );
    let form = Form::new(window, cx, |form| {
        if locked {
            form.note("admin.address.locked");
        } else {
            form.one("mode", "admin.address.mode", &now.mode, modes)
                .line("origin", "admin.address.primary", &origin)
                .when("mode", &["manual"]);
        }
        form.heading("admin.address.advanced")
            .note("admin.address.advancedHint");
        if own_aliases {
            form.lines("aliases", "admin.address.aliases", &aliases);
        }
        if own_proxies {
            form.lines("proxies", "admin.address.proxies", &proxies);
        }
    });
    let ask = asking("admin.address.selection", "admin.address.save", cx).width(580.);
    let now = now.clone();
    board.ask(
        ask,
        form,
        "admin.address.saved",
        window,
        cx,
        move |api, given| {
            let list = |name: &str, own: bool, kept: &Option<Vec<String>>| {
                if own {
                    given.apart(name)
                } else {
                    kept.clone().unwrap_or_default()
                }
            };
            let mode = if locked {
                now.mode.clone()
            } else {
                given.text("mode")
            };
            let origin = if locked || mode == "auto" {
                now.origin.clone()
            } else {
                given.some("origin")
            };
            api.call::<AddressConfigure>(&AddressConfigureInput {
                version: now.version,
                mode,
                origin,
                aliases: list("aliases", own_aliases, &now.aliases),
                trusted_proxies: list("proxies", own_proxies, &now.trusted_proxies),
            })
        },
    );
}
fn change_certificate(
    board: &mut Board<Https>,
    now: &Certificate,
    window: &mut Window,
    cx: &mut Context<Board<Https>>,
) {
    let providers = choices("admin.https.", ["cloudflare", "alidns"], cx);
    let own = |value: &Option<String>| value.clone().unwrap_or_default();
    let (domain, email, account) = (own(&now.domain), own(&now.email), own(&now.account));
    let provider = now.provider.clone().unwrap_or_else(|| "cloudflare".into());
    let port = now.port.unwrap_or(8443);
    let saved = if now.credential_set == Some(true) {
        "admin.https.savedKey"
    } else {
        "admin.https.scope"
    };
    let form = Form::new(window, cx, |form| {
        form.line("domain", "admin.https.domain", &domain)
            .needed()
            .hint("workspace.example.com")
            .line("email", "admin.https.email", &email)
            .needed()
            .one("provider", "admin.https.provider", &provider, providers)
            .line("account", "admin.https.account", &account)
            .when("provider", &["alidns"])
            .secret("credential", "admin.https.credential")
            .help(saved)
            .number("port", "admin.https.port", Some(port))
            .needed();
    });
    let ask = asking("admin.https.source", "admin.https.save", cx);
    let version = now.version;
    board.ask(ask, form, SAVED, window, cx, move |api, given| {
        api.call::<HttpsConfigure>(&HttpsConfigureInput {
            domain: given.text("domain"),
            email: given.text("email"),
            account: given.text("account"),
            credential: given.some("credential"),
            provider: given.text("provider"),
            port: given.whole("port").unwrap_or(port),
            version,
        })
    });
}
/// Keeps the file a device of the network is told to trust.
fn keep_trust(
    board: &mut Board<Https>,
    format: &'static str,
    window: &mut Window,
    cx: &mut Context<Board<Https>>,
) {
    let work = move |api: &Api| {
        let format = format.to_owned();
        api.call::<HttpsTrust>(&HttpsTrustInput { format })
    };
    board.act_then(window, cx, work, |_, file, window, cx| {
        let content = if file.encoding == "base64" {
            let engine = base64::engine::general_purpose::STANDARD;
            engine.decode(&file.content).unwrap_or_default()
        } else {
            file.content.into_bytes()
        };
        files::keep(&file.filename, content, window, cx);
    });
}
fn enroll(board: &mut Board<Https>, window: &mut Window, cx: &mut Context<Board<Https>>) {
    let formats = vec![
        Choice::from(("mobileconfig", cx.text("admin.https.apple"))),
        Choice::from(("cer", cx.text("admin.https.cer"))),
    ];
    let form = Form::new(window, cx, |form| {
        form.one("format", "admin.https.format", "mobileconfig", formats);
    });
    let ask = asking("admin.https.phoneQr", "admin.https.createQr", cx);
    let work = |api: &Api, given: &Given| {
        let format = given.text("format");
        api.call::<HttpsEnroll>(&HttpsEnrollInput { format })
    };
    board.ask_then(ask, form, window, cx, work, |_, ticket, window, cx| {
        let until = at(&ticket.expires_at, cx);
        let until = with("admin.https.qrUntil", "when", until, cx);
        let draw = move |_: &mut Window, cx: &mut App| {
            let alt = cx.text("admin.https.qrAlt");
            let address = covered(ticket.url.clone());
            column()
                .items_center()
                .gap(px(12.))
                .children(code(&address, 200., alt, cx))
                .child(quiet(until.clone(), cx))
                .child(copied_secret("enroll-address", ticket.url.clone(), cx))
                .child(quiet(format!("SHA-256 {}", ticket.fingerprint), cx))
                .into_any_element()
        };
        tell(cx.text("admin.https.phoneQr"), 480., draw, window, cx);
    });
}

impl Sheet for Https {
    type Read = (Address, Certificate);
    const FOLLOWS: &'static [&'static str] = &["workspace.https", "workspace.address"];

    fn read(&self, _: &Route, _: &App) -> Reading<Self::Read> {
        reading(|api| {
            Ok((
                api.call::<AddressGet>(&AddressGetInput {})?,
                api.call::<HttpsGet>(&HttpsGetInput {})?,
            ))
        })
    }
    fn title(&self, _: Option<&Self::Read>, cx: &App) -> SharedString {
        cx.text("admin.page.console.https")
    }
    fn draw(
        board: &Board<Self>,
        (address, certificate): &Self::Read,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let mut parts = vec![draw_address(address, cx)];
        if certificate.supported {
            parts.extend(draw_certificate(board, certificate, cx));
            parts.push(draw_devices(board, certificate, cx));
        } else {
            let words = cx.text("admin.https.unsupported");
            parts.push(note("info", words, Tone::Plain, cx).into_any_element());
        }
        Body::Parts(parts)
    }
}
fn draw_address(address: &Address, cx: &mut Context<Board<Https>>) -> AnyElement {
    let all_managed = address.locked == Some(true)
        && address.aliases_managed == Some(true)
        && address.proxies_managed == Some(true);
    let live = format!("{}{LIVE}", address.active.trim_end_matches('/'));
    let mut actions = vec![also(
        "check-address",
        "admin.address.check",
        cx,
        move |_, _, cx| {
            cx.open_url(&live);
        },
    )];
    if !all_managed {
        let now = address.clone();
        actions.push(also(
            "change-address",
            "admin.change",
            cx,
            move |board, window, cx| {
                change_address(board, &now, window, cx);
            },
        ));
    }
    let list = |values: &Option<Vec<String>>, cx: &App| match values {
        Some(values) if !values.is_empty() => values.join(", ").into(),
        _ => cx.text("admin.none"),
    };
    let source = cx.text(&format!("admin.address.source.{}", address.source));
    let rows = vec![
        (
            cx.text("admin.address.current"),
            format!("{} ({source})", address.active).into(),
        ),
        (cx.text("admin.address.aliases"), list(&address.aliases, cx)),
        (
            cx.text("admin.address.proxies"),
            list(&address.trusted_proxies, cx),
        ),
    ];
    let restart = address
        .restart_needed
        .then(|| note("info", cx.text("admin.address.restart"), Tone::Look, cx));
    let locked = (address.locked == Some(true)).then(|| quiet(cx.text("admin.address.locked"), cx));
    block(
        cx.text("admin.address.title"),
        Some(cx.text("admin.address.hint")),
        actions,
        cx,
    )
    .child(facts(rows, cx))
    .children(locked)
    .children(restart)
    .child(quiet(cx.text("admin.address.checkHint"), cx))
    .into_any_element()
}
fn draw_certificate(
    board: &Board<Https>,
    now: &Certificate,
    cx: &mut Context<Board<Https>>,
) -> Parts {
    let busy = board.busy || !now.busy.is_empty();
    let edit = now.clone();
    let change = press("change-certificate", "admin.change", cx)
        .disabled(busy)
        .on_click(cx.listener(move |board, _, window, cx| {
            change_certificate(board, &edit, window, cx);
        }))
        .into_any_element();
    let own = |value: &Option<String>, cx: &App| {
        let value = value.clone().filter(|value| !value.is_empty());
        value.map_or_else(|| cx.text("admin.none"), SharedString::from)
    };
    let provider = now.provider.as_ref();
    let provider = provider.map(|provider| cx.text(&format!("admin.https.{provider}")));
    let mut rows = vec![
        (cx.text("admin.https.domain"), own(&now.domain, cx)),
        (cx.text("admin.https.email"), own(&now.email, cx)),
        (
            cx.text("admin.https.provider"),
            provider.unwrap_or_else(|| cx.text("admin.none")),
        ),
    ];
    if let Some(port) = now.port {
        rows.push((cx.text("admin.https.port"), port.to_string().into()));
    }
    let startup = now
        .startup_failure
        .then(|| note("warning", cx.text("admin.https.startup"), Tone::Bad, cx));
    let settings = block(cx.text("admin.https.source"), None, vec![change], cx)
        .children(startup)
        .child(facts(rows, cx))
        .into_any_element();
    let mut parts = vec![settings];
    if now.configured {
        parts.push(draw_publishing(now, busy, cx));
    }
    if let Some(serving) = &now.serving {
        let domain = serving.domain.clone().unwrap_or_default();
        let address = format!("https://{domain}:{}", serving.port.unwrap_or(443));
        let until = serving.expires_at.as_ref().map(|until| at(until, cx));
        let until = until.map(|until| with("admin.https.expires", "when", until, cx));
        let restart = (serving.restart_needed == Some(true))
            .then(|| note("info", cx.text("admin.https.restart"), Tone::Look, cx));
        let fingerprint = serving.fingerprint.clone().unwrap_or_default();
        parts.push(
            block(cx.text("admin.https.live"), until, vec![], cx)
                .child(copied("served", address, cx))
                .child(quiet(format!("SHA-256 {fingerprint}"), cx))
                .children(restart)
                .into_any_element(),
        );
    }
    parts
}
/// The test and the real certificate reach out to the provider and the authority: each is asked first.
fn draw_publishing(now: &Certificate, busy: bool, cx: &mut Context<Board<Https>>) -> AnyElement {
    let version = now.version;
    let act = |id: &'static str,
               label: &'static str,
               words: SharedString,
               danger: bool,
               action: Option<&'static str>,
               cx: &mut Context<Board<Https>>| {
        press(id, label, cx)
            .disabled(busy)
            .on_click(cx.listener(move |board, _, window, cx| {
                let words = (
                    cx.text(label),
                    words.clone(),
                    cx.text("admin.https.confirm"),
                );
                board.sure(words, danger, SAVED, window, cx, move |api| match action {
                    Some(action) => {
                        let action = action.to_owned();
                        api.call::<HttpsIssue>(&HttpsIssueInput { version, action })?;
                        Ok(())
                    }
                    None => {
                        api.call::<HttpsDisable>(&HttpsDisableInput { version })?;
                        Ok(())
                    }
                });
            }))
    };
    let publish = [
        ("domain", now.domain.clone().unwrap_or_default().into()),
        ("port", now.port.unwrap_or(443).into()),
    ];
    let publish = cx.text_with("admin.https.publishConfirm", &publish);
    let external = cx.text("admin.https.external");
    let stop = cx.text("admin.https.disableConfirm");
    let actions = row()
        .flex_wrap()
        .gap(px(8.))
        .child(act(
            "test-dns",
            "admin.https.test",
            external.clone(),
            false,
            Some("staging"),
            cx,
        ))
        .child(act(
            "issue",
            "admin.https.issue",
            publish,
            false,
            Some("production"),
            cx,
        ))
        .child(act("disable", "admin.https.disable", stop, true, None, cx));
    let working = (!now.busy.is_empty())
        .then(|| note("schedule", cx.text("admin.https.working"), Tone::Plain, cx));
    let report = now.report.as_ref().map(|report| {
        let operation = if report.operation.as_deref() == Some("staging") {
            "admin.https.staging"
        } else {
            "admin.https.production"
        };
        let result = report.result.as_deref().unwrap_or("ok");
        let said = cx.text(&format!("admin.https.result.{result}"));
        let when = report
            .at
            .as_ref()
            .map(|when| at(when, cx))
            .unwrap_or_default();
        let tone = if result == "ok" {
            Tone::Good
        } else {
            Tone::Bad
        };
        note(
            "info",
            format!("{}, {when}: {said}", cx.text(operation)),
            tone,
            cx,
        )
    });
    let ports = Button::new("media-ports")
        .link()
        .small()
        .label(cx.text("admin.https.mediaPorts"))
        .on_click(|_, window, cx| go("rtc.settings", window, cx));
    block(
        cx.text("admin.https.validation"),
        Some(external),
        vec![],
        cx,
    )
    .child(actions)
    .children(working)
    .children(report)
    .child(row().child(ports))
    .into_any_element()
}
fn draw_devices(
    board: &Board<Https>,
    now: &Certificate,
    cx: &mut Context<Board<Https>>,
) -> AnyElement {
    let lead = Some(cx.text("admin.https.deviceHint"));
    let Some(lan) = &now.lan else {
        let words = cx.text("admin.https.lanNotEnrolled");
        return block(cx.text("admin.https.devices"), lead, vec![], cx)
            .child(note("info", words, Tone::Plain, cx))
            .into_any_element();
    };
    let phone = also("enroll-phone", "admin.https.createQr", cx, enroll);
    let downloads = TRUST.map(|(format, label)| {
        press(format, label, cx)
            .disabled(board.busy)
            .on_click(cx.listener(move |board, _, window, cx| {
                keep_trust(board, format, window, cx);
            }))
    });
    let ip = lan.ip.clone().unwrap_or_default();
    let fingerprint = lan.fingerprint.clone().unwrap_or_default();
    block(cx.text("admin.https.devices"), lead, vec![phone], cx)
        .child(with("admin.https.lanEnrolled", "ip", ip, cx))
        .child(quiet(format!("SHA-256 {fingerprint}"), cx))
        .child(quiet(cx.text("admin.https.desktopTrustHint"), cx))
        .child(row().flex_wrap().gap(px(8.)).children(downloads))
        .into_any_element()
}
