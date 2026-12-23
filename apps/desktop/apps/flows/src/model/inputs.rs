//! What the inputs of certain steps mean: which hold a file and of what kind, and which name a place in a spreadsheet.
//! The counterpart of the page's `contracts/action-inputs.ts`; a field's meaning belongs to the capability, so a task's
//! or an approval's id is never taken for a file.

use super::expression::is_expression;
use serde_json::{Map, Value, json};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    File,
    Entry,
    Folder,
    Document,
    Workbook,
    Data,
    Presentation,
    Source,
    Office,
    Base,
    Board,
    Image,
    Picture,
    Upload,
    Translatable,
    Pdf,
    Meeting,
    Exported,
}

const DOCUMENTS: &[&str] = &["doc", "smartdoc"];
const SOURCES: &[&str] = &["doc", "smartdoc", "slide"];
const OFFICE: &[&str] = &["doc", "smartdoc", "slide", "sheet", "base", "board"];

impl Target {
    pub fn label(self) -> &'static str {
        match self {
            Self::File => "flows.drive.target.file",
            Self::Entry => "flows.drive.target.entry",
            Self::Folder => "flows.drive.target.folder",
            Self::Document => "flows.drive.target.document",
            Self::Workbook => "flows.drive.target.workbook",
            Self::Data => "flows.drive.target.data",
            Self::Presentation => "flows.drive.target.presentation",
            Self::Source => "flows.drive.target.source",
            Self::Office => "flows.drive.target.office",
            Self::Base => "flows.drive.target.base",
            Self::Board => "flows.drive.target.board",
            Self::Image => "flows.drive.target.image",
            Self::Picture => "flows.drive.target.picture",
            Self::Upload => "flows.drive.target.upload",
            Self::Translatable => "flows.drive.target.translatable",
            Self::Pdf => "flows.drive.target.pdf",
            Self::Meeting => "flows.drive.target.meeting",
            Self::Exported => "flows.drive.target.exported",
        }
    }
    /// The kinds of file that may be chosen; none means any.
    fn kinds(self) -> &'static [&'static str] {
        match self {
            Self::File | Self::Entry => &[],
            Self::Folder => &["folder", "project"],
            Self::Document => DOCUMENTS,
            Self::Workbook => &["sheet"],
            Self::Data => &["sheet", "base"],
            Self::Presentation => &["slide"],
            Self::Source => SOURCES,
            Self::Office => OFFICE,
            Self::Base => &["base"],
            Self::Board => &["board"],
            Self::Image => &["image"],
            Self::Translatable => &["doc", "smartdoc", "slide", "sheet"],
            Self::Meeting => &["doc", "smartdoc", "slide", "sheet", "upload"],
            Self::Picture | Self::Upload | Self::Pdf | Self::Exported => &["upload"],
        }
    }
    /// Whether a file of the person's Drive fits.
    pub fn accepts(self, file: &Value) -> bool {
        let kind = file["kind"].as_str().unwrap_or_default();
        if matches!(kind, "folder" | "project") {
            return matches!(self, Self::Folder | Self::Entry);
        }
        let kinds = self.kinds();
        if !kinds.is_empty() && !kinds.contains(&kind) {
            return false;
        }
        let media = file["mediaType"].as_str().unwrap_or_default();
        match self {
            Self::Picture => matches!(media, "image/png" | "image/jpeg" | "image/webp"),
            Self::Upload => media.starts_with("image/"),
            Self::Pdf => media == "application/pdf",
            Self::Meeting => kind != "upload" || media == "application/pdf",
            _ => true,
        }
    }
}

