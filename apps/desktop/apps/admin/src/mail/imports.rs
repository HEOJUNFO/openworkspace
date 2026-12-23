//! Mail: copying one connected mailbox into a mailbox of the organization, checked first and repeated until the old one
//! is quiet.

use super::{Page, Read, migration};
use crate::common::*;
use ows_api::mail::{
    ImportCreate, ImportCreateInput, ImportEnd, ImportEndInput, ImportList, ImportListInput,
    ImportRetry, ImportRetryInput, ImportRun, ImportRunInput, ImportStop, ImportStopInput,
    import_create::SourceServer, import_get::Import,
};
use serde_json::json;

/// Takes the sign-in of a mailbox whose owner did not connect it. It is no capability, so that no program is given it.
const PRIVATE_SOURCE: &str = "/workspace-api/mail/import/private-source";

pub fn list(window: &mut Window, cx: &mut Context<Page>) -> Entity<Records<Import>> {
    let run = on_one(cx, |board: &mut Page, one: Import, window, cx| {
        let input = ImportRunInput {
            id: one.id,
            revision: one.revision,
        };
        let said = "admin.mailbox.importBegun";
        board.act(said, window, cx, move |api| api.call::<ImportRun>(&input));
    });
    let retry = on_one(cx, |board: &mut Page, one: Import, window, cx| {
        let input = ImportRetryInput {
            id: one.id,
            revision: one.revision,
        };
        let said = "admin.mailbox.importBegun";
        board.act(said, window, cx, move |api| api.call::<ImportRetry>(&input));
    });
    let stop = on_one(cx, |board: &mut Page, one: Import, window, cx| {
        let input = ImportStopInput {
            id: one.id,
            revision: one.revision,
        };
        let said = "admin.mailbox.stopped";
        board.act(said, window, cx, move |api| api.call::<ImportStop>(&input));
    });
    let end = on_one(cx, |board: &mut Page, one: Import, window, cx| {
        let words = (
            cx.text("admin.mail.import.end"),
            cx.text("admin.mail.import.eraseHelp"),
            cx.text("admin.mail.import.erase"),
        );
        let said = "admin.mailbox.importEnded";
        board.sure(words, true, said, window, cx, move |api| {
            let (id, revision) = (one.id.clone(), one.revision);
            api.call::<ImportEnd>(&ImportEndInput { id, revision })
        });
    });
    let sign_in = on_one(cx, sign_in);
    cx.new(|cx| {
        Records::<Import>::new(
            |one| one.id.clone(),
            |api, _| Ok(api.call::<ImportList>(&ImportListInput {})?.into()),
            window,
            cx,
        )
        .column("admin.mail.import.source", |one, _| {
            one.source.clone().into()
        })
        .drawn(|one, cx| two(one.source.clone(), format!("\u{2192} {}", one.target), cx))
        .column("admin.mailbox.progress", |one, _| {
            let sum = |of: fn(&ows_api::mail::import_get::Folder) -> i64| {
                one.folders.iter().map(of).sum::<i64>()
            };
            let done = sum(|folder| folder.copied) + sum(|folder| folder.skipped);
            format!("{done} / {}", sum(|folder| folder.source)).into()
        })
        .wide(120.)
        .column("admin.mail.admin.state", said)
        .wide(260.)
        .act("sign-in", "key", "admin.mail.import.test", sign_in)
        .may(|one, _| {
            one.private_source == Some(true)
                && (one.state == "awaiting_source" || one.reason.as_deref() == Some("reconnect"))
        })
        .act("run", "play_arrow", "admin.mail.import.start", run)
        .may(|one, _| {
            one.pending.is_none() && !matches!(one.state.as_str(), "awaiting_source" | "ended")
        })
        .act("retry", "refresh", "admin.mail.import.retry", retry)
        .may(|one, _| one.pending.is_none() && !one.failures.is_empty() && one.state != "ended")
        .act("stop", "stop", "admin.mail.import.stop", stop)
        .may(|one, _| matches!(one.pending.as_deref(), Some("run" | "retry")))
        .act("end", "delete", "admin.mail.import.end", end)
        .may(|one, _| one.state != "ended" && one.pending.as_deref() != Some("end"))
        .says("move_to_inbox", "admin.mail.admin.none", None)
    })
}
fn said(one: &Import, cx: &App) -> SharedString {
    let mut said = vec![
        cx.text(&format!("admin.mail.import.state.{}", one.state))
            .to_string(),
    ];
    if let Some(pending) = &one.pending {
        said.push(
            cx.text(&format!("admin.mail.import.pending.{pending}"))
                .to_string(),
        );
    }
    if let Some(reason) = &one.reason {
        said.push(
            cx.text(&format!("admin.mail.import.reason.{reason}"))
                .to_string(),
        );
    }
    said.join(" \u{b7} ").into()
}

