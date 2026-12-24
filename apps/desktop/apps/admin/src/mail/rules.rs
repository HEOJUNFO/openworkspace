//! Mail: with which programs members may read their mail, what is done with spam and attachments, the organization's
//! own rules for messages, and the relay mail leaves by.

use super::{Page, Read, server::passed};
use crate::common::*;
use ows_api::mail::{
    AccessPolicyGetOutput as Access, AccessPolicySet, AccessPolicySetInput,
    GatewayGetOutput as Gateway, GatewaySet, GatewaySetInput, GatewayTest, GatewayTestInput,
    OrgRuleCreate, OrgRuleCreateInput, OrgRuleDelete, OrgRuleDeleteInput, OrgRuleList,
    OrgRuleListInput, OrgRuleUpdate, OrgRuleUpdateInput, SecurityPolicyGetOutput as Security,
    SecurityPolicySet, SecurityPolicySetInput,
    org_rule_create::{Action, Conditions},
    org_rule_list::Rule,
};

const MEGABYTE: i64 = 1024 * 1024;

fn on_or_off(on: bool, cx: &App) -> SharedString {
    cx.text(if on { "admin.on" } else { "admin.off" })
}

pub fn list(window: &mut Window, cx: &mut Context<Page>) -> Entity<Records<Rule>> {
    let turn = on_one(cx, |board: &mut Page, rule: Rule, window, cx| {
        let input = OrgRuleUpdateInput {
            id: rule.id,
            enabled: Some(!rule.enabled),
            ..Default::default()
        };
        let said = "admin.mail.admin.saved";
        board.act(said, window, cx, move |api| {
            api.call::<OrgRuleUpdate>(&input)
        });
    });
    let delete = on_one(cx, |board: &mut Page, rule: Rule, window, cx| {
        let title = format!(
            "{} \u{b7} {}",
            cx.text("admin.mail.admin.rules.delete"),
            rule.name
        );
        let words = (
            title.into(),
            cx.text("admin.mailbox.ruleLead"),
            cx.text("admin.mail.admin.rules.delete"),
        );
        let said = "admin.mail.admin.rules.deleted";
        board.sure(words, true, said, window, cx, move |api| {
            let id = rule.id.clone();
            api.call::<OrgRuleDelete>(&OrgRuleDeleteInput { id })
        });
    });
    cx.new(|cx| {
        Records::<Rule>::new(
            |rule| rule.id.clone(),
            |api, _| Ok(api.call::<OrgRuleList>(&OrgRuleListInput {})?.rules.into()),
            window,
            cx,
        )
        .column("admin.mail.admin.rules.name", |rule, _| {
            rule.name.clone().into()
        })
        .drawn(|rule, cx| {
            let way = cx.text(&format!("admin.mail.admin.rules.dir.{}", rule.direction));
            two(rule.name.clone(), way, cx)
        })
        .column("admin.mail.admin.rules.match", |rule, _| {
            matches(rule).into()
        })
        .column("admin.mail.admin.rules.action", |rule, cx| {
            let does = cx.text(&format!(
                "admin.mail.admin.rules.act.{}",
                rule.action.r#type
            ));
            let more = rule.action.tag.as_ref().or(rule.action.route_to.as_ref());
            more.map_or(does.clone(), |more| format!("{does} ({more})").into())
        })
        .column("admin.mail.admin.state", |rule, cx| {
            on_or_off(rule.enabled, cx)
        })
        .drawn(|rule, cx| {
            let tone = if rule.enabled {
                Tone::Good
            } else {
                Tone::Plain
            };
            chip_in(on_or_off(rule.enabled, cx), tone, cx)
        })
        .wide(90.)
        .act("turn", "toggle_on", "admin.mailbox.turnRule", turn)
        .act("delete", "delete", "admin.mail.admin.rules.delete", delete)
        .says("rule", "admin.mail.admin.none", None)
    })
}
/// What a rule looks for, in the short form that administrators write such rules in.
fn matches(rule: &Rule) -> String {
    let of = &rule.conditions;
    let parts = [
        ("from", &of.sender),
        ("domain", &of.sender_domain),
        ("to", &of.recipient),
        ("subject", &of.subject_contains),
        ("file", &of.attachment_name_contains),
        ("header", &of.header_name),
    ];
    let parts = parts.iter().filter_map(|(name, value)| {
        let value = value.as_ref()?;
        Some(format!("{name}:{value}"))
    });
    parts.collect::<Vec<_>>().join(", ")
}

