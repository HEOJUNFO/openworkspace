//! A file as Drive lists it, and the kinds of files there are. The list is the page's own route, `/workspace-api/files`:
//! it says what the person may do to each file, which the capabilities' lists leave out.

use gpui::Hsla;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct File {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub parent_id: Option<String>,
    /// The shared drive it is in, or is.
    pub drive_id: Option<String>,
    pub created_at: f64,
    pub modified_at: f64,
    pub opened_at: Option<f64>,
    pub trashed_at: Option<f64>,
    pub saved_at: Option<f64>,
    pub starred: Option<bool>,
    pub media_type: Option<String>,
    pub size: Option<f64>,
    pub preview: Option<String>,
    pub source: Option<Source>,
    pub first_day_sample: Option<bool>,
    pub protected: Option<bool>,
    /// Whether it is another person's, and there because they shared it.
    pub shared: Option<bool>,
    pub role: Option<String>,
    pub owner: Owner,
    pub capabilities: Allowed,
    pub labels: Vec<Label>,
    pub lock: Option<Lock>,
    pub ai_disclosure: Option<Disclosure>,
}
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct Owner {
    pub id: String,
    pub name: String,
    pub me: bool,
}
/// Where a file of another system is.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct Source {
    pub provider: String,
}
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Label {
    pub label_id: String,
    pub label_name: String,
}
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct Lock {
    pub locked: bool,
}
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Disclosure {
    pub contains_ai_generated: bool,
}

/// What the person may do to a file, as the server says it.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Allowed {
    pub can_edit: bool,
    pub can_create_child: bool,
    pub can_move: bool,
    pub can_trash: bool,
    pub can_delete: bool,
    pub can_see_access: bool,
    pub can_share: bool,
    pub can_manage_access: bool,
    pub can_duplicate: bool,
    pub can_download: bool,
}
impl Default for Allowed {
    /// A workspace without accounts says nothing about it: everything is its one person's.
    fn default() -> Self {
        Self {
            can_edit: true,
            can_create_child: true,
            can_move: true,
            can_trash: true,
            can_delete: true,
            can_see_access: true,
            can_share: true,
            can_manage_access: true,
            can_duplicate: true,
            can_download: true,
        }
    }
}

impl File {
    pub fn is_drive(&self) -> bool {
        self.kind == "project"
    }
    pub fn is_folder(&self) -> bool {
        self.is_drive() || self.kind == "folder"
    }
    pub fn is_starred(&self) -> bool {
        self.starred == Some(true)
    }
    pub fn is_shared(&self) -> bool {
        self.shared == Some(true)
    }
    pub fn is_locked(&self) -> bool {
        self.lock.as_ref().is_some_and(|lock| lock.locked)
    }
    pub fn is_protected(&self) -> bool {
        self.protected == Some(true)
    }
    pub fn modified(&self) -> i64 {
        self.modified_at as i64
    }
    pub fn opened(&self) -> Option<i64> {
        self.opened_at.map(|at| at as i64)
    }
    pub fn trashed(&self) -> Option<i64> {
        self.trashed_at.map(|at| at as i64)
    }
    pub fn bytes(&self) -> i64 {
        self.size.unwrap_or_default() as i64
    }
    /// What the name ends in, in lower case.
    pub fn extension(&self) -> String {
        extension(&self.name)
    }

    /// What type of file it is for the Type filter: `fileTypeOf` of platform/core/src/file-query.ts.
    pub fn type_of(&self) -> &str {
        if self.is_folder() {
            return "folder";
        }
        if self.kind != "upload" {
            return &self.kind;
        }
        let extension = self.extension();
        if let Some((kind, _)) = UPLOADS
            .iter()
            .find(|(_, extensions)| extensions.contains(&extension.as_str()))
        {
            return kind;
        }
        let media = self.media_type.as_deref().unwrap_or_default();
        if media == "application/pdf" {
            return "pdf";
        }
        ["image", "video", "audio"]
            .into_iter()
            .find(|kind| {
                media
                    .strip_prefix(kind)
                    .is_some_and(|rest| rest.starts_with('/'))
            })
            .unwrap_or("file")
    }

    /// The icon of its type, and its color.
    pub fn icon(&self) -> (&'static str, Hsla) {
        if self.is_drive() {
            return look("drive");
        }
        look(self.type_of())
    }

    /// Its first page or its picture, where the workspace keeps one.
    pub fn cover(&self) -> Option<String> {
        if self.is_folder() || self.is_protected() || self.source.is_some() {
            return None;
        }
        let version = self.saved_at.unwrap_or(self.modified_at) as i64;
        let id = ows_ui::route::encode(&self.id);
        match self.type_of() {
            "image" if self.kind == "upload" => (self.bytes() < 12 * 1024 * 1024)
                .then(|| format!("/workspace-api/files/{id}/content?v={version}")),
            "doc" | "smartdoc" | "sheet" | "slide" | "base" | "board" | "pdf" => self
                .saved_at
                .or(self.size)
                .map(|_| format!("/workspace-api/files/{id}/cover?v={version}")),
            _ => None,
        }
    }
}