const FIELDS: &[(Target, &str, &[&str])] = &[
    (
        Target::Folder,
        "folder",
        &[
            "drive.file.list",
            "drive.file.search",
            "drive.file.update",
            "drive.file.move.batch",
            "drive.folder.create",
            "drive.pdf.spoken",
            "sites.project.create",
            "automation.ai.document",
            "automation.ai.research",
            "forms.form.create",
            "forms.ai.draft",
            "media.image.create",
            "media.image.export",
            "translation.document.create",
        ],
    ),
    (
        Target::Folder,
        "folderId",
        &["drive.ai.organize.preview", "copilot.deck.create"],
    ),
    (Target::Folder, "targetFolderId", &["drive.publish.request"]),
    (
        Target::Folder,
        "destinationFolderId",
        &["admin.import.preview"],
    ),
    (
        Target::Entry,
        "id",
        &[
            "drive.file.read",
            "drive.file.update",
            "drive.file.trash",
            "drive.file.label.list",
            "drive.file.label.set",
            "drive.file.label.remove",
        ],
    ),
    (Target::Entry, "ids", &["drive.file.move.batch"]),
    (
        Target::File,
        "id",
        &[
            "drive.file.copy",
            "drive.file.part.list",
            "drive.file.part.get",
            "drive.file.part.put",
            "drive.file.part.fromimage",
            "drive.file.sent.list",
            "drive.file.space.get",
            "drive.file.space.free",
            "drive.file.lock",
            "drive.file.unlock",
            "drive.file.versions",
            "drive.draft.keep",
            "drive.draft.get",
            "drive.draft.discard",
            "drive.draft.copy",
            "drive.source.unmount",
        ],
    ),
    (
        Target::File,
        "fileId",
        &[
            "drive.approval.request",
            "drive.approval.list",
            "models.disclosure.inspect",
        ],
    ),
    (Target::File, "sourceFileId", &["drive.publish.request"]),
    (Target::File, "supersedesFileId", &["drive.publish.request"]),
    (
        Target::File,
        "driveFileId",
        &["projects.policy.createDraft", "projects.policy.updateDraft"],
    ),
    (Target::File, "fileIds", &["drive.ai.organize.preview"]),
    (
        Target::File,
        "selectedFileIds",
        &["drive.ai.organize.apply"],
    ),
    (
        Target::File,
        "file",
        &["chat.file.grant", "mail.card.check"],
    ),
    (
        Target::File,
        "files",
        &[
            "drive.file.access.check",
            "chat.message.send",
            "chat.file.check",
            "chat.file.grant",
            "automation.mentiontask.dispatch",
            "meet.meeting.create",
            "meet.meeting.update",
            "meet.message.post",
            "meet.assistant.ask",
            "meet.agent.ask",
        ],
    ),
    (Target::File, "attachments", &["copilot.run.start"]),
    (
        Target::File,
        "sourceFiles",
        &[
            "copilot.gem.create",
            "copilot.gem.update",
            "copilot.research.create",
        ],
    ),
    (
        Target::Meeting,
        "file",
        &[
            "meet.present.start",
            "meet.present.view",
            "meet.present.narrate",
        ],
    ),
    (Target::Document, "file", &["chat.meeting.minutes.post"]),
    (Target::Document, "document", &["minutes.summary.notify"]),
    (Target::Translatable, "id", &["translation.document.create"]),
    (Target::File, "sources", &["copilot.deck.create"]),
    (Target::Upload, "file", &["media.image.create"]),
    (
        Target::Image,
        "id",
        &[
            "media.image.get",
            "media.image.transform",
            "media.image.reset",
            "media.image.export",
            "media.image.background.remove",
            "media.image.edit",
            "media.image.text.set",
        ],
    ),
    (Target::Image, "source", &["drive.file.part.fromimage"]),
    (
        Target::Pdf,
        "id",
        &["drive.pdf.read", "drive.pdf.ask", "drive.pdf.spoken"],
    ),
    (Target::Workbook, "sheetFileId", &["forms.sheet.link"]),
    (Target::Base, "baseFileId", &["forms.form.create"]),
    (Target::Workbook, "file", &["automation.table.find"]),
    (Target::Data, "targetFileId", &["automation.datasync.sync"]),
];

pub fn target(action: &str, key: &str) -> Option<Target> {
    let Some(tool) = action.strip_prefix("office.") else {
        let fields = FIELDS.iter();
        return fields
            .filter(|(_, field, actions)| *field == key && actions.contains(&action))
            .map(|(target, ..)| *target)
            .next();
    };
    match key {
        "folder" => return Some(Target::Folder),
        "sources" => return Some(Target::Source),
        "attachments" => return Some(Target::File),
        "sample" => return Some(Target::Document),
        "sourceFileId" => return Some(Target::Picture),
        "file" if tool.starts_with("part.") => return Some(Target::Office),
        "id" => {}
        _ => return None,
    }
    Some(match tool {
        "presentation.generate" => Target::Presentation,
        "image.isolate" => Target::Source,
        "export.get" => Target::Exported,
        "tool.result" | "template.org.use" | "template.org.cover" => return None,
        _ => match tool.split('.').next() {
            Some("doc") => Target::Document,
            Some("sheet" | "range") => Target::Workbook,
            Some("slide") => Target::Presentation,
            Some("base") => Target::Base,
            Some("board") => Target::Board,
            _ => Target::Office,
        },
    })
}

