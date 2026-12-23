//! Mail: the mailboxes people already have elsewhere and connect. Which providers they may use, the servers that are
//! recommended to them, and who connected what.

use super::{Page, Read};
use crate::{common::*, settings};
use ows_api::Capability;
use ows_api::mail::{
    AdminAccountEnd, AdminAccountEndInput, AdminOverviewGet, ExternalPolicySet,
    ExternalPolicySetInput, admin_overview_get::ConnectItem, external_policy_set::Preset,
    import_create::SourceServer as Server,
};
use serde::Deserialize;
use serde_json::json;

const KINDS: [&str; 3] = ["gmail", "microsoft", "imap"];
const ALLOWED: &str = "mail.imap.servers";
/// Mail services for work whose servers are known, so that nobody has to look them up.
const SERVICES: [(&str, &str, &str, &str); 3] = [
    (
        "tencent",
        "admin.mail.setup.tencent",
        "imap.exmail.qq.com",
        "smtp.exmail.qq.com",
    ),
    (
        "alibaba",
        "admin.mail.setup.alibaba",
        "imap.qiye.aliyun.com",
        "smtp.qiye.aliyun.com",
    ),
    (
        "zoho",
        "admin.mail.setup.zoho",
        "imappro.zoho.com",
        "smtppro.zoho.com",
    ),
];

/// A mailbox somebody connected, with when it was read last, which the description of the answer leaves out.
#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Linked {
    user: String,
    name: String,
    address: String,
    provider: String,
    state: String,
    sync: Option<Synced>,
}
#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Synced {
    last_synced_at: Option<f64>,
}
const PAGE: usize = 50;

pub fn list(window: &mut Window, cx: &mut Context<Page>) -> Entity<Records<Linked>> {
    let end = on_one(cx, |board: &mut Page, one: Linked, window, cx| {
        let words = (
            with("admin.mail.admin.endAll", "name", &one.name, cx),
            cx.text("admin.mailbox.endLead"),
            cx.text("admin.mailbox.end"),
        );
        let said = "admin.mailbox.ended";
        board.sure(words, true, said, window, cx, move |api| {
            let user = one.user.clone();
            api.call::<AdminAccountEnd>(&AdminAccountEndInput { user })
        });
    });
    cx.new(|cx| {
        Records::<Linked>::new(
            |one| format!("{} {}", one.user, one.address),
            |api, query| {
                let from = query.after.as_ref().and_then(|at| at.parse::<usize>().ok());
                let from = from.unwrap_or_default();
                let mut input = json!({ "view": "external", "limit": PAGE, "offset": from });
                if let Some(words) = query.words() {
                    input["query"] = json!(words);
                }
                let answer = api.call_value(AdminOverviewGet::ID, &input)?;
                let rows = answer.pointer("/connected/accounts").cloned();
                let rows: Vec<Linked> = rows
                    .and_then(|rows| serde_json::from_value(rows).ok())
                    .unwrap_or_default();
                let more = answer["moreAccounts"] == json!(true);
                Ok(Batch {
                    rows,
                    next: more.then(|| (from + PAGE).to_string()),
                })
            },
            window,
            cx,
        )
        .column("admin.mail.admin.person", |one, _| one.name.clone().into())
        .column("admin.mail.admin.mailbox", |one, _| {
            one.address.clone().into()
        })
        .column("admin.mail.admin.provider", |one, cx| {
            provider(&one.provider, cx)
        })
        .wide(140.)
        .column("admin.mail.admin.state", |one, cx| standing(one, cx).0)
        .drawn(|one, cx| {
            let (words, tone) = standing(one, cx);
            chip_in(words, tone, cx)
        })
        .wide(120.)
        .column("admin.mail.admin.external.lastSynced", |one, cx| {
            let at = one.sync.as_ref().and_then(|sync| sync.last_synced_at);
            match at {
                Some(_) => when(at, cx),
                None => cx.text("admin.mail.web.notSyncedYet"),
            }
        })
        .wide(170.)
        .asked("admin.mail.admin.findAccount", window, cx)
        .act("end", "link_off", "admin.mailbox.end", end)
        .says("alternate_email", "admin.mail.admin.none", None)
    })
}
fn provider(id: &str, cx: &App) -> SharedString {
    cx.text(&format!("admin.mail.provider.{id}"))
}
fn standing(one: &Linked, cx: &App) -> (SharedString, Tone) {
    if one.state == "active" {
        (cx.text("admin.mail.admin.working"), Tone::Good)
    } else {
        (cx.text("admin.mail.web.reconnectNeeded"), Tone::Look)
    }
}

