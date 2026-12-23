//! Mail: bringing the mail of up to a hundred people over at once.

use super::{Page, Read};
use crate::common::*;
use ows_api::mail::{
    ImportJobCancel, ImportJobCancelInput, ImportJobCreate, ImportJobCreateInput, ImportJobGet,
    ImportJobGetInput, ImportJobList, ImportJobListInput, ImportJobRetry, ImportJobRetryInput,
    import_job_get::Job,
};

pub const SERVERS: [(&str, &str); 2] = [
    ("gmail", "imap.gmail.com"),
    ("microsoft", "outlook.office365.com"),
];

pub fn list(window: &mut Window, cx: &mut Context<Page>) -> Entity<Records<Job>> {
    let opened = on(cx, |board: &mut Page, id: String, window, cx| {
        let list = &board.sheet.jobs;
        list.update(cx, |list, cx| list.mark(Some(id.clone()), cx));
        board.beside::<One>(id.clone(), window, cx, |_, _| One { id });
    });
    cx.new(|cx| {
        Records::<Job>::new(
            |job| job.id.clone(),
            |api, _| {
                Ok(api
                    .call::<ImportJobList>(&ImportJobListInput {})?
                    .jobs
                    .into())
            },
            window,
            cx,
        )
        .column("admin.mail.import.wizard.jobName", |job, _| {
            job.name.clone().into()
        })
        .drawn(|job, cx| two(job.name.clone(), summary(job, cx), cx))
        .column("admin.mailbox.begun", |job, cx| {
            when(Some(job.created_at as f64), cx)
        })
        .wide(170.)
        .column("admin.mail.admin.state", |job, cx| {
            standing(&job.state, cx).0
        })
        .drawn(|job, cx| {
            let (words, tone) = standing(&job.state, cx);
            chip_in(words, tone, cx)
        })
        .wide(170.)
        .opens(move |job, window, cx| opened(job.id.clone(), window, cx))
        .says("move_to_inbox", "admin.mail.admin.none", None)
    })
}
fn standing(state: &str, cx: &App) -> (SharedString, Tone) {
    let tone = match state {
        "completed" => Tone::Good,
        "failed" => Tone::Bad,
        "completed_with_errors" | "paused" => Tone::Look,
        _ => Tone::Plain,
    };
    (
        cx.text(&format!("admin.mail.import.jobState.{state}")),
        tone,
    )
}
fn summary(job: &Job, cx: &App) -> SharedString {
    let given = [
        ("completed", job.completed_items.into()),
        ("total", job.total_items.into()),
        ("copied", job.messages_copied.into()),
        ("skipped", job.messages_skipped.into()),
        ("failed", job.messages_failed.into()),
    ];
    cx.text_with("admin.mail.import.wizard.summary", &given)
}

pub fn draw(board: &Page, _: &Read, cx: &mut Context<Page>) -> Parts {
    let text = |id: &str| cx.text(&format!("admin.mail.import.wizard.{id}"));
    let (title, hint) = (text("title"), text("hint"));
    let start = also("start-many", "admin.mail.import.wizard.start", cx, start);
    let part = block(title, Some(hint), vec![start], cx);
    vec![
        part.child(super::within(&board.sheet.jobs, 240.))
            .into_any_element(),
    ]
}
/// The sources a mailbox may be copied from: two services whose servers are known, or any other server.
pub fn sources(cx: &App) -> Vec<Choice> {
    vec![
        Choice::from(("gmail", cx.text("admin.mail.add.gmail"))),
        Choice::from(("microsoft", cx.text("admin.mail.add.microsoft"))),
        Choice::from(("imap", cx.text("admin.mail.import.customImap"))),
    ]
}
fn start(board: &mut Page, window: &mut Window, cx: &mut Context<Page>) {
    let ways = [
        Choice::from(("tls", "TLS")),
        Choice::from(("starttls", "STARTTLS")),
        Choice::from(("none", cx.text("admin.mail.import.loopback"))),
    ];
    let form = Form::new(window, cx, |form| {
        let sources = sources(form.app());
        form.line("name", "admin.mail.import.wizard.jobName", "")
            .open("source", "admin.mail.import.imapProvider", "imap", sources)
            .line("host", "admin.mail.import.host", "")
            .hint("imap.example.com")
            .needed()
            .when("source", &["imap"])
            .one("way", "admin.mail.import.transport", "tls", ways.to_vec())
            .when("source", &["imap"])
            .number("port", "admin.mail.import.port", Some(993))
            .needed()
            .when("source", &["imap"])
            .heading("admin.mail.import.wizard.mappings")
            .note("admin.mail.import.wizard.csvHelp")
            .file("file", "admin.mail.import.wizard.csvFile")
            .lines("rows", "admin.mail.import.wizard.csvPaste", "")
            .hint("source@legacy.example,person@example.com")
            .lines("folders", "admin.mail.import.wizard.folderMap", "")
            .hint("OldProjects=Projects");
    });
    let empty = cx.text("admin.mail.import.wizard.csvEmpty");
    let ask = asking(
        "admin.mail.import.wizard.title",
        "admin.mail.import.wizard.start",
        cx,
    );
    let said = "admin.mailbox.importBegun";
    board.ask(
        ask.width(640.),
        form,
        said,
        window,
        cx,
        move |api, given| {
            let mut rows = given.text("rows");
            if let Some(path) = given.file("file") {
                let file = std::fs::read_to_string(&path).map_err(|_| gone(empty.clone()))?;
                rows = format!("{file}\n{rows}");
            }
            if rows.trim().is_empty() {
                return Err(gone(empty.clone()));
            }
            let source = given.text("source");
            let known = SERVERS.iter().find(|(id, _)| *id == source);
            let folders = given.apart("folders").into_iter().filter_map(|pair| {
                let (from, to) = pair.split_once('=')?;
                let (from, to) = (from.trim(), to.trim());
                (!from.is_empty() && !to.is_empty()).then(|| (from.to_owned(), to.to_owned()))
            });
            api.call::<ImportJobCreate>(&ImportJobCreateInput {
                name: given.some("name"),
                host: Some(known.map_or_else(|| given.text("host"), |(_, host)| (*host).into())),
                port: Some(if known.is_some() {
                    993
                } else {
                    given.whole("port").unwrap_or(993)
                }),
                security: Some(if known.is_some() {
                    "tls".into()
                } else {
                    given.text("way")
                }),
                provider: Some(source),
                folder_map: Some(folders.collect()),
                csv: Some(rows.trim().to_owned()),
                run_now: Some(true),
                ..Default::default()
            })
        },
    );
}