/// The name a file's field carries on the panel, on the card and in what is found wrong with it.
pub fn label(target: Target, key: &str) -> &'static str {
    match key {
        "sources" | "sourceFiles" => "flows.drive.sources",
        "sourceFileId" | "source" => "flows.drive.source",
        "sample" => "flows.drive.sample",
        "files" | "ids" | "fileIds" | "selectedFileIds" => "flows.drive.files",
        "attachments" => "flows.drive.attachments",
        "destinationFolderId" | "targetFolderId" => "flows.drive.destination",
        "supersedesFileId" => "flows.drive.supersedes",
        _ => target.label(),
    }
}

/// Files attached as objects: an event's, or an approval's, which may pin a version.
pub struct Attached {
    calendar: bool,
    items: Vec<Value>,
}
impl Attached {
    pub fn of(action: &str, value: Option<&Value>) -> Option<Self> {
        let calendar = matches!(action, "calendar.event.create" | "calendar.event.update");
        let approval = matches!(
            action,
            "approvals.request.create"
                | "approvals.request.resubmit"
                | "projects.project.approval.start"
        );
        if !calendar && !approval {
            return None;
        }
        let items = match value {
            None => vec![],
            Some(value) => value.as_array()?.clone(),
        };
        let attached = Self { calendar, items };
        let known = attached.items.iter().all(|item| {
            item[attached.key()].is_string() && (!calendar || item["type"] == "drive.file")
        });
        known.then_some(attached)
    }
    fn key(&self) -> &'static str {
        if self.calendar { "id" } else { "fileId" }
    }
    pub fn ids(&self) -> Vec<Value> {
        self.items
            .iter()
            .map(|item| item[self.key()].clone())
            .collect()
    }
    /// The attachments with other files. One that stays keeps the version it pins.
    pub fn with(&self, ids: &[Value]) -> Value {
        let item = |id: &Value| {
            let known = self.items.iter().find(|item| item[self.key()] == *id);
            known.cloned().unwrap_or_else(|| match self.calendar {
                true => json!({ "type": "drive.file", "id": id }),
                false => json!({ "fileId": id }),
            })
        };
        ids.iter().map(item).collect()
    }
}

/// Which fields of a step name a place in a spreadsheet, and how.
#[derive(Clone, Copy, Debug)]
pub struct Sheet {
    /// It reads or writes rows of a table or a named range.
    pub record: bool,
    pub removal: bool,
    /// Its file may be of another kind too.
    pub mixed: bool,
    /// Its worksheet is named by id.
    pub by_id: bool,
    /// The field that holds the file.
    pub file: &'static str,
    pub keys: &'static [&'static str],
    pub creates: bool,
    pub needs_sheet: bool,
}

pub fn sheet(action: &str) -> Option<Sheet> {
    let record = matches!(
        action,
        "office.range.read" | "office.range.append" | "office.range.try" | "automation.table.find"
    );
    let removal = action == "office.range.remove";
    let mixed = matches!(
        action,
        "office.mention.create" | "office.comment.add" | "office.part.protect"
    );
    let cell = action.starts_with("office.sheet.cell.");
    if !record
        && !removal
        && !mixed
        && action != "office.range.name"
        && !action.starts_with("office.sheet.")
    {
        return None;
    }
    let by_file = matches!(action, "automation.table.find" | "office.part.protect");
    Some(Sheet {
        record,
        removal,
        mixed,
        by_id: action == "office.sheet.read" || cell || mixed && action != "office.part.protect",
        file: if by_file { "file" } else { "id" },
        keys: match (removal, record) {
            (true, _) => &["name"],
            (_, true) => &["sheet", "table", "name"],
            _ => &["sheet", "sheetId", "cell", "range", "contextRange"],
        },
        creates: action == "office.sheet.generate",
        needs_sheet: record || cell,
    })
}

