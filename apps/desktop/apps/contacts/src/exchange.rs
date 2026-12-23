//! Contacts from a file and into one, and the address other programs keep in step with.

use crate::{Contacts, Place};
use gpui::{
    AppContext, ClipboardItem, Context, Entity, IntoElement, Render, SharedString, Window, div,
    prelude::*, px,
};
use gpui_component::button::Button;
use ows_api::contacts::{
    CsvImport, CsvImportInput, SourceExport, SourceExportInput, SourceImport, SourceImportInput,
};
use ows_ui::{
    Calls, Named, Paints, Words, Workspace, files,
    parts::{Ask, column, field, quiet, row, symbol, toast, toast_problem},
    pick::choice_button,
};
use std::path::PathBuf;

/// The largest files the server takes.
const VCARD: u64 = 256 * 1024;
const CSV: u64 = 512 * 1024;

/// A file to take contacts from. What it is, its name says.
struct Import {
    file: Option<(PathBuf, String)>,
    problem: Option<SharedString>,
}
impl Import {
    fn is_csv(path: &std::path::Path) -> bool {
        path.extension()
            .is_some_and(|ending| ending.eq_ignore_ascii_case("csv"))
    }
    fn choose(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        files::choose(false, window, cx, |this, mut paths, _, cx| {
            this.take(paths.remove(0), cx);
        });
    }
    fn take(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        let csv = Self::is_csv(&path);
        let (most, problem) = if csv {
            (CSV, "contacts.csvFileSize")
        } else {
            (VCARD, "contacts.fileSize")
        };
        let size = std::fs::metadata(&path)
            .map(|file| file.len())
            .unwrap_or(u64::MAX);
        let text = (size <= most)
            .then(|| std::fs::read_to_string(&path).ok())
            .flatten();
        self.problem = text.is_none().then(|| cx.text(problem));
        self.file = text.map(|text| (path, text));
        cx.notify();
    }
}
impl Render for Import {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let name = self
            .file
            .as_ref()
            .and_then(|(path, _)| Some(path.file_name()?.to_string_lossy().into_owned()));
        let paint = cx.paint();
        column()
            .gap(px(10.))
            .child(quiet(cx.text("contacts.importLead"), cx))
            .child(
                row()
                    .relative()
                    .gap(px(12.))
                    .p(px(16.))
                    .rounded(px(8.))
                    .border_1()
                    .border_dashed()
                    .border_color(paint.outline)
                    .on_drop(cx.listener(|this, paths: &gpui::ExternalPaths, _, cx| {
                        if let Some(path) = paths.paths().first() {
                            this.take(path.clone(), cx);
                        }
                    }))
                    .child(
                        Button::new("choose-file")
                            .outline()
                            .icon(symbol("upload_file").size(px(18.)))
                            .label(cx.text("contacts.chooseFile"))
                            .on_click(cx.listener(|this, _, window, cx| this.choose(window, cx)))
                            .named("choose-file"),
                    )
                    .children(name.map(|name| {
                        div()
                            .min_w_0()
                            .truncate()
                            .child(name.clone())
                            .named(format!("file {name}"))
                    }))
                    .named("import-place"),
            )
            .children(self.problem.clone().map(|problem| {
                div()
                    .relative()
                    .text_color(paint.error)
                    .child(problem)
                    .named("import-problem")
            }))
    }
}

/// What is exported, and as what.
struct Export {
    scopes: Vec<(&'static str, SharedString)>,
    scope: &'static str,
    format: &'static str,
}
impl Render for Export {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let formats = [
            ("google_csv", "contacts.formatGoogle"),
            ("outlook_csv", "contacts.formatOutlook"),
            ("vcard", "contacts.formatVcard"),
        ];
        let formats = formats.map(|(format, text)| (format, cx.text(text)));
        let (first, second) = (cx.entity(), cx.entity());
        column()
            .gap(px(14.))
            .child(field(
                cx.text("contacts.exportScope"),
                row().child(choice_button(
                    "scope",
                    &self.scope,
                    self.scopes.clone(),
                    move |scope, _, cx| {
                        first.update(cx, |this, cx| {
                            this.scope = scope;
                            cx.notify();
                        });
                    },
                )),
                cx,
            ))
            .child(field(
                cx.text("contacts.exportFormat"),
                row().child(choice_button(
                    "format",
                    &self.format,
                    formats.into(),
                    move |format, _, cx| {
                        second.update(cx, |this, cx| {
                            this.format = format;
                            cx.notify();
                        });
                    },
                )),
                cx,
            ))
    }
}

