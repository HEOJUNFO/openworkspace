//! Security, Data import: files, calendars and contacts that were exported elsewhere, looked through first, and then
//! taken in for a member, apart from the page.

use crate::common::*;
use base64::Engine;
use ows_api::admin::{
    ImportCancel, ImportCancelInput, ImportGet, ImportGetInput, ImportList, ImportListInput,
    ImportPreview, ImportPreviewInput, ImportStart, ImportStartInput,
    import_get::{Import, Item},
    import_preview::File,
};
use ows_client::CallError;
use ows_ui::when::size;
use std::{fs, path::PathBuf};

const SOURCES: [&str; 5] = ["auto", "google_takeout", "feishu", "dingtalk", "files"];
const FILTERS: [&str; 4] = ["all", "importable", "skipped", "failed"];
/// The most the server takes at once, in bytes.
const MOST: u64 = 32 * 1024 * 1024;

pub struct Imports {
    form: Entity<Form>,
    chosen: Vec<PathBuf>,
    list: Entity<Records<Import>>,
}

fn state_text(import: &Import, cx: &App) -> SharedString {
    cx.text(&format!("admin.workspace.import.status.{}", import.status))
}
fn state_tone(status: &str) -> Tone {
    match status {
        "completed" | "succeeded" | "will_import" => Tone::Good,
        "failed" | "completed_with_errors" => Tone::Bad,
        "will_skip" | "skipped" | "expired" => Tone::Look,
        _ => Tone::Plain,
    }
}
fn counts(import: &Import, cx: &App) -> SharedString {
    let counts = &import.counts;
    if import.status == "preview" {
        let words = [
            ("willImport", counts.will_import.into()),
            ("willSkip", counts.will_skip.into()),
        ];
        return cx.text_with("admin.workspace.import.historyPreviewCounts", &words);
    }
    let words = [
        ("succeeded", counts.succeeded.into()),
        ("skipped", counts.skipped.into()),
        ("failed", counts.failed.into()),
    ];
    cx.text_with("admin.workspace.import.historyDoneCounts", &words)
}

impl Made for Imports {
    fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let sources = choices("admin.workspace.import.source.", SOURCES, cx);
        let people = Known::colleagues("", cx);
        let form = Form::new(window, cx, |form| {
            let auto = form
                .app()
                .text("admin.workspace.import.destinationFolderPlaceholder");
            form.one(
                "source",
                "admin.workspace.import.sourceLabel",
                "auto",
                sources,
            )
            .pick("member", "admin.workspace.import.targetMember", "", people)
            .help("admin.import.myself")
            .line("folder", "admin.workspace.import.destinationFolder", "")
            .hint(auto)
            .yes("convert", "admin.workspace.import.convertOffice", true);
        });
        let opened = on(cx, |board: &mut Board<Self>, id: String, window, cx| {
            open_report(board, id, window, cx);
        });
        let list = cx.new(|cx| {
            Records::<Import>::new(
                |import| import.id.clone(),
                |api, _| {
                    let input = ImportListInput {
                        limit: Some(20),
                        ..Default::default()
                    };
                    Ok(api.call::<ImportList>(&input)?.into())
                },
                window,
                cx,
            )
            .column("admin.workspace.import.colArchive", |import, _| {
                import.archive_name.clone().into()
            })
            .drawn(|import, cx| {
                let source = format!("admin.workspace.import.source.{}", import.source_detected);
                two(import.archive_name.clone(), cx.text(&source), cx)
            })
            .column("admin.workspace.import.colTarget", |import, _| {
                import.target_user.name.clone().into()
            })
            .wide(150.)
            .column("admin.workspace.import.colStatus", state_text)
            .drawn(|import, cx| chip_in(state_text(import, cx), state_tone(&import.status), cx))
            .wide(140.)
            .column("admin.workspace.import.colSummary", counts)
            .column("admin.workspace.import.colDate", |import, cx| {
                when(Some(import.created_at), cx)
            })
            .by(|import| import.created_at)
            .wide(170.)
            .opens(move |import, window, cx| opened(import.id.clone(), window, cx))
            .says("upload", "admin.import.none", None)
            .follows(&["admin.import.", "workspace.task."], cx)
        });
        Self {
            form,
            chosen: vec![],
            list,
        }
    }
}
fn open_report(
    board: &mut Board<Imports>,
    id: String,
    window: &mut Window,
    cx: &mut Context<Board<Imports>>,
) {
    board
        .sheet
        .list
        .update(cx, |list, cx| list.mark(Some(id.clone()), cx));
    board.beside::<Report>(id.clone(), window, cx, |_, _| Report { id, filter: "all" });
}