pub fn draw(board: &Page, read: &Read, cx: &mut Context<Page>) -> Parts {
    let mut parts = vec![];
    if let Some(policy) = &read.providers {
        let change = also("providers", "admin.assistant.change", cx, choose);
        let rows = policy.options.iter().map(|option| draw_option(option, cx));
        let mut rows: Parts = rows.collect();
        let (id, tone) = if policy.allowed {
            ("admin.mailbox.allowed", Tone::Good)
        } else {
            ("admin.mailbox.notAllowed", Tone::Look)
        };
        let back = vec![state(cx.text(id), tone, cx).into_any_element()];
        let name = cx.text("admin.mail.admin.external.allow");
        rows.insert(0, line(None, name, None, back, cx).into_any_element());
        let title = cx.text("admin.mail.admin.connected.title");
        let hint = cx.text("admin.mail.admin.connected.hint");
        let part = block(title, Some(hint), vec![change], cx)
            .child(lines(rows, cx))
            .child(quiet(cx.text("admin.mail.admin.redirectUri"), cx))
            .child(copied("redirect", policy.redirect_uri.clone(), cx));
        parts.push(part.into_any_element());
        parts.push(draw_suggested(&policy.options, cx));
    }
    let title = cx.text("admin.mailbox.connected");
    let list = block(title, None, vec![], cx).child(super::within(&board.sheet.accounts, 320.));
    parts.push(list.into_any_element());
    parts
}
fn draw_option(option: &ConnectItem, cx: &App) -> AnyElement {
    let (id, tone) = if option.available {
        ("admin.mail.admin.offered", Tone::Good)
    } else {
        ("admin.mail.admin.notOfferedYet", Tone::Plain)
    };
    let region = option.region.clone();
    let region = region.map(|region| with("admin.mail.admin.region", "region", region, cx));
    let reason = option.reason.clone().map(SharedString::from).or(region);
    let back = vec![state(cx.text(id), tone, cx).into_any_element()];
    line(None, provider(&option.provider, cx), reason, back, cx).into_any_element()
}
fn choose(board: &mut Page, window: &mut Window, cx: &mut Context<Page>) {
    let Some(policy) = board.read.ready().and_then(|read| read.providers.clone()) else {
        return;
    };
    let kinds = KINDS.map(|kind| Choice::from((kind, provider(kind, cx))));
    let form = Form::new(window, cx, |form| {
        form.yes("allowed", "admin.mail.admin.external.allow", policy.allowed)
            .ticks(
                "kinds",
                "admin.mail.admin.provider",
                policy.providers.clone(),
                kinds.to_vec(),
            )
            .when("allowed", &["true"]);
    });
    let ask = asking("admin.mail.admin.connected.title", "ui.save", cx);
    let said = "admin.mail.admin.saved";
    board.ask(ask, form, said, window, cx, |api, given| {
        let allowed = given.yes("allowed");
        api.call::<ExternalPolicySet>(&ExternalPolicySetInput {
            allowed: Some(allowed),
            providers: allowed.then(|| given.many("kinds")),
            ..Default::default()
        })
    });
}