pub fn draw(board: &Page, _: &Read, cx: &mut Context<Page>) -> Parts {
    let (title, hint) = (
        cx.text("admin.mail.import.title"),
        cx.text("admin.mail.import.hint"),
    );
    let start = also("start-one", "admin.mailbox.importOne", cx, prepare);
    let moves = also(
        "cutover",
        "admin.mail.import.cutover",
        cx,
        |_, window, cx| {
            let title = cx.text("admin.mail.import.cutover");
            tell(
                title,
                600.,
                |_, cx| {
                    let steps = ["sample", "ttl", "preflight", "switch", "delivery", "end"];
                    let steps = steps.iter().enumerate().map(|(at, step)| {
                        let words = cx.text(&format!("admin.mail.import.cutover.{step}"));
                        line(None, format!("{}. {words}", at + 1), None, vec![], cx)
                            .into_any_element()
                    });
                    lines(steps.collect(), cx).into_any_element()
                },
                window,
                cx,
            );
        },
    );
    let part = block(title, Some(hint), vec![moves, start], cx);
    vec![
        part.child(super::within(&board.sheet.imports, 240.))
            .into_any_element(),
    ]
}
/// Prepares the copy of one mailbox: one that is connected already, or one that is signed in to for this alone.
fn prepare(board: &mut Page, window: &mut Window, cx: &mut Context<Page>) {
    let Some(read) = board.read.ready() else {
        return;
    };
    let connected = read.overview.connected.as_ref();
    let accounts = connected.and_then(|connected| connected.accounts.as_ref());
    let accounts = accounts.into_iter().flatten().filter(|one| {
        one.provider.as_deref() == Some("imap") && one.state.as_deref() == Some("active")
    });
    let mut sources: Vec<_> = accounts
        .map(|one| {
            let of = |value: &Option<String>| value.clone().unwrap_or_default();
            let id = format!("{} {}", of(&one.user), of(&one.address));
            Choice::from((id, of(&one.name))).with(of(&one.address))
        })
        .collect();
    sources.push(Choice::from((
        "private",
        cx.text("admin.mail.import.separate"),
    )));
    let targets = read
        .overview
        .bindings
        .iter()
        .flatten()
        .map(|one| &one.address);
    let tests = read.overview.test_mailboxes.iter().map(|one| &one.address);
    let mut targets: Vec<_> = targets.chain(tests).cloned().collect();
    targets.sort();
    targets.dedup();
    let targets: Vec<_> = targets
        .into_iter()
        .map(|one| Choice::from((one.clone(), one)))
        .collect();
    let people = Known::colleagues("", cx);
    let form = Form::new(window, cx, |form| {
        let services = migration::sources(form.app());
        let ways = [
            Choice::from(("tls", "TLS")),
            Choice::from(("starttls", "STARTTLS")),
            Choice::from(("none", form.app().text("admin.mail.import.loopback"))),
        ];
        form.pick("source", "admin.mail.import.source", "private", sources)
            .needed()
            .pick("owner", "admin.mail.import.person", "", people)
            .needed()
            .when("source", &["private"])
            .line("address", "admin.mail.import.oldAddress", "")
            .needed()
            .when("source", &["private"])
            .open(
                "service",
                "admin.mail.import.imapProvider",
                "imap",
                services,
            )
            .when("source", &["private"])
            .line("host", "admin.mail.import.host", "")
            .hint("imap.example.com")
            .when("service", &["imap"])
            .one("way", "admin.mail.import.transport", "tls", ways.to_vec())
            .when("service", &["imap"])
            .number("port", "admin.mail.import.port", Some(993))
            .when("service", &["imap"])
            .pick("target", "admin.mail.import.target", "", targets)
            .needed();
    });
    let label = "admin.mailbox.importOne";
    let ask = asking(label, "admin.mailbox.prepare", cx).width(580.);
    let said = "admin.mailbox.prepared";
    let id = ows_client::new_id();
    board.ask(ask, form, said, window, cx, move |api, given| {
        let source = given.text("source");
        let mut input = ImportCreateInput {
            id: id.clone(),
            target: given.text("target"),
            ..Default::default()
        };
        if let Some((owner, address)) = source.split_once(' ') {
            input.source_owner = owner.into();
            input.source = address.into();
        } else {
            let service = given.text("service");
            let known = migration::SERVERS.iter().find(|(id, _)| *id == service);
            input.source_owner = given.text("owner");
            input.source = given.text("address").trim().into();
            input.imap_provider = known.map(|(id, _)| (*id).into());
            input.source_server = Some(match known {
                Some((_, host)) => SourceServer {
                    host: (*host).into(),
                    port: 993,
                    security: "tls".into(),
                },
                None => SourceServer {
                    host: given.text("host").trim().into(),
                    port: given.whole("port").unwrap_or(993),
                    security: given.text("way"),
                },
            });
        }
        api.call::<ImportCreate>(&input)
    });
}
/// Signs in to the old mailbox for this copy alone. What is written goes to the workspace's server and stays there
/// until the copy ends.
fn sign_in(board: &mut Page, one: Import, window: &mut Window, cx: &mut Context<Page>) {
    if one.imap_provider.is_some() {
        // The two services ask in their own page, which leads back to the browser.
        return open_in_browser(&Route::of(["admin", "p", "mail.settings", "migration"]), cx);
    }
    let kinds = [
        Choice::from(("password", cx.text("admin.mail.import.password"))),
        Choice::from(("oauth", cx.text("admin.mail.import.oauth"))),
    ];
    let form = Form::new(window, cx, |form| {
        form.line("login", "admin.mail.import.login", &one.source)
            .needed()
            .one(
                "kind",
                "admin.mail.import.authentication",
                "password",
                kinds.to_vec(),
            )
            .secret("credential", "admin.mail.import.credential")
            .needed();
    });
    let ask = asking("admin.mailbox.signIn", "admin.mail.import.test", cx);
    let said = "admin.mailbox.signedIn";
    board.ask(ask, form, said, window, cx, move |api, given| {
        let input = json!({
            "id": one.id,
            "revision": one.revision,
            "login": given.text("login"),
            "authentication": given.text("kind"),
            "credential": given.text("credential"),
        });
        api.post::<Value>(PRIVATE_SOURCE, &input).map(|_| ())
    });
}
