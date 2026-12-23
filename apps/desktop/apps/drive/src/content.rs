//! What a preview shows of an uploaded file, and how it is read: which files Drive draws itself, and which it leaves to
//! the app of their kind.

use crate::{
    file::{File, editors},
    pages,
};
use gpui::ImageFormat;
use hayro::hayro_syntax::Pdf;
use ows_api::{Capability, drive::ArchiveRead};
use ows_client::{Api, CallError};
use ows_ui::{Answer, picture};
use serde::Deserialize;
use serde_json::json;
use std::{io::Read as _, path::PathBuf, sync::Arc};

/// Text beyond this is left to the download, as on the page.
const TEXT: u64 = 2 * 1024 * 1024;
/// Text up to this is drawn as one that can be selected; more is drawn line by line, only those in view.
pub const SELECTABLE: usize = 128 * 1024;
/// The largest picture or PDF that is taken into memory.
const WHOLE: u64 = 200 * 1024 * 1024;

const MARKDOWN: [&str; 3] = ["md", "markdown", "mdx"];
const WRITING: [&str; 35] = [
    "txt", "log", "csv", "tsv", "json", "jsonl", "xml", "yaml", "yml", "toml", "ini", "env",
    "html", "htm", "css", "js", "mjs", "cjs", "ts", "tsx", "jsx", "py", "rb", "go", "rs", "java",
    "kt", "swift", "c", "h", "cpp", "cs", "php", "sh", "sql",
];

/// What the system's player is given. The name alone decides: what calls itself a sound and ends in anything else
/// could be a program, and opening it would run it.
const PLAYED: [&str; 13] = [
    "mp4", "webm", "mov", "m4v", "ogv", "mp3", "wav", "ogg", "oga", "m4a", "aac", "flac", "opus",
];

/// How a file is shown.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Way {
    Picture,
    Markdown,
    Text,
    Pages,
    Archive,
    /// In the system's player.
    Play,
    Nothing,
}

pub fn way_of(file: &File) -> Way {
    let extension = file.extension();
    let media = file.media_type.as_deref().unwrap_or_default();
    if MARKDOWN.contains(&extension.as_str()) || media == "text/markdown" {
        return Way::Markdown;
    }
    if WRITING.contains(&extension.as_str()) {
        return Way::Text;
    }
    match file.type_of() {
        "image" => Way::Picture,
        "pdf" => Way::Pages,
        _ if PLAYED.contains(&extension.as_str()) => Way::Play,
        "archive" if extension == "zip" => Way::Archive,
        _ if media.starts_with("text/") || media == "application/json" => Way::Text,
        _ => Way::Nothing,
    }
}
/// Whether Drive draws a file itself, or leaves it to the app that opens files.
pub fn is_shown_here(file: &File) -> bool {
    file.kind == "upload" && (way_of(file) != Way::Nothing || editors(file).is_empty())
}

/// What was read of a file.
pub enum Content {
    Picture(ImageFormat, Vec<u8>),
    /// The text, and whether there is more of it.
    Text(String, bool),
    Pages(Arc<Pdf>),
    Archive(Archive),
    Nothing,
}
#[derive(Deserialize, Default)]
#[serde(default)]
pub struct Archive {
    pub total: i64,
    pub truncated: bool,
    pub entries: Vec<Packed>,
}
#[derive(Clone, Deserialize)]
pub struct Packed {
    pub path: String,
    pub size: i64,
    pub text: Option<String>,
}

pub fn path_of(file: &File, version: Option<&str>) -> String {
    let path = format!(
        "/workspace-api/files/{}/content",
        ows_ui::route::encode(&file.id)
    );
    version.map_or(path.clone(), |version| {
        format!("{path}?docVersion={version}")
    })
}

pub fn read(api: &Api, file: &File, version: Option<&str>) -> Answer<Content> {
    let path = path_of(file, version);
    Ok(match way_of(file) {
        Way::Markdown | Way::Text => {
            let (_, content) = api.open(&path)?;
            let mut bytes = vec![];
            content
                .take(TEXT + 1)
                .read_to_end(&mut bytes)
                .map_err(|error| CallError::Unreadable(error.to_string()))?;
            let more = bytes.len() as u64 > TEXT;
            bytes.truncate(TEXT as usize);
            let text = String::from_utf8_lossy(&bytes);
            Content::Text(text.trim_start_matches('\u{feff}').to_owned(), more)
        }
        Way::Picture if file.bytes() as u64 <= WHOLE => {
            let (kind, bytes) = api.bytes(&path, WHOLE)?;
            match picture::format(&kind, &bytes) {
                Some(format) => Content::Picture(format, bytes),
                None => Content::Nothing,
            }
        }
        Way::Pages if file.bytes() as u64 <= WHOLE => {
            let (_, bytes) = api.bytes(&path, WHOLE)?;
            pages::open(bytes).map_or(Content::Nothing, Content::Pages)
        }
        // Of an older version the workspace lists nothing.
        Way::Archive if version.is_none() => {
            let answer = api.call_value(ArchiveRead::ID, &json!({ "id": file.id }))?;
            Content::Archive(serde_json::from_value(answer).unwrap_or_default())
        }
        _ => Content::Nothing,
    })
}

/// Text as a block of code, in a fence no line of it can end.
pub fn fenced(text: &str, language: &str) -> String {
    let longest = text
        .split(|letter| letter != '`')
        .map(str::len)
        .max()
        .unwrap_or_default();
    let fence = "`".repeat(longest.max(2) + 1);
    format!("{fence}{language}\n{}\n{fence}", text.trim_end())
}

/// Puts the file into a folder of the system for things that do not last.
pub fn fetch(api: &Api, path: &str, name: &str) -> Answer<PathBuf> {
    let unreadable = |error: std::io::Error| CallError::Unreadable(error.to_string());
    let folder = std::env::temp_dir().join("open-workspace-played");
    // One file at a time is enough, and what was played before does not stay.
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).map_err(unreadable)?;
    let (_, mut content) = api.open(path)?;
    let path = folder.join(name);
    let mut file = std::fs::File::create(&path).map_err(unreadable)?;
    std::io::copy(&mut content, &mut file).map_err(unreadable)?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn upload(name: &str) -> File {
        File {
            name: name.into(),
            kind: "upload".into(),
            ..Default::default()
        }
    }

    #[test]
    fn what_is_drawn_here_and_what_an_editor_shows() {
        let here = |name| is_shown_here(&upload(name));
        assert!(
            [
                "a.png", "a.md", "a.rs", "a.csv", "a.pdf", "a.zip", "a.mp3", "a.xyz"
            ]
            .into_iter()
            .all(here)
        );
        assert!(!here("a.docx") && !here("a.xlsx") && !here("a.pptx"));
        assert!(!is_shown_here(&File {
            kind: "doc".into(),
            ..Default::default()
        }));
    }

    #[test]
    fn no_text_ends_its_own_fence() {
        assert_eq!(fenced("a\n", "rs"), "```rs\na\n```");
        assert_eq!(fenced("```\na", ""), "````\n```\na\n````");
    }
}
