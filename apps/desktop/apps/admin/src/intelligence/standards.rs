//! What the processes leave to other tools for process analysis, and what comes in from them.

use super::{count_at, processes::Processes};
use crate::common::*;
use base64::{Engine, engine::general_purpose::STANDARD};
use ows_api::models::{
    ProcessStandardsExport, ProcessStandardsExportInput, ProcessStandardsExportOutput as Exported,
    ProcessStandardsImport, ProcessStandardsImportInput,
};

type Page = Board<Processes>;
const FORMATS: [&str; 4] = ["ocel2_json", "ocel2_sqlite", "xes", "bpmn2"];
/// The most the server takes of a file, which the page says too.
const MOST: u64 = 10 * 1024 * 1024;

fn formats(cx: &App) -> Vec<Choice> {
    choices("admin.models.processes.standards.format.", FORMATS, cx)
}
pub fn export(board: &mut Page, window: &mut Window, cx: &mut Context<Page>) {
    let Some(read) = board.read.ready() else {
        return;
    };
    let everything = cx.text("admin.models.processes.standards.exportScopeAll");
    let mut scopes = vec![Choice::from((String::new(), everything))];
    scopes.extend(read.processes.iter().cloned());
    let formats = formats(cx);
    let form = Form::new(window, cx, |form| {
        let hint = form
            .app()
            .text("admin.models.processes.standards.flowIdPlaceholder");
        form.note("admin.models.processes.standards.exportHint")
            .pick(
                "process",
                "admin.models.processes.standards.exportScopeLabel",
                "",
                scopes,
            )
            .one(
                "format",
                "admin.models.processes.standards.formatLabel",
                "ocel2_json",
                formats,
            )
            .line("flow", "admin.models.processes.standards.flowIdLabel", "")
            .hint(hint)
            .when("format", &["bpmn2"]);
    });
    let label = "admin.models.processes.standards.exportButton";
    let ask = asking(label, "admin.processes.export", cx).width(580.);
    let work = |api: &Api, given: &Given| {
        let format = given.text("format");
        let flow = given.some("flow").filter(|_| format == "bpmn2");
        api.call::<ProcessStandardsExport>(&ProcessStandardsExportInput {
            process_id: given.some("process").filter(|_| flow.is_none()),
            flow_id: flow,
            format,
            ..Default::default()
        })
    };
    board.ask_then(ask, form, window, cx, work, |_, exported, window, cx| {
        let content = match exported.encoding.as_str() {
            "base64" => STANDARD.decode(&exported.content).unwrap_or_default(),
            _ => exported.content.clone().into_bytes(),
        };
        let name = exported.file_name.clone();
        let title = cx.text("admin.models.processes.standards.exportButton");
        tell(
            title,
            560.,
            move |_, cx| draw_exported(&exported, cx),
            window,
            cx,
        );
        files::keep(&name, content, window, cx);
    });
}
fn draw_exported(exported: &Exported, cx: &App) -> AnyElement {
    let given = [
        ("fileName", exported.file_name.clone().into()),
        ("bytes", exported.byte_length.into()),
    ];
    let ready = cx.text_with("admin.models.processes.standards.exportReady", &given);
    let given = [
        ("events", exported.event_count.into()),
        ("objects", exported.object_count.into()),
        ("cases", exported.case_count.into()),
        ("decisions", exported.decision_count.into()),
        ("evidence", exported.evidence_count.into()),
    ];
    let counts = cx.text_with("admin.models.processes.standards.exportCounts", &given);
    let mut body = column()
        .gap(px(8.))
        .child(words(ready))
        .child(quiet(counts, cx));
    if exported.partial {
        let partial = cx.text("admin.models.processes.standards.partialNotice");
        body = body.child(note("info", partial, Tone::Look, cx));
        body = body.children(
            exported
                .omitted_features
                .iter()
                .map(|one| words(one.clone())),
        );
    }
    body.children(exported.warnings.iter().map(|one| quiet(one.clone(), cx)))
        .into_any_element()
}
pub fn import(board: &mut Page, window: &mut Window, cx: &mut Context<Page>) {
    let form = Form::new(window, cx, |form| {
        form.note("admin.models.processes.standards.importHint")
            .file("file", "admin.models.processes.standards.fileUploadLabel")
            .needed()
            .help("admin.processes.importHelp")
            .line(
                "name",
                "admin.models.processes.standards.processNameLabel",
                "",
            );
    });
    let label = "admin.models.processes.standards.importButton";
    let too_large = cx.text("admin.models.processes.standards.fileTooLarge");
    let unread = cx.text("admin.models.processes.standards.fileReadFailed");
    let work = move |api: &Api, given: &Given| {
        let path = given.file("file").ok_or_else(|| gone(unread.clone()))?;
        let size = path.metadata().map(|about| about.len()).unwrap_or_default();
        if size > MOST {
            return Err(gone(too_large.clone()));
        }
        let content = std::fs::read(&path).map_err(|_| gone(unread.clone()))?;
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned());
        let name = name.unwrap_or_default();
        let ending = path
            .extension()
            .map(|ending| ending.to_string_lossy().to_lowercase());
        let format = match ending.as_deref() {
            Some("sqlite" | "db") => "ocel2_sqlite",
            Some("xes") => "xes",
            Some("bpmn" | "xml") => "bpmn2",
            _ => "ocel2_json",
        };
        let payload = if format == "ocel2_sqlite" {
            STANDARD.encode(content)
        } else {
            String::from_utf8(content).map_err(|_| gone(unread.clone()))?
        };
        api.call::<ProcessStandardsImport>(&ProcessStandardsImportInput {
            format: format.into(),
            payload,
            source_name: name,
            process_name: given.some("name"),
            process_slug: None,
        })
    };
    let ask = asking(label, "admin.processes.import", cx).width(560.);
    board.ask_then(
        ask,
        form,
        window,
        cx,
        work,
        |board, imported, window, cx| {
            let count = |place: &str| count_at(&imported.import_record, place);
            let given = [
                ("process", imported.process.name.clone().into()),
                ("cases", count("/caseCount").into()),
                ("events", count("/eventCount").into()),
                ("objects", count("/objectCount").into()),
            ];
            let done = cx.text_with("admin.models.processes.standards.importDone", &given);
            board.touched(cx);
            if imported.warnings.is_empty() {
                return toast(done, window, cx);
            }
            let title = cx.text("admin.models.processes.standards.warningsTitle");
            let warnings = imported.warnings;
            let body = move |_: &mut Window, _: &mut App| {
                column()
                    .gap(px(8.))
                    .child(words(done.clone()))
                    .children(warnings.iter().map(|one| words(one.clone())))
                    .into_any_element()
            };
            tell(title, 560., body, window, cx);
        },
    );
}