pub fn draw(board: &Page, read: &Read, cx: &mut Context<Page>) -> Parts {
    let mut parts = vec![];
    if let Some(access) = &read.access {
        parts.push(draw_access(access, cx));
    }
    if let Some(security) = &read.security {
        parts.push(draw_security(security, cx));
    }
    let new = also("new-rule", "admin.mail.admin.rules.create", cx, create);
    let (title, hint) = (
        cx.text("admin.mail.admin.rules.title"),
        cx.text("admin.mail.admin.rules.hint"),
    );
    let part = block(title, Some(hint), vec![new], cx);
    let part = part.child(super::within(&board.sheet.filters, 240.));
    parts.push(part.into_any_element());
    if let Some(gateway) = &read.gateway {
        parts.push(draw_gateway(gateway, cx));
    }
    parts
}

fn draw_access(access: &Access, cx: &mut Context<Page>) -> AnyElement {
    let now = (access.imap_enabled, access.pop_enabled);
    let change = also(
        "access",
        "admin.assistant.change",
        cx,
        move |board, window, cx| {
            let form = Form::new(window, cx, |form| {
                form.yes("imap", "admin.mail.admin.access.allowImap", now.0)
                    .yes("pop", "admin.mail.admin.access.allowPop", now.1);
            });
            let ask = asking("admin.mail.admin.access.title", "ui.save", cx);
            let said = "admin.mail.admin.saved";
            board.ask(ask, form, said, window, cx, |api, given| {
                api.call::<AccessPolicySet>(&AccessPolicySetInput {
                    imap_enabled: Some(given.yes("imap")),
                    pop_enabled: Some(given.yes("pop")),
                })
            });
        },
    );
    let ports = [
        ("imapPort", access.imap.port.into()),
        ("popPort", access.pop.port.into()),
        ("smtpPort", access.smtp.port.into()),
    ];
    let ports = cx.text_with("admin.mail.admin.access.ports", &ports);
    let (title, hint) = (
        cx.text("admin.mail.admin.access.title"),
        cx.text("admin.mail.admin.access.hint"),
    );
    block(title, Some(hint), vec![change], cx)
        .child(facts(
            vec![
                (
                    cx.text("admin.mail.admin.access.allowImap"),
                    on_or_off(access.imap_enabled, cx),
                ),
                (
                    cx.text("admin.mail.admin.access.allowPop"),
                    on_or_off(access.pop_enabled, cx),
                ),
            ],
            cx,
        ))
        .child(quiet(ports, cx))
        .into_any_element()
}