/// The servers that are filled in for members who connect their mailbox at work.
fn draw_suggested(options: &[ConnectItem], cx: &mut Context<Page>) -> AnyElement {
    let preset = options.iter().find(|option| option.provider == "imap");
    let preset = preset.and_then(|option| option.preset.clone());
    let mut actions = vec![also("suggest", "admin.mailbox.suggest", cx, suggest)];
    if preset.is_some() {
        actions.push(also(
            "suggest-none",
            "admin.mail.setup.remove",
            cx,
            |board, window, cx| {
                let words = (
                    cx.text("admin.mail.setup.remove"),
                    cx.text("admin.mailbox.suggestedStay"),
                    cx.text("admin.mail.setup.remove"),
                );
                let said = "admin.mail.setup.removed";
                board.sure(words, true, said, window, cx, |api| {
                    api.call::<ExternalPolicySet>(&ExternalPolicySetInput {
                        clear_preset: Some(true),
                        ..Default::default()
                    })
                });
            },
        ));
    }
    let title = cx.text("admin.mail.setup.defaults");
    let part = block(title, Some(cx.text("admin.mail.setup.enable")), actions, cx);
    let part = match preset {
        Some(preset) => {
            let server = |host: &str, port: i64, security: &str| {
                format!("{host}:{port} \u{b7} {}", security.to_uppercase()).into()
            };
            let (imap, smtp) = (&preset.imap, &preset.smtp);
            part.child(facts(
                vec![
                    (
                        cx.text("admin.mail.setup.displayName"),
                        preset.display_name.clone().unwrap_or_default().into(),
                    ),
                    (
                        cx.text("admin.mail.add.imapServer"),
                        server(&imap.host, imap.port, &imap.security),
                    ),
                    (
                        cx.text("admin.mail.add.smtpServer"),
                        server(&smtp.host, smtp.port, &smtp.security),
                    ),
                ],
                cx,
            ))
        }
        None => part.child(quiet(cx.text("admin.mailbox.noSuggestion"), cx)),
    };
    part.into_any_element()
}
/// Whether a server is one the organization allows, by its name or a pattern such as `*.example.com`.
fn is_allowed(host: &str, allowed: &[String]) -> bool {
    let plain = |host: &str| host.trim().trim_end_matches('.').to_ascii_lowercase();
    let host = plain(host);
    allowed.iter().any(|entry| {
        let entry = plain(entry);
        match entry.strip_prefix('*') {
            Some(end) => end.starts_with('.') && host.len() > end.len() && host.ends_with(end),
            None => host == entry,
        }
    })
}
fn suggest(board: &mut Page, window: &mut Window, cx: &mut Context<Page>) {
    let services = SERVICES.map(|(id, name, ..)| Choice::from((id, cx.text(name))));
    let mut services = services.to_vec();
    services.push(Choice::from(("other", cx.text("admin.mail.setup.other"))));
    let allowed = settings::find(ALLOWED, cx);
    let form = Form::new(window, cx, |form| {
        form.note("admin.mailbox.suggestLead")
            .open("service", "admin.mailbox.service", "tencent", services)
            .line("name", "admin.mail.setup.displayName", "")
            .line("imap", "admin.mail.add.imapServer", "")
            .hint("imap.example.com")
            .needed()
            .when("service", &["other"])
            .number("imap-port", "admin.mail.add.port", Some(993))
            .needed()
            .when("service", &["other"])
            .line("smtp", "admin.mail.add.smtpServer", "")
            .hint("smtp.example.com")
            .needed()
            .when("service", &["other"])
            .number("smtp-port", "admin.mail.add.port", Some(465))
            .needed()
            .when("service", &["other"]);
    });
    let ask = asking("admin.mail.setup.defaults", "admin.mail.setup.publish", cx).width(560.);
    let said = "admin.mail.admin.saved";
    board.ask(ask, form, said, window, cx, move |api, given| {
        let service = given.text("service");
        let known = SERVICES.iter().find(|(id, ..)| *id == service);
        let server = |name: &str, port: &str, first: i64| {
            let host = given.text(name).trim().to_owned();
            let port = given.whole(port).unwrap_or(first);
            Server {
                host,
                port,
                // The ports on which the connection is encrypted from its first byte.
                security: if matches!(port, 993 | 465) {
                    "tls"
                } else {
                    "starttls"
                }
                .into(),
            }
        };
        let of = |host: &str, port: i64| Server {
            host: host.into(),
            port,
            security: "tls".into(),
        };
        let (imap, smtp) = match known {
            Some((_, _, imap, smtp)) => (of(imap, 993), of(smtp, 465)),
            None => (
                server("imap", "imap-port", 993),
                server("smtp", "smtp-port", 465),
            ),
        };
        // Members can only connect to servers the organization allows.
        if let Some(setting) = &allowed {
            let now = setting.effective.value.clone().unwrap_or_default();
            let mut now: Vec<String> = serde_json::from_value(now).unwrap_or_default();
            let before = now.len();
            for host in [&imap.host, &smtp.host] {
                if !is_allowed(host, &now) {
                    now.push(host.clone());
                }
            }
            if now.len() > before {
                settings::set(api, setting, json!(now))?;
            }
        }
        api.call::<ExternalPolicySet>(&ExternalPolicySetInput {
            preset: Some(Preset {
                display_name: given.some("name"),
                imap,
                smtp,
            }),
            ..Default::default()
        })
    });
}

#[cfg(test)]
mod tests {
    use super::is_allowed;

    #[test]
    fn a_pattern_allows_the_servers_below_a_domain() {
        let allowed = ["*.example.com".to_owned(), "imap.other.test".to_owned()];
        assert!(is_allowed("imap.example.com", &allowed));
        assert!(is_allowed("IMAP.other.test.", &allowed));
        assert!(!is_allowed("example.com", &allowed));
        assert!(!is_allowed("smtp.other.test", &allowed));
    }
}