/// A migration beside the list: each mailbox of it, and what could not be copied.
struct One {
    id: String,
}
impl Sheet for One {
    type Read = Job;
    const FOLLOWS: &'static [&'static str] = &["mail.import"];

    fn read(&self, _: &Route, _: &App) -> Reading<Job> {
        let job_id = self.id.clone();
        reading(move |api| api.call::<ImportJobGet>(&ImportJobGetInput { job_id }))
    }
    fn title(&self, job: Option<&Job>, _: &App) -> SharedString {
        job.map(|job| job.name.clone().into()).unwrap_or_default()
    }
    fn actions(_: &Board<Self>, job: &Job, cx: &mut Context<Board<Self>>) -> Parts {
        let mut actions = vec![];
        let retries = ["queued", "failed", "completed_with_errors"];
        if retries.contains(&job.state.as_str()) {
            let id = job.id.clone();
            let label = "admin.mail.import.wizard.retry";
            actions.push(also("retry", label, cx, move |board, window, cx| {
                let input = ImportJobRetryInput {
                    job_id: id.clone(),
                    credentials: None,
                };
                let said = "admin.mailbox.importBegun";
                board.act(said, window, cx, move |api| {
                    api.call::<ImportJobRetry>(&input)
                });
            }));
        }
        if !matches!(job.state.as_str(), "completed" | "cancelled") {
            let id = job.id.clone();
            actions.push(also(
                "cancel",
                "admin.mailbox.stopMany",
                cx,
                move |board, window, cx| {
                    let words = (
                        cx.text("admin.mailbox.stopMany"),
                        cx.text("admin.mailbox.stopManyLead"),
                        cx.text("admin.mailbox.stopMany"),
                    );
                    let job_id = id.clone();
                    let said = "admin.mailbox.stopped";
                    board.sure(words, true, said, window, cx, move |api| {
                        let job_id = job_id.clone();
                        api.call::<ImportJobCancel>(&ImportJobCancelInput { job_id })
                    });
                },
            ));
        }
        actions
    }
    fn draw(_: &Board<Self>, job: &Job, _: &mut Window, cx: &mut Context<Board<Self>>) -> Body {
        let (words, tone) = standing(&job.state, cx);
        let host = job.source_host.clone().unwrap_or_default();
        let now = vec![
            (
                cx.text("admin.mail.import.host"),
                format!("{host}:{}", job.source_port.unwrap_or(993)).into(),
            ),
            (
                cx.text("admin.mailbox.begun"),
                when(Some(job.created_at as f64), cx),
            ),
            (cx.text("admin.mailbox.progress"), summary(job, cx)),
        ];
        let mut parts: Parts = vec![
            state(words, tone, cx).into_any_element(),
            facts(now, cx).into_any_element(),
        ];
        parts.extend(
            job.error
                .clone()
                .map(|error| note("error", error, Tone::Bad, cx).into_any_element()),
        );
        let items = job.items.iter().flatten();
        let rows = items.map(|item| {
            let state_name = cx.text(&format!("admin.mail.import.itemState.{}", item.state));
            let counts = [
                ("copied", item.messages_copied),
                ("skipped", item.messages_skipped),
                ("failed", item.messages_failed),
            ];
            let counts = counts.map(|(name, count)| {
                format!("{}: {count}", cx.text(&format!("admin.mail.import.{name}")))
            });
            let mut under = vec![counts.join(" \u{b7} ")];
            under.extend(item.folders.iter().map(|one| {
                let (from, to) = (&one.source_folder, &one.target_folder);
                format!("{from} \u{2192} {to}: {}/{}", one.copied, one.total)
            }));
            under.extend(item.errors.iter().map(|error| {
                let folder = error.folder.clone().map(|folder| format!("{folder}: "));
                format!("{}{}", folder.unwrap_or_default(), error.message)
            }));
            let name = format!("{} \u{2192} {}", item.source_address, item.target_address);
            let tone = if item.state == "failed" {
                Tone::Bad
            } else {
                Tone::Plain
            };
            let back = vec![state(state_name, tone, cx).into_any_element()];
            line(None, name, Some(under.join("\n").into()), back, cx).into_any_element()
        });
        let rows: Parts = rows.collect();
        if !rows.is_empty() {
            let title = cx.text("admin.mail.import.wizard.mappings");
            parts.push(
                block(title, None, vec![], cx)
                    .child(lines(rows, cx))
                    .into_any_element(),
            );
        }
        Body::Parts(parts)
    }
}