fn draw_security(now: &Security, cx: &mut Context<Page>) -> AnyElement {
    let before = now.clone();
    let change = also(
        "security",
        "admin.assistant.change",
        cx,
        move |board, window, cx| {
            change_security(board, &before, window, cx);
        },
    );
    let megabytes = |bytes: i64| SharedString::from(format!("{} MB", bytes / MEGABYTE));
    let action = cx.text(&format!(
        "admin.mail.admin.security.action.{}",
        now.spam_action
    ));
    let signature = match now.legal_signature.trim() {
        "" => cx.text("admin.mail.routing.emptyValue"),
        signature => signature.to_owned().into(),
    };
    let rows = vec![
        (
            cx.text("admin.mail.admin.security.spamFilter"),
            on_or_off(now.spam_filter_enabled, cx),
        ),
        (
            cx.text("admin.mail.admin.security.spamThreshold"),
            now.spam_threshold.to_string().into(),
        ),
        (cx.text("admin.mail.admin.security.spamAction"), action),
        (
            cx.text("admin.mail.admin.security.virusScan"),
            on_or_off(now.virus_scan_enabled, cx),
        ),
        (
            cx.text("admin.mail.admin.security.blockExecutables"),
            on_or_off(now.block_executable_attachments, cx),
        ),
        (
            cx.text("admin.mail.admin.security.maxOutboundMb"),
            megabytes(now.max_outbound_attachment_bytes),
        ),
        (
            cx.text("admin.mail.admin.security.maxInboundMb"),
            megabytes(now.max_inbound_attachment_bytes),
        ),
        (
            cx.text("admin.mail.admin.security.legalSignature"),
            signature,
        ),
    ];
    let (title, hint) = (
        cx.text("admin.mail.admin.security.title"),
        cx.text("admin.mail.admin.security.hint"),
    );
    block(title, Some(hint), vec![change], cx)
        .child(facts(rows, cx))
        .into_any_element()
}
fn change_security(board: &mut Page, now: &Security, window: &mut Window, cx: &mut Context<Page>) {
    let form = Form::new(window, cx, |form| {
        let actions = ["spam", "quarantine", "reject"];
        let actions = choices("admin.mail.admin.security.action.", actions, form.app());
        let megabytes = |bytes: i64| Some(bytes / MEGABYTE);
        form.yes(
            "spam",
            "admin.mail.admin.security.spamFilter",
            now.spam_filter_enabled,
        )
        .number(
            "threshold",
            "admin.mail.admin.security.spamThreshold",
            Some(now.spam_threshold),
        )
        .when("spam", &["true"])
        .one(
            "action",
            "admin.mail.admin.security.spamAction",
            &now.spam_action,
            actions,
        )
        .when("spam", &["true"])
        .yes(
            "virus",
            "admin.mail.admin.security.virusScan",
            now.virus_scan_enabled,
        )
        .yes(
            "programs",
            "admin.mail.admin.security.blockExecutables",
            now.block_executable_attachments,
        )
        .number(
            "out",
            "admin.mail.admin.security.maxOutboundMb",
            megabytes(now.max_outbound_attachment_bytes),
        )
        .needed()
        .number(
            "in",
            "admin.mail.admin.security.maxInboundMb",
            megabytes(now.max_inbound_attachment_bytes),
        )
        .needed()
        .lines(
            "signature",
            "admin.mail.admin.security.legalSignature",
            &now.legal_signature,
        )
        .help("admin.mail.admin.security.legalHint");
    });
    let ask = asking(
        "admin.mail.admin.security.title",
        "admin.mail.admin.security.save",
        cx,
    );
    let said = "admin.mail.admin.saved";
    board.ask(ask.width(580.), form, said, window, cx, |api, given| {
        let bytes = |name: &str, most: i64| {
            let megabytes = given.whole(name)?;
            Some(megabytes.clamp(1, most) * MEGABYTE)
        };
        api.call::<SecurityPolicySet>(&SecurityPolicySetInput {
            spam_filter_enabled: Some(given.yes("spam")),
            spam_threshold: given.whole("threshold").map(|number| number.clamp(1, 20)),
            spam_action: given.some("action"),
            virus_scan_enabled: Some(given.yes("virus")),
            block_executable_attachments: Some(given.yes("programs")),
            max_outbound_attachment_bytes: bytes("out", 50),
            max_inbound_attachment_bytes: bytes("in", 100),
            legal_signature: Some(given.text("signature")),
        })
    });
}