pub fn extension(name: &str) -> String {
    match name.rsplit_once('.') {
        Some((_, end)) if !end.contains(['/', '\\', ' ']) => end.to_lowercase(),
        _ => String::new(),
    }
}
/// A name without what it ends in, for the copy an editor makes of a file.
pub fn stem(name: &str) -> &str {
    match name.rsplit_once('.') {
        Some((stem, end)) if !stem.is_empty() && !end.contains(' ') => stem,
        _ => name,
    }
}

/// What an uploaded file counts as, by its name: the types of platform/core/src/file-query.ts.
const UPLOADS: [(&str, &[&str]); 8] = [
    ("doc", &["docx", "doc"]),
    ("sheet", &["xlsx", "xls", "csv", "tsv"]),
    ("slide", &["pptx", "ppt"]),
    ("pdf", &["pdf"]),
    (
        "image",
        &[
            "png", "jpg", "jpeg", "gif", "webp", "avif", "bmp", "ico", "svg", "heic",
        ],
    ),
    ("video", &["mp4", "webm", "mov", "m4v", "ogv"]),
    (
        "audio",
        &["mp3", "wav", "ogg", "oga", "m4a", "aac", "flac", "opus"],
    ),
    ("archive", &["zip", "gz", "tgz", "tar", "rar", "7z"]),
];

/// The kinds that are made here, in the order of the page's New menu. Their texts are `drive.kind.<kind>`.
pub const MADE: [&str; 9] = [
    "doc", "smartdoc", "sheet", "slide", "base", "board", "pdf", "form", "site",
];

/// The kinds that make a copy of their own of an uploaded file, by what its name ends in.
pub fn editors(file: &File) -> &'static [&'static str] {
    if file.kind != "upload" {
        return &[];
    }
    match file.extension().as_str() {
        "docx" | "doc" => &["doc", "smartdoc"],
        "xlsx" | "xls" | "csv" | "tsv" => &["sheet", "base"],
        "pptx" | "ppt" => &["slide"],
        "pdf" => &["pdf"],
        _ => &[],
    }
}

/// The kind of document an Office file becomes as it is sent, where the person wants that: `convertsOnUpload` in
/// `modules/office/client/manifest.tsx`.
pub fn becomes(name: &str) -> Option<&'static str> {
    Some(match extension(name).as_str() {
        "docx" | "doc" => "doc",
        "xlsx" | "xls" => "sheet",
        "pptx" | "ppt" => "slide",
        _ => return None,
    })
}

/// The icon and the color of a kind. The colors are the products' own marks, the same on the page and in every
/// palette, as a flag's are.
pub fn look(kind: &str) -> (&'static str, Hsla) {
    let (icon, color) = match kind {
        "folder" => ("folder-fill", 0x7a8699),
        "drive" => ("folder_shared", 0x5c99ff),
        "doc" => ("description", 0x4285f4),
        "smartdoc" => ("article", 0x02a5b9),
        "sheet" => ("table", 0x1f9d57),
        "slide" => ("slideshow", 0xd99b00),
        "base" => ("database", 0x9b5de5),
        "board" => ("draw", 0xf0772b),
        "pdf" => ("picture_as_pdf", 0xe2574c),
        "form" => ("ballot", 0x7746c0),
        "site" => ("web", 0x5069ca),
        "flow" => ("account_tree", 0x3f8f8b),
        "image" => ("image", 0xc7547a),
        "video" => ("movie", 0xc7473f),
        "audio" => ("music_note", 0xb8559b),
        "archive" => ("folder_zip", 0x8a7a5c),
        _ => ("draft", 0x7a8699),
    };
    (icon, gpui::rgb(color).into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn upload(name: &str, media: &str) -> File {
        File {
            name: name.into(),
            kind: "upload".into(),
            media_type: Some(media.into()),
            ..Default::default()
        }
    }

    #[test]
    fn an_upload_is_what_its_name_or_its_media_type_says() {
        assert_eq!(upload("Budget.XLSX", "").type_of(), "sheet");
        assert_eq!(upload("scan", "application/pdf").type_of(), "pdf");
        assert_eq!(upload("clip", "video/mp4").type_of(), "video");
        assert_eq!(upload("notes.md", "text/markdown").type_of(), "file");
        assert_eq!(upload("v1. final", "").extension(), "");
        assert_eq!(editors(&upload("a.csv", "")), ["sheet", "base"]);
        assert_eq!((stem("plan.v2.docx"), stem(".env")), ("plan.v2", ".env"));
    }

    #[test]
    fn a_file_that_says_nothing_of_rights_is_the_persons_own() {
        let file: File = serde_json::from_str(r#"{"id":"a","kind":"doc","later":1}"#).unwrap();
        assert!(file.capabilities.can_delete && !file.is_folder());
        let file: File = serde_json::from_str(
            r#"{"id":"a","kind":"folder","capabilities":{"canEdit":false,"canMove":false}}"#,
        )
        .unwrap();
        assert!(!file.capabilities.can_edit && file.is_folder());
    }
}
