//! Office settings: the license the editors run under, the servers that let people edit together, the one that
//! converts files, and the settings of the module.

use super::license_file;
use crate::{common::*, settings::Settings};
use ows_api::exchange::{
    LicenseConfigure, LicenseConfigureInput, LicenseRefresh, LicenseRefreshInput, LicenseStatus,
    LicenseStatusInput, LicenseStatusOutput as Status,
    license_status::{Machine, Running},
};
use std::fs;

type Page = Board<License>;

pub struct License {
    settings: Entity<Settings>,
}
impl Made for License {
    fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        Self {
            settings: Settings::of_module("exchange", &[], window, cx),
        }
    }
}
fn text(id: &str, cx: &App) -> SharedString {
    cx.text(&format!("admin.office.admin.{id}"))
}
/// Whether a machine says it runs a service, and says so now.
fn reports(machine: &Machine, role: &str) -> bool {
    let roles = machine.partial_roles.as_ref().unwrap_or(&machine.roles);
    machine.reachable && machine.running.is_some() && roles.iter().any(|one| one == role)
}
fn is_licensed(running: &Running) -> bool {
    running.license_status == "valid" && running.source != "rejected"
}
/// How several servers work together. A license for one node is no fault where there is one server.
fn mode(running: &Running, servers: usize) -> &str {
    if running.mode == "refused" && running.nodes_limit == Some(1) && servers == 1 {
        return "one";
    }
    &running.mode
}
fn standing(running: &Running, servers: usize, cx: &App) -> AnyElement {
    if !is_licensed(running) || running.nodes_status != "normal" {
        return state(text("collaboration.check", cx), Tone::Bad, cx).into_any_element();
    }
    let mode = mode(running, servers);
    let words = if mode == "refused" && running.nodes_limit != Some(1) {
        text("license.sdkRefused", cx)
    } else {
        text(&format!("collaboration.{mode}"), cx)
    };
    state(words, Tone::Good, cx).into_any_element()
}
fn limit(running: &Running, cx: &App) -> SharedString {
    match running.nodes_limit {
        Some(limit) => cx.text_with(
            "admin.office.admin.collaboration.limit",
            &[("count", limit.into())],
        ),
        None => text("collaboration.noLimit", cx),
    }
}
/// Who converts files now, as the texts name it.
fn converting(machines: &[Machine]) -> &'static str {
    let licensed = |machine: &Machine| machine.running.as_ref().is_some_and(is_licensed);
    let own = machines
        .iter()
        .find(|one| one.roles.iter().any(|role| role == "exchange"));
    if let Some(own) = own {
        return match () {
            _ if !own.reachable => "offline",
            _ if !reports(own, "exchange") => "waiting",
            _ if licensed(own) => "online",
            _ => "license",
        };
    }
    let mut workers = machines.iter().filter(|one| reports(one, "worker"));
    match workers.next() {
        None => "missing",
        Some(one) if licensed(one) && workers.all(licensed) => "shared",
        Some(_) => "license",
    }
}