impl Sheet for Imports {
    type Read = ();
    fn read(&self, _: &Route, _: &App) -> Reading<()> {
        nothing()
    }
    fn title(&self, _: Option<&()>, cx: &App) -> SharedString {
        cx.text("admin.dataImport.title")
    }
    fn width(&self) -> f32 {
        1080.
    }
    fn tabs(&self, _: &()) -> Vec<(&'static str, &'static str)> {
        vec![
            ("new", "admin.workspace.import.runPreview"),
            ("history", "admin.workspace.import.historyTitle"),
        ]
    }
    fn draw(board: &Board<Self>, _: &(), _: &mut Window, cx: &mut Context<Board<Self>>) -> Body {
        if board.tab() == "history" {
            return filling(vec![], board.sheet.list.clone());
        }
        let chosen = &board.sheet.chosen;
        let total = chosen.iter().filter_map(|path| fs::metadata(path).ok());
        let total: u64 = total.map(|file| file.len()).sum();
        let words = [
            ("count", chosen.len().into()),
            ("size", size(total as i64).into()),
        ];
        let summary = (!chosen.is_empty()).then(|| {
            quiet(
                cx.text_with("admin.workspace.import.selectedSummary", &words),
                cx,
            )
        });
        let choose = press("choose", "admin.workspace.import.filePickerLabel", cx)
            .icon(gpui_component::IconName::File)
            .on_click(cx.listener(|_, _, window, cx| {
                files::choose(true, window, cx, |board: &mut Board<Self>, paths, _, cx| {
                    board.sheet.chosen = paths;
                    cx.notify();
                });
            }));
        let look = first("preview", "admin.workspace.import.runPreview", cx, preview);
        let title = cx.text("admin.workspace.import.runPreview");
        Body::Parts(vec![
            lead("admin.dataImport.lead", cx),
            block(
                title,
                Some(cx.text("admin.workspace.import.chatExcludedNote")),
                vec![],
                cx,
            )
            .child(row().gap(px(10.)).child(choose).children(summary))
            .child(board.sheet.form.clone())
            .child(row().child(look))
            .into_any_element(),
        ])
    }
    fn again(&mut self, cx: &mut Context<Board<Self>>) {
        self.list.update(cx, |list, cx| list.again(cx));
    }
}
fn preview(board: &mut Board<Imports>, window: &mut Window, cx: &mut Context<Board<Imports>>) {
    let chosen = board.sheet.chosen.clone();
    if chosen.is_empty() {
        toast(cx.text("admin.workspace.import.pickFilesFirst"), window, cx);
        return;
    }
    let large = with(
        "admin.workspace.import.batchTooLarge",
        "limit",
        size(MOST as i64),
        cx,
    );
    let form = board.sheet.form.clone();
    let work = move |api: &Api, given: &Given| {
        let total = chosen.iter().filter_map(|path| fs::metadata(path).ok());
        if total.map(|file| file.len()).sum::<u64>() > MOST {
            return Err(gone(large));
        }
        let mut input = ImportPreviewInput {
            source: Some(given.text("source")),
            target_user_id: given.some("member"),
            destination_folder_name: given.some("folder"),
            convert_office: Some(given.yes("convert")),
            ..Default::default()
        };
        let name = |path: &PathBuf| {
            let name = path.file_name().unwrap_or_default();
            name.to_string_lossy().into_owned()
        };
        let content = |path: &PathBuf| {
            let bytes = fs::read(path);
            let bytes = bytes.map_err(|error| CallError::Unreadable(error.to_string()))?;
            Ok::<_, CallError>(base64::engine::general_purpose::STANDARD.encode(bytes))
        };
        input.archive_name = chosen.first().map(name);
        match chosen.as_slice() {
            [archive] if name(archive).to_lowercase().ends_with(".zip") => {
                input.archive_base64 = Some(content(archive)?);
            }
            paths => {
                let files = paths.iter().map(|path| {
                    Ok(File {
                        path: name(path),
                        content_base64: content(path)?,
                        ..Default::default()
                    })
                });
                input.files = Some(files.collect::<Answer<_>>()?);
            }
        }
        api.call::<ImportPreview>(&input)
    };
    board.send(&form, window, cx, work, |board, import, window, cx| {
        board.sheet.chosen.clear();
        board.touched(cx);
        open_report(board, import.id, window, cx);
        toast(
            cx.text("admin.workspace.import.previewReadyNotice"),
            window,
            cx,
        );
    });
}