fn create(board: &mut Page, window: &mut Window, cx: &mut Context<Page>) {
    let form = Form::new(window, cx, |form| {
        let ways = ["both", "inbound", "outbound"];
        let ways = choices("admin.mail.admin.rules.dir.", ways, form.app());
        let does = ["quarantine", "reject", "tag", "route"];
        let does = choices("admin.mail.admin.rules.act.", does, form.app());
        form.line("name", "admin.mail.admin.rules.name", "")
            .needed()
            .one("way", "admin.mail.admin.rules.direction", "both", ways)
            .heading("admin.mail.admin.rules.match")
            .line("domain", "admin.mail.admin.rules.senderDomain", "")
            .hint("example.com")
            .line("subject", "admin.mail.admin.rules.subjectContains", "")
            .line("file", "admin.mail.admin.rules.attachmentContains", "")
            .open("does", "admin.mail.admin.rules.action", "quarantine", does)
            .line("reason", "admin.mail.admin.rules.value.reject", "")
            .when("does", &["reject"])
            .line("tag", "admin.mail.admin.rules.value.tag", "")
            .needed()
            .when("does", &["tag"])
            .line("route", "admin.mail.admin.rules.value.route", "")
            .needed()
            .when("does", &["route"]);
    });
    let label = "admin.mail.admin.rules.create";
    let said = "admin.mail.admin.rules.created";
    let ask = asking(label, label, cx).width(560.);
    board.ask(ask, form, said, window, cx, |api, given| {
        let does = given.text("does");
        let only = |name: &str, kind: &str| given.some(name).filter(|_| does == kind);
        api.call::<OrgRuleCreate>(&OrgRuleCreateInput {
            name: given.text("name"),
            direction: given.text("way"),
            conditions: Conditions {
                sender_domain: given.some("domain"),
                subject_contains: given.some("subject"),
                attachment_name_contains: given.some("file"),
                ..Default::default()
            },
            action: Action {
                reason: only("reason", "reject"),
                tag: only("tag", "tag"),
                route_to: only("route", "route"),
                r#type: does.clone(),
            },
            ..Default::default()
        })
    });
}

