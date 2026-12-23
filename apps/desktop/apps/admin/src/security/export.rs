//! Security, Data export: the organization's data, app by app, in one archive that is made apart from the page, kept
//! for some days, and can be checked against what it says is in it.

use crate::common::*;
use ows_api::admin::{
    ExportCancel, ExportCancelInput, ExportCreate, ExportCreateInput, ExportDelete,
    ExportDeleteInput, ExportGet, ExportGetInput, ExportList, ExportListInput, ExportSources,
    ExportSourcesInput, export_get::Export, export_sources::Export as Source,
};
use ows_client::CallError;
use ows_ui::when::size;
use std::{fs::File, io, path::Path};

pub struct Exports {
    list: Entity<Records<Export>>,
}

fn state_text(export: &Export, cx: &App) -> SharedString {
    cx.text(&format!("admin.dataExport.status.{}", export.status))
}
fn is_going(export: &Export) -> bool {
    matches!(export.status.as_str(), "queued" | "running")
}
fn app_names(apps: &[String], cx: &App) -> SharedString {
    let names = apps.iter().map(|app| {
        let name = cx.language().text_if(&format!("admin.reports.app.{app}"));
        name.map_or_else(|| app.clone(), |name| name.to_string())
    });
    names.collect::<Vec<_>>().join(", ").into()
}
fn archive(export: &Export, cx: &App) -> SharedString {
    let (Some(files), Some(bytes)) = (export.file_count, export.archive_size) else {
        return SharedString::default();
    };
    let words = [("files", files.into()), ("size", size(bytes).into())];
    cx.text_with("admin.dataExport.archiveSummary", &words)
}
fn save(api: &Api, address: &str, path: &Path) -> Answer<()> {
    let lost = |error: io::Error| CallError::Unreadable(error.to_string());
    let (_, mut content) = api.open(address)?;
    let mut file = File::create(path).map_err(lost)?;
    io::copy(&mut content, &mut file).map_err(lost)?;
    Ok(())
}

impl Made for Exports {
    fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let download = on_one(cx, |_: &mut Board<Self>, export: Export, window, cx| {
            let Some(address) = export.download_url else {
                return;
            };
            let name = format!("open-workspace-export-{}.zip", export.id);
            files::place(&name, window, cx, move |board, path, window, cx| {
                board.act("admin.dataExport.saved", window, cx, move |api| {
                    save(api, &address, &path)
                });
            });
        });
        let look = on_one(cx, |board: &mut Board<Self>, export: Export, window, cx| {
            let id = export.id;
            let work = move |api: &Api| api.call::<ExportGet>(&ExportGetInput { id });
            board.act_then(window, cx, work, |_, export, window, cx| {
                show_manifest(export, window, cx);
            });
        });
        let cancel = on_one(cx, |board: &mut Board<Self>, export: Export, window, cx| {
            let id = export.id;
            board.act("admin.dataExport.cancelledNotice", window, cx, move |api| {
                api.call::<ExportCancel>(&ExportCancelInput { id })
            });
        });
        let delete = on_one(cx, |board: &mut Board<Self>, export: Export, window, cx| {
            let words = (
                cx.text("admin.dataExport.deleteTitle"),
                cx.text("admin.dataExport.deleteLead"),
                cx.text("admin.dataExport.delete"),
            );
            let said = "admin.dataExport.deletedNotice";
            board.sure(words, true, said, window, cx, move |api| {
                let id = export.id.clone();
                api.call::<ExportDelete>(&ExportDeleteInput { id })
            });
        });
        let list = cx.new(|cx| {
            Records::<Export>::new(
                |export| export.id.clone(),
                |api, _| {
                    let input = ExportListInput {
                        limit: Some(50),
                        ..Default::default()
                    };
                    Ok(api.call::<ExportList>(&input)?.into())
                },
                window,
                cx,
            )
            .column("admin.dataExport.apps", |export, cx| {
                app_names(&export.apps, cx)
            })
            .drawn(|export, cx| {
                let scope = export.scope.as_deref().unwrap_or("organization");
                let scope = cx.text(&format!("admin.audit.takeoutScope.{scope}"));
                let under = format!("{} \u{b7} {scope}", export.requested_by.name);
                two(app_names(&export.apps, cx), under, cx)
            })
            .column("admin.dataExport.status", state_text)
            .drawn(|export, cx| {
                let tone = match export.status.as_str() {
                    "ready" => Tone::Good,
                    "failed" => Tone::Bad,
                    "queued" | "running" => Tone::Look,
                    _ => Tone::Plain,
                };
                let words = export.error.clone().filter(|_| export.status == "failed");
                column()
                    .gap(px(2.))
                    .child(chip_in(state_text(export, cx), tone, cx))
                    .children(words.map(|words| quiet(words, cx).truncate()))
                    .into_any_element()
            })
            .wide(150.)
            .column("admin.dataExport.archive", archive)
            .wide(160.)
            .column("admin.dataExport.created", |export, cx| {
                when(Some(export.created_at), cx)
            })
            .by(|export| export.created_at)
            .wide(170.)
            .column("admin.dataExport.expires", |export, cx| {
                day(export.expires_at, cx)
            })
            .wide(120.)
            .act(
                "download",
                "download",
                "admin.dataExport.download",
                download,
            )
            .may(|export, _| export.status == "ready" && export.download_url.is_some())
            .act("manifest", "description", "admin.dataExport.manifest", look)
            .may(|export, _| export.status == "ready")
            .act("cancel", "close", "admin.dataExport.cancel", cancel)
            .may(|export, _| is_going(export))
            .act("delete", "delete", "admin.dataExport.delete", delete)
            .may(|export, _| !is_going(export))
            .says("download", "admin.dataExport.none", None)
            .follows(&["admin.export.", "workspace.task."], cx)
        });
        Self { list }
    }
}
fn show_manifest(export: Export, window: &mut Window, cx: &mut App) {
    tell(
        cx.text("admin.dataExport.manifestTitle"),
        760.,
        move |_, cx| {
            let sum = export.archive_sha256.clone().unwrap_or_default();
            let entries = export
                .manifest
                .iter()
                .flat_map(|manifest| &manifest.entries);
            let entries = entries.map(|entry| {
                vec![
                    words(entry.path.clone()),
                    words(size(entry.size)),
                    words(entry.sha256.get(..16).unwrap_or(&entry.sha256).to_owned()),
                ]
            });
            let titles = vec![
                (cx.text("admin.dataExport.entryPath"), None),
                (cx.text("admin.dataExport.entrySize"), Some(90.)),
                (cx.text("admin.dataExport.entrySha256"), Some(170.)),
            ];
            column()
                .gap(px(12.))
                .child(quiet(cx.text("admin.dataExport.archiveSha256"), cx))
                .child(copied("copy-sum", sum, cx))
                .child(table(titles, entries.collect(), cx))
                .into_any_element()
        },
        window,
        cx,
    );
}