impl Contacts {
    pub(crate) fn ask_import(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let import = cx.new(|_| Import {
            file: None,
            problem: None,
        });
        let (shown, this) = (import.clone(), cx.entity());
        Ask::new(cx.text("contacts.import"), cx.text("contacts.import")).open(
            move |_, _| shown.clone().into_any_element(),
            move |window, cx| {
                let Some((path, text)) = import.read(cx).file.clone() else {
                    return false;
                };
                this.update(cx, |this, cx| {
                    this.take_file(Import::is_csv(&path), text, window, cx);
                });
                true
            },
            window,
            cx,
        );
    }
    fn take_file(&mut self, csv: bool, text: String, window: &Window, cx: &mut Context<Self>) {
        if csv {
            let input = CsvImportInput {
                csv: text,
                format: None,
            };
            return cx.call_in::<CsvImport>(
                window,
                input,
                |this, answer, window, cx| match answer {
                    Ok(done) => {
                        let words = [
                            ("created", done.created.into()),
                            ("existing", done.existing.into()),
                            ("labelsCreated", done.labels_created.into()),
                        ];
                        toast(cx.text_with("contacts.importedCsv", &words), window, cx);
                        this.show(Place::Mine, window, cx);
                        this.read(cx);
                    }
                    Err(error) => toast_problem(&error, window, cx),
                },
            );
        }
        let input = SourceImportInput { vcard: text };
        cx.call_in::<SourceImport>(window, input, |this, answer, window, cx| match answer {
            Ok(done) => {
                let words = [
                    ("created", done.created.into()),
                    ("existing", done.existing.into()),
                ];
                toast(cx.text_with("contacts.imported", &words), window, cx);
                this.show(Place::Mine, window, cx);
                this.read(cx);
            }
            Err(error) => toast_problem(&error, window, cx),
        });
    }

    pub(crate) fn ask_export(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let chosen: Vec<_> = if self.place.is_book() {
            self.chosen.iter().cloned().collect()
        } else {
            vec![]
        };
        let label = match &self.place {
            Place::Label(label) => Some(label.clone()),
            _ => None,
        };
        let mut scopes = vec![];
        if !chosen.is_empty() {
            let count = [("count", chosen.len().into())];
            scopes.push(("selected", cx.text_with("contacts.selection", &count)));
        }
        if let Some(label) = label.as_deref().and_then(|label| self.label(label)) {
            scopes.push(("label", SharedString::from(label.name.clone())));
        }
        scopes.push(("all", cx.text("contacts.exportAll")));
        scopes.push(("external", cx.text("contacts.shared")));
        let first = match &self.place {
            Place::External => "external",
            _ => scopes[0].0,
        };
        let export: Entity<Export> = cx.new(|_| Export {
            scopes,
            scope: first,
            format: "google_csv",
        });
        let (shown, this) = (export.clone(), cx.entity());
        Ask::new(cx.text("contacts.export"), cx.text("contacts.exportShort"))
            .width(440.)
            .open(
                move |_, _| shown.clone().into_any_element(),
                move |window, cx| {
                    let (scope, format) = {
                        let export = export.read(cx);
                        (export.scope, export.format)
                    };
                    let input = SourceExportInput {
                        format: format.to_owned(),
                        scope: Some(scope.to_owned()),
                        label_id: label.clone().filter(|_| scope == "label"),
                        ids: (scope == "selected").then(|| chosen.clone()),
                    };
                    this.update(cx, |_, cx| {
                        cx.call_in::<SourceExport>(window, input, |_, answer, window, cx| {
                            match answer {
                                Ok(made) => {
                                    let (count, content) = (made.count, made.content);
                                    files::place(
                                        &made.filename,
                                        window,
                                        cx,
                                        move |_, path, window, cx| {
                                            if std::fs::write(path, content).is_ok() {
                                                let count = [("count", count.into())];
                                                let said =
                                                    cx.text_with("contacts.exported", &count);
                                                toast(said, window, cx);
                                            } else {
                                                let said = cx.text("contacts.notSaved");
                                                let note =
                                        gpui_component::notification::Notification::error(said);
                                                gpui_component::WindowExt::push_notification(
                                                    window, note, cx,
                                                );
                                            }
                                        },
                                    );
                                }
                                Err(error) => toast_problem(&error, window, cx),
                            }
                        });
                    });
                    true
                },
                window,
                cx,
            );
    }

    /// The address with which other programs keep the person's contacts in step.
    pub(crate) fn ask_sync(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let address = format!("{}/workspace-api/carddav/", Workspace::of(cx).api.address());
        let copied = address.clone();
        Ask::new(cx.text("contacts.sync"), cx.text("contacts.copyAddress")).open(
            move |_, cx| {
                column()
                    .gap(px(12.))
                    .child(cx.text("contacts.syncLead"))
                    .child(field(
                        cx.text("contacts.syncAddress"),
                        div().child(address.clone()),
                        cx,
                    ))
                    .into_any_element()
            },
            move |window, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(copied.clone()));
                toast(cx.text("contacts.addressCopied"), window, cx);
                true
            },
            window,
            cx,
        );
    }
}