/// An import, beside the page: what is in it, what will become of each thing or did, and its start.
struct Report {
    id: String,
    filter: &'static str,
}
impl Sheet for Report {
    type Read = Import;
    const FOLLOWS: &'static [&'static str] = &["admin.import.", "workspace.task."];

    fn read(&self, _: &Route, _: &App) -> Reading<Import> {
        let id = self.id.clone();
        reading(move |api| api.call::<ImportGet>(&ImportGetInput { id }))
    }
    fn title(&self, read: Option<&Import>, _: &App) -> SharedString {
        read.map(|import| import.archive_name.clone().into())
            .unwrap_or_default()
    }
    fn draw(
        board: &Board<Self>,
        import: &Import,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let source = format!("admin.workspace.import.source.{}", import.source_detected);
        let words = [
            ("source", cx.text(&source).to_string().into()),
            ("target", import.target_user.name.clone().into()),
        ];
        let mut parts = vec![
            row()
                .gap(px(8.))
                .child(state(
                    state_text(import, cx),
                    state_tone(&import.status),
                    cx,
                ))
                .child(quiet(
                    cx.text_with("admin.workspace.import.jobMeta", &words),
                    cx,
                ))
                .into_any_element(),
            draw_counts(import, cx),
        ];
        let refused = import.quota_check.as_ref().filter(|quota| !quota.allowed);
        if let Some(quota) = refused {
            let words = quota.reason.clone().map(SharedString::from);
            let otherwise = "admin.workspace.import.quotaExceededFallback";
            let words = words.unwrap_or_else(|| cx.text(otherwise));
            parts.push(note("warning", words, Tone::Bad, cx).into_any_element());
        }
        for warning in &import.warnings {
            parts.push(note("info", warning.clone(), Tone::Look, cx).into_any_element());
        }
        parts.extend(draw_actions(import, cx));
        parts.push(draw_items(import, board.sheet.filter, cx));
        Body::Parts(parts)
    }
}
fn draw_counts(import: &Import, cx: &App) -> AnyElement {
    let (counts, looked) = (&import.counts, import.status == "preview");
    let skipped = if looked {
        counts.will_skip
    } else {
        counts.skipped
    };
    let mut tiles = vec![
        ("admin.workspace.import.statDriveFiles", counts.drive_files),
        (
            "admin.workspace.import.statCalendarEvents",
            counts.calendar_events,
        ),
        ("admin.workspace.import.statContacts", counts.contacts),
        ("admin.workspace.import.statSkipped", skipped),
    ];
    if !looked {
        tiles.push(("admin.workspace.import.statSucceeded", counts.succeeded));
        tiles.push(("admin.workspace.import.statFailed", counts.failed));
    }
    let tiles = tiles.into_iter().map(|(label, count)| {
        figure(cx.text(label), count.to_string(), None, cx).into_any_element()
    });
    figures(tiles.collect()).into_any_element()
}
fn draw_actions(import: &Import, cx: &mut Context<Board<Report>>) -> Option<AnyElement> {
    let (one, other) = (import.id.clone(), import.id.clone());
    let going = matches!(import.status.as_str(), "queued" | "running");
    if !going && import.status != "preview" {
        return None;
    }
    let refused = import
        .quota_check
        .as_ref()
        .is_some_and(|quota| !quota.allowed);
    let label = "admin.workspace.import.startQueuedImport";
    let start = first("start", label, cx, move |board, window, cx| {
        let id = one.clone();
        board.act(
            "admin.workspace.import.startedNotice",
            window,
            cx,
            move |api| api.call::<ImportStart>(&ImportStartInput { id }),
        );
    });
    let label = if going {
        "admin.workspace.import.cancelJob"
    } else {
        "admin.workspace.import.cancelPreview"
    };
    let cancel = also("cancel-import", label, cx, move |board, window, cx| {
        let id = other.clone();
        board.act(
            "admin.workspace.import.cancelledNotice",
            window,
            cx,
            move |api| api.call::<ImportCancel>(&ImportCancelInput { id }),
        );
    });
    let may = !going && !refused && import.counts.will_import > 0;
    let buttons = row()
        .gap(px(8.))
        .children(may.then_some(start))
        .child(cancel);
    Some(buttons.into_any_element())
}
fn draw_items(
    import: &Import,
    filter: &'static str,
    cx: &mut Context<Board<Report>>,
) -> AnyElement {
    let fits = |item: &&Item| match filter {
        "importable" => matches!(item.status.as_str(), "will_import" | "succeeded"),
        "skipped" => matches!(item.status.as_str(), "will_skip" | "skipped"),
        "failed" => item.status == "failed",
        _ => true,
    };
    let view = cx.weak_entity();
    let filters = FILTERS.map(|filter| {
        (
            filter,
            cx.text(&format!("admin.workspace.import.filter.{filter}")),
        )
    });
    let choose =
        ows_ui::pick::choice_button("filter", &filter, filters.into(), move |filter, _, cx| {
            let _ = view.update(cx, |board, cx| {
                board.sheet.filter = filter;
                cx.notify();
            });
        });
    let items = import.items.iter().flatten().filter(fits).map(|item| {
        let app = cx.text(&format!(
            "admin.workspace.import.targetApp.{}",
            item.target_app
        ));
        let place = item.target_path.clone().unwrap_or_default();
        let mut under: Vec<SharedString> = vec![format!("{app} {place}").into()];
        if let Some(reason) = &item.reason {
            under.push(reason.clone().into());
        } else if let Some(count) = item.created_count {
            let words = [("count", count.into())];
            under.push(cx.text_with("admin.workspace.import.createdCountLabel", &words));
        }
        let words = cx.text(&format!(
            "admin.workspace.import.itemStatus.{}",
            item.status
        ));
        let back = state(words, state_tone(&item.status), cx).into_any_element();
        line(None, item.source_path.clone(), under, vec![back], cx).into_any_element()
    });
    let items: Parts = items.collect();
    let none = items
        .is_empty()
        .then(|| quiet(cx.text("admin.workspace.import.noMatchingItems"), cx));
    let title = cx.text("admin.workspace.import.colSourcePath");
    block(title, None, vec![choose.into_any_element()], cx)
        .children(none)
        .child(lines(items, cx))
        .into_any_element()
}