/// Puts a file into a step. A sheet, a named range or a cell of the workbook before it must never turn into a write in
/// the new one.
pub fn put_file(action: &str, input: &mut Map<String, Value>, key: &str, value: Option<Value>) {
    let before = input.get(key);
    let changed = before != value.as_ref();
    let clear: &[&str] = if action == "automation.datasync.sync" && key == "targetFileId" && changed
    {
        &["sheet", "cell", "table"]
    } else {
        sheet(action)
            .filter(|sheet| sheet.file == key && before.is_some() && changed)
            .map_or(&[], |sheet| sheet.keys)
    };
    for key in clear {
        input.shift_remove(*key);
    }
    match value {
        Some(value) => drop(input.insert(key.to_owned(), value)),
        None => drop(input.shift_remove(key)),
    }
}

/// The Office tools that also run in the queue for long work.
pub fn is_queued(id: &str) -> bool {
    if matches!(
        id,
        "office.document.create" | "office.mention.list" | "office.mention.create"
    ) {
        return true;
    }
    let mut parts = id.splitn(3, '.');
    parts.next() == Some("office")
        && matches!(
            parts.next(),
            Some("sheet" | "doc" | "range" | "slide" | "base" | "board")
        )
        && matches!(
            parts.next(),
            Some(
                "read"
                    | "write"
                    | "reshape"
                    | "cell.get"
                    | "cell.set"
                    | "place"
                    | "image.place"
                    | "list"
                    | "append"
                    | "try"
                    | "name"
                    | "remove"
                    | "add"
                    | "change"
            )
        )
}

/// The first inputs of a step that say something on its card. An address inside a workbook that is only an id does not.
pub fn on_card<'a>(action: &str, input: &'a Map<String, Value>) -> Vec<(&'a str, &'a Value)> {
    let sheet = sheet(action);
    let says = |key: &str, value: &Value| {
        if action == "office.tool.submit" {
            return key == "capability";
        }
        match &sheet {
            Some(sheet) if !value.as_str().is_some_and(is_expression) => {
                if sheet.record || sheet.removal {
                    !sheet.keys.contains(&key)
                } else {
                    key != "sheetId"
                }
            }
            _ => true,
        }
    };
    input
        .iter()
        .filter(|(key, value)| says(key, value))
        .take(2)
        .map(|(key, value)| (key.as_str(), value))
        .collect()
}

/// The file a pasted link or id names. A link to another place names none, and nothing is ever fetched from it.
pub fn file_id(text: &str, workspace: &str) -> Option<String> {
    let text = text.trim();
    let plain = |id: &str| {
        !id.is_empty()
            && !id.contains(|letter: char| letter.is_whitespace() || "\\/:#?&=".contains(letter))
    };
    if plain(text) {
        return Some(text.to_owned());
    }
    let path = if text.starts_with("http://") || text.starts_with("https://") {
        text.strip_prefix(workspace.trim_end_matches('/'))?
    } else {
        text
    };
    let path = path
        .split_once("#/")
        .map_or(path.trim_start_matches('/'), |(_, route)| route);
    let mut parts = path.split(['/', '?', '#']);
    let known = matches!(parts.next(), Some("file" | "folder" | "project" | "d"));
    let id = parts.next().filter(|_| known)?;
    plain(id).then(|| id.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_link_names_a_file_of_this_workspace_only() {
        let here = "http://127.0.0.1:3212";
        for (text, id) in [
            ("abc123", Some("abc123")),
            ("http://127.0.0.1:3212/#/file/abc123?tab=1", Some("abc123")),
            ("#/folder/f1", Some("f1")),
            ("/d/d1/edit", Some("d1")),
            ("https://example.com/#/file/abc123", None),
            ("two words", None),
            ("#/chat/room", None),
        ] {
            assert_eq!(file_id(text, here).as_deref(), id, "{text}");
        }
    }

    #[test]
    fn another_workbook_forgets_the_place_in_the_first() {
        let mut input = json!({ "id": "a", "sheet": "s", "table": "t", "values": [1] });
        let input = input.as_object_mut().unwrap();
        put_file("office.range.append", input, "id", Some(json!("b")));
        assert_eq!(
            Value::Object(input.clone()),
            json!({ "id": "b", "values": [1] })
        );
    }
}