impl Sheet for Exports {
    type Read = Vec<Source>;
    fn read(&self, _: &Route, _: &App) -> Reading<Vec<Source>> {
        reading(|api| api.call::<ExportSources>(&ExportSourcesInput {}))
    }
    fn title(&self, _: Option<&Vec<Source>>, cx: &App) -> SharedString {
        cx.text("admin.dataExport.title")
    }
    fn width(&self) -> f32 {
        1080.
    }
    fn actions(_: &Board<Self>, sources: &Vec<Source>, cx: &mut Context<Board<Self>>) -> Parts {
        let sources = sources.clone();
        vec![
            also(
                "audit",
                "admin.dataExport.viewAudit",
                cx,
                |_, window, cx| {
                    let audit = Route::of(["admin", "p", "console.audit"]);
                    open(audit.with("family", "takeout"), window, cx);
                },
            ),
            also("refresh", "admin.dataExport.refresh", cx, |board, _, cx| {
                board.touched(cx)
            }),
            first(
                "start",
                "admin.dataExport.start",
                cx,
                move |board, window, cx| {
                    start(board, &sources, window, cx);
                },
            ),
        ]
    }
    fn draw(
        board: &Board<Self>,
        _: &Vec<Source>,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let words = cx.text("admin.dataExport.privacyNote");
        let above = vec![
            lead("admin.dataExport.lead", cx),
            note("shield", words, Tone::Plain, cx).into_any_element(),
        ];
        filling(above, board.sheet.list.clone())
    }
    fn again(&mut self, cx: &mut Context<Board<Self>>) {
        self.list.update(cx, |list, cx| list.again(cx));
    }
}
fn start(
    board: &mut Board<Exports>,
    sources: &[Source],
    window: &mut Window,
    cx: &mut Context<Board<Exports>>,
) {
    let on = sources.iter().filter(|source| source.enabled);
    let on: Vec<_> = on.map(|source| source.id.clone()).collect();
    let apps = sources.iter().map(|source| {
        let lead = if source.enabled {
            source.description.clone().into()
        } else {
            cx.text("admin.dataExport.appDisabled")
        };
        Choice::from((source.id.clone(), source.name.clone())).with(lead)
    });
    let apps = apps.collect();
    let form = Form::new(window, cx, |form| {
        form.note("admin.dataExport.startLead")
            .ticks("apps", "admin.dataExport.selectApps", on, apps)
            .needed()
            .number("days", "admin.dataExport.retentionDays", Some(30))
            .needed();
    });
    let ask = asking(
        "admin.dataExport.startTitle",
        "admin.dataExport.startConfirm",
        cx,
    );
    let said = "admin.dataExport.startedNotice";
    board.ask(ask, form, said, window, cx, |api, given| {
        api.call::<ExportCreate>(&ExportCreateInput {
            apps: Some(given.many("apps")),
            retention_days: given.whole("days"),
            ..Default::default()
        })
    });
}