fn draw_gateway(now: &Gateway, cx: &mut Context<Page>) -> AnyElement {
    let before = now.clone();
    let mut actions = vec![also(
        "gateway",
        "admin.assistant.change",
        cx,
        move |board, window, cx| {
            change_gateway(board, &before, window, cx);
        },
    )];
    if now.enabled && now.host.is_some() {
        actions.push(also(
            "gateway-test",
            "admin.mail.admin.gateway.test",
            cx,
            test_gateway,
        ));
    }
    let (id, tone) = match (now.ready, now.enabled) {
        (true, _) => ("admin.mail.admin.gateway.ready", Tone::Good),
        (_, true) => ("admin.mail.admin.gateway.incomplete", Tone::Look),
        _ => ("admin.mail.admin.gateway.off", Tone::Plain),
    };
    let mut rows = vec![];
    if let Some(host) = &now.host {
        let security = now.security.to_uppercase();
        let said = format!("{host}:{} \u{b7} {security}", now.port);
        rows.push((cx.text("admin.mail.admin.gateway.host"), said.into()));
        rows.push((
            cx.text("admin.mail.admin.gateway.user"),
            now.user.clone().unwrap_or_default().into(),
        ));
        let secret = if now.has_secret {
            "admin.mail.admin.gateway.secretSet"
        } else {
            "admin.mail.routing.emptyValue"
        };
        rows.push((cx.text("admin.mail.admin.gateway.secret"), cx.text(secret)));
        let from = [now.from_name.clone(), now.from.clone()];
        let from = from
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" \u{b7} ");
        rows.push((cx.text("admin.mail.admin.gateway.from"), from.into()));
    }
    if let Some(domains) = now.relay_domains.as_ref().filter(|all| !all.is_empty()) {
        rows.push((
            cx.text("admin.mail.setup.relayDelivery"),
            domains.join(", ").into(),
        ));
    }
    let reason = now.reason.clone().map(|reason| quiet(reason, cx));
    let (title, hint) = (
        cx.text("admin.mail.admin.gateway.title"),
        cx.text("admin.mail.admin.gateway.hint"),
    );
    let said = cx.text(id);
    block(title, Some(hint), actions, cx)
        .child(row().child(state(said, tone, cx)))
        .children(reason)
        .child(facts(rows, cx))
        .into_any_element()
}
fn test_gateway(board: &mut Page, window: &mut Window, cx: &mut Context<Page>) {
    let work = |api: &Api| api.call::<GatewayTest>(&GatewayTestInput {});
    board.act_then(window, cx, work, |_, tested, window, cx| {
        let title = cx.text("admin.mail.admin.gateway.test");
        tell(
            title,
            600.,
            move |_, cx| {
                let (said, tone) = passed(tested.ok, cx);
                column()
                    .gap(px(10.))
                    .items_start()
                    .child(state(said, tone, cx))
                    .child(quiet(tested.detail.clone(), cx))
                    .into_any_element()
            },
            window,
            cx,
        );
    });
}
fn change_gateway(board: &mut Page, now: &Gateway, window: &mut Window, cx: &mut Context<Page>) {
    let domains = board.read.ready().map(|read| read.overview.domains.clone());
    let domains = domains.unwrap_or_default().into_iter();
    let domains: Vec<_> = domains
        .map(|name| Choice::from((name.clone(), name)))
        .collect();
    let relayed = now.relay_domains.clone().unwrap_or_default();
    let of = |value: &Option<String>| value.clone().unwrap_or_default();
    let form = Form::new(window, cx, |form| {
        let ways = [
            Choice::from(("starttls", form.app().text("admin.mail.add.starttls"))),
            Choice::from(("tls", form.app().text("admin.mail.add.tls"))),
            Choice::from(("none", form.app().text("admin.mail.add.none"))),
        ];
        let when: (&'static str, &'static [&'static str]) = ("on", &["true"]);
        form.yes("on", "admin.mail.admin.gateway.enable", now.enabled)
            .line("host", "admin.mail.admin.gateway.host", &of(&now.host))
            .hint("smtp.relay.example.com")
            .needed()
            .when(when.0, when.1)
            .number("port", "admin.mail.admin.gateway.port", Some(now.port))
            .needed()
            .when(when.0, when.1)
            .one(
                "way",
                "admin.mail.admin.gateway.security",
                &now.security,
                ways.to_vec(),
            )
            .when(when.0, when.1)
            .line("user", "admin.mail.admin.gateway.user", &of(&now.user))
            .when(when.0, when.1)
            .secret("secret", "admin.mail.admin.gateway.secret")
            .help(if now.has_secret {
                "admin.mailbox.secretKept"
            } else {
                "admin.mailbox.secretNew"
            })
            .when(when.0, when.1)
            .line("from", "admin.mail.admin.gateway.from", &of(&now.from))
            .hint("no-reply@example.com")
            .when(when.0, when.1)
            .line(
                "from-name",
                "admin.mail.admin.gateway.fromName",
                &of(&now.from_name),
            )
            .when(when.0, when.1);
        if !domains.is_empty() {
            form.ticks(
                "relayed",
                "admin.mail.setup.relayDelivery",
                relayed,
                domains,
            )
            .help("admin.mail.setup.relayDeliveryHint")
            .when(when.0, when.1);
        }
    });
    let ask = asking(
        "admin.mail.admin.gateway.title",
        "admin.mail.admin.gateway.save",
        cx,
    );
    let said = "admin.mail.admin.saved";
    board.ask(ask.width(580.), form, said, window, cx, |api, given| {
        let on = given.yes("on");
        let kept = |name: &str| on.then(|| given.text(name));
        api.call::<GatewaySet>(&GatewaySetInput {
            enabled: Some(on),
            relay_domains: on.then(|| given.many("relayed")),
            host: kept("host"),
            port: given.whole("port").filter(|_| on),
            security: given.some("way").filter(|_| on),
            user: kept("user"),
            secret: given.some("secret").filter(|_| on),
            from: kept("from"),
            from_name: kept("from-name"),
        })
    });
}