impl Sheet for License {
    type Read = Status;
    const FOLLOWS: &'static [&'static str] = &["exchange.", "cluster.", admin!("setting")];

    fn read(&self, _: &Route, _: &App) -> Reading<Status> {
        reading(|api| api.call::<LicenseStatus>(&LicenseStatusInput {}))
    }
    fn title(&self, _: Option<&Status>, cx: &App) -> SharedString {
        text("title", cx)
    }
    fn lead(&self, cx: &App) -> Option<SharedString> {
        Some(text("lead", cx))
    }
    fn actions(_: &Page, _: &Status, cx: &mut Context<Page>) -> Parts {
        vec![also(
            "refresh",
            "admin.office.admin.license.refresh",
            cx,
            |board, _, cx| {
                board.touched(cx);
            },
        )]
    }
    fn draw(board: &Page, read: &Status, _: &mut Window, cx: &mut Context<Page>) -> Body {
        let mut parts = vec![
            draw_license(board, read, cx),
            draw_servers(read, cx),
            draw_converting(read, cx),
            draw_upload(board, read, cx),
            draw_machines(read, cx),
        ];
        if board.sheet.settings.read(cx).count(cx) > 0 {
            let settings = board.sheet.settings.clone();
            let title = text("advanced", cx);
            parts.push(
                block(title, None, vec![], cx)
                    .child(settings)
                    .into_any_element(),
            );
        }
        Body::Parts(parts)
    }
}
fn draw_license(board: &Page, read: &Status, cx: &mut Context<Page>) -> AnyElement {
    let local = read
        .machines
        .first()
        .and_then(|machine| machine.running.as_ref());
    let own = matches!(local, Some(local) if matches!(local.source.as_str(), "development" | "automatic"));
    let automatic = read.automatic.as_ref().filter(|_| own);
    let check = automatic.map(|automatic| {
        press("check", "admin.office.admin.license.checkNow", cx)
            .disabled(board.busy || automatic.state == "checking")
            .on_click(cx.listener(|board, _, window, cx| {
                let work = |api: &Api| api.call::<LicenseRefresh>(&LicenseRefreshInput {});
                board.act("admin.office.admin.license.checked", window, cx, work);
            }))
            .into_any_element()
    });
    let title = text("license.title", cx);
    let lead = text("license.coverage", cx);
    let part = block(title, Some(lead), check.into_iter().collect(), cx);
    let Some(local) = local else {
        return part
            .child(quiet(text("license.unknown", cx), cx))
            .into_any_element();
    };
    let valid = is_licensed(local);
    let mut said = vec![];
    if local.license_status != "valid" {
        said.push(text(&format!("license.{}", local.license_status), cx));
    }
    let editor = read.editor_source.as_ref().unwrap_or(&local.source);
    if *editor != local.source {
        let source = text(&format!("license.{editor}"), cx).to_string();
        said.push(with(
            "admin.office.admin.license.editor",
            "source",
            source,
            cx,
        ));
    }
    if valid && editor != "automatic" {
        said.push(text(
            if editor == "development" {
                "license.localCoverage"
            } else {
                "license.customCoverage"
            },
            cx,
        ));
    }
    let at = |id: &str, ms: i64, cx: &App| {
        with(
            &format!("admin.office.admin.license.{id}"),
            "time",
            cx.long(ms).to_string(),
            cx,
        )
    };
    let renews = automatic.filter(|_| local.source == "automatic");
    let ends = renews
        .and_then(|automatic| automatic.expires_at)
        .or_else(|| {
            let ends = read.expires_at.as_ref()?.parse::<jiff::Timestamp>().ok()?;
            Some(ends.as_millisecond())
        });
    if let Some(ends) = ends.filter(|_| local.license_status != "not_configured") {
        let id = if valid && local.source == "automatic" {
            "expires"
        } else {
            "expiry"
        };
        said.push(at(id, ends, cx));
    }
    if let Some(automatic) = automatic {
        said.extend(automatic.last_check_at.map(|ms| at("lastCheck", ms, cx)));
        if automatic.state == "checking" {
            said.push(text("license.checking", cx));
        } else if let Some(next) = automatic.next_check_at {
            let id = if automatic.state == "retry" {
                "retry"
            } else {
                "nextCheck"
            };
            said.push(at(id, next, cx));
        }
    } else if local.source == "development" {
        said.push(text("license.inactive", cx));
    }
    let source = text(&format!("license.{}", local.source), cx);
    let tone = if valid { Tone::Good } else { Tone::Bad };
    let word = if valid {
        "license.valid"
    } else {
        "collaboration.check"
    };
    let source = row()
        .gap_2()
        .child(source)
        .child(state(text(word, cx), tone, cx));
    let said = said.into_iter().map(|said| quiet(said, cx));
    part.child(source).children(said).into_any_element()
}
fn draw_servers(read: &Status, cx: &App) -> AnyElement {
    let servers = read
        .machines
        .iter()
        .filter(|one| one.roles.iter().any(|role| role == "collab"));
    let servers: Vec<_> = servers.collect();
    let online: Vec<_> = servers
        .iter()
        .filter(|one| reports(one, "collab"))
        .collect();
    let running = online.iter().filter_map(|one| one.running.as_ref());
    let running: Vec<_> = running.collect();
    let wrong = |one: &&&Running| {
        one.mode == "refused" || !is_licensed(one) || one.nodes_status != "normal"
    };
    let shown = running.iter().find(wrong).or(running.first()).copied();
    let is_local = read.editor_source.as_deref() == Some("development");
    let hint = if is_local {
        "collaboration.localHint"
    } else {
        "collaboration.hint"
    };
    let title = text("collaboration.title", cx);
    let Some(shown) = shown else {
        let none = note("warning", text("collaboration.missing", cx), Tone::Look, cx);
        let part = block(title, Some(text(hint, cx)), vec![], cx);
        return part.child(none).into_any_element();
    };
    let count = [("count", online.len().into())];
    let count = cx.text_with("admin.office.admin.collaboration.online", &count);
    let mut said = vec![count];
    if is_licensed(shown) {
        let mode = mode(shown, servers.len());
        said.push(if mode == "refused" && shown.nodes_limit != Some(1) {
            text("license.sdkHint", cx)
        } else {
            text(&format!("collaboration.{mode}Hint"), cx)
        });
        said.push(limit(shown, cx));
        if shown.nodes_status != "normal" {
            said.push(text("collaboration.beyond", cx));
        }
    } else {
        said.push(text("license.checkServers", cx));
    }
    let standing = standing(shown, servers.len(), cx);
    let said = said.into_iter().map(|said| quiet(said, cx));
    let part = block(title, Some(text(hint, cx)), vec![standing], cx);
    part.children(said).into_any_element()
}
fn draw_converting(read: &Status, cx: &mut Context<Page>) -> AnyElement {
    let how = converting(&read.machines);
    let tone = match how {
        "online" | "shared" => Tone::Good,
        "license" | "missing" | "offline" => Tone::Bad,
        _ => Tone::Look,
    };
    let status = state(text(&format!("exchange.{how}"), cx), tone, cx).into_any_element();
    let cluster = also(
        "cluster",
        "admin.office.admin.exchange.cluster",
        cx,
        |_, window, cx| {
            go("console.cluster", window, cx);
        },
    );
    let title = text("exchange.title", cx);
    let own = read
        .machines
        .iter()
        .find(|one| one.roles.iter().any(|role| role == "exchange"));
    block(
        title,
        Some(text("exchange.hint", cx)),
        vec![status, cluster],
        cx,
    )
    .children(own.map(|own| words(own.name.clone())))
    .child(quiet(text(&format!("exchange.{how}Hint"), cx), cx))
    .into_any_element()
}
/// The file of a license holds what only its owner may have: it goes to the workspace, and nothing of it is shown.
fn draw_upload(board: &Page, read: &Status, cx: &mut Context<Page>) -> AnyElement {
    let local = read
        .machines
        .first()
        .and_then(|machine| machine.running.as_ref());
    let is_host = local.is_some_and(|local| local.source == "host");
    let hint = if is_host {
        "license.hostHint"
    } else {
        "license.hint"
    };
    let version = read.revision;
    let choose = press("license", "admin.office.admin.license.choose", cx)
        .disabled(board.busy)
        .on_click(cx.listener(move |_, _, window, cx| {
            files::choose(
                false,
                window,
                cx,
                move |board: &mut Page, paths, window, cx| {
                    let Some(path) = paths.into_iter().next() else {
                        return;
                    };
                    upload(board, path, version, window, cx);
                },
            );
        }))
        .into_any_element();
    let title = text("license.upload", cx);
    block(title, Some(text(hint, cx)), vec![choose], cx)
        .child(quiet(text("license.file", cx), cx))
        .into_any_element()
}
fn upload(
    board: &mut Page,
    path: std::path::PathBuf,
    expected_version: i64,
    window: &mut Window,
    cx: &mut Context<Page>,
) {
    let wrong = text("license.fileError", cx);
    let work = move |api: &Api| {
        let file = fs::read(&path).ok();
        let pair = file.and_then(|file| license_file::read(&file));
        let pair = pair.ok_or_else(|| gone(wrong.clone()))?;
        api.call::<LicenseConfigure>(&LicenseConfigureInput {
            license: pair.license,
            license_key: pair.key,
            expected_version,
        })
    };
    board.act_then(window, cx, work, |board, done, window, cx| {
        let id = match (
            done.applied == Some(true),
            done.restart_required == Some(true),
        ) {
            (true, true) => "license.savedRestartBus",
            (true, false) => "license.savedLive",
            _ => "license.saved",
        };
        toast(text(id, cx), window, cx);
        board.touched(cx);
    });
}
fn draw_machines(read: &Status, cx: &App) -> AnyElement {
    let servers = read
        .machines
        .iter()
        .filter(|one| one.roles.iter().any(|role| role == "collab"));
    let servers = servers.count();
    let rows = read.machines.iter().map(|machine| {
        let name = column()
            .child(machine.name.clone())
            .child(quiet(machine.roles.join(", "), cx))
            .into_any_element();
        let Some(running) = &machine.running else {
            let id = if machine.reachable {
                "license.unknown"
            } else {
                "license.offline"
            };
            return vec![name, words(text(id, cx))];
        };
        let together = reports(machine, "collab");
        let mut said = vec![text(&format!("license.{}", running.source), cx)];
        if together {
            said.push(limit(running, cx));
        }
        if let Some(roles) = &machine.partial_roles {
            said.push(if roles.is_empty() {
                text("license.splitUnknown", cx)
            } else {
                with(
                    "admin.office.admin.license.splitRoles",
                    "roles",
                    roles.join(", "),
                    cx,
                )
            });
        }
        if running.license_status != "valid" {
            said.push(text(&format!("license.{}", running.license_status), cx));
        }
        if together && running.nodes_status != "normal" {
            said.push(text("collaboration.beyond", cx));
        }
        let alone = together && running.mode == "refused" && running.nodes_limit != Some(1);
        if running.source != "host" && (read.revision > running.revision || alone) {
            said.push(text("license.restart", cx));
        }
        let standing = together.then(|| standing(running, servers, cx));
        let said = said.into_iter().map(|said| quiet(said, cx));
        vec![
            name,
            column()
                .items_start()
                .children(standing)
                .children(said)
                .into_any_element(),
        ]
    });
    let columns = [
        ("admin.office.admin.license.machine", Some(260.)),
        ("admin.office.admin.license.standing", None),
    ];
    let rows = table(heads(&columns, cx), rows.collect(), cx);
    let title = text("license.machines", cx);
    let lead = text("license.reports", cx);
    block(title, Some(lead), vec![], cx)
        .child(rows)
        .into_any_element()
}
