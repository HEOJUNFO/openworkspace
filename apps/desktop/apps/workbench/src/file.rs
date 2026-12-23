//! The files a person opened, as far as an overview shows them. Drive has the rest.

use gpui::Hsla;
use ows_ui::route::encode;
use serde::Deserialize;
use std::collections::{HashMap, HashSet};

/// A file of the catalog: `GET /workspace-api/files`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct File {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub parent_id: Option<String>,
    pub drive_id: Option<String>,
    pub modified_at: f64,
    pub opened_at: Option<f64>,
    pub trashed_at: Option<f64>,
    pub saved_at: Option<f64>,
    pub media_type: Option<String>,
    pub size: Option<f64>,
    pub source: Option<Source>,
    pub first_day_sample: Option<bool>,
    pub template_id: Option<String>,
    pub protected: Option<bool>,
    pub capabilities: Allowed,
}
/// Where a file of another system is.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Source {
    pub provider: String,
}
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Allowed {
    pub can_manage_access: bool,
}

/// What an uploaded file counts as, by the end of its name.
const UPLOADS: [(&str, &[&str]); 6] = [
    ("doc", &["docx", "doc"]),
    ("sheet", &["xlsx", "xls", "csv", "tsv"]),
    ("slide", &["pptx", "ppt"]),
    ("pdf", &["pdf"]),
    ("image", &["png", "jpg", "jpeg", "gif", "webp", "bmp"]),
    ("video", &["mp4", "mov", "webm"]),
];

impl File {
    pub fn is_folder(&self) -> bool {
        matches!(self.kind.as_str(), "folder" | "project")
    }
    pub fn link(&self) -> String {
        match self.kind.as_str() {
            "folder" | "project" => format!("#/{}/{}", self.kind, encode(&self.id)),
            _ => format!("#/file/{}", encode(&self.id)),
        }
    }
    /// Which sort of file it is: what an upload holds, and otherwise the app that made it.
    pub fn sort(&self) -> &str {
        if self.kind != "upload" {
            return &self.kind;
        }
        let end = self
            .name
            .rsplit_once('.')
            .map(|(_, end)| end.to_lowercase());
        let known = UPLOADS
            .iter()
            .find(|(_, ends)| end.as_deref().is_some_and(|end| ends.contains(&end)));
        known.map_or("upload", |(sort, _)| sort)
    }
    /// Its first page or its picture, where the workspace keeps one.
    pub fn cover(&self) -> Option<String> {
        if self.is_folder() || self.protected == Some(true) || self.source.is_some() {
            return None;
        }
        let version = self.saved_at.unwrap_or(self.modified_at) as i64;
        let id = encode(&self.id);
        match self.sort() {
            "image" => (self.size.unwrap_or_default() < 12e6)
                .then(|| format!("/workspace-api/files/{id}/content?v={version}")),
            "doc" | "smartdoc" | "sheet" | "slide" | "base" | "board" | "pdf" => self
                .saved_at
                .or(self.size)
                .map(|_| format!("/workspace-api/files/{id}/cover?v={version}")),
            _ => None,
        }
    }
    /// A sample nobody touched since it was put there is nothing the person opened.
    fn is_untouched_sample(&self) -> bool {
        let of_template = self
            .template_id
            .as_ref()
            .is_some_and(|template| self.id == format!("sample-{template}"));
        self.opened_at == Some(self.modified_at)
            && (self.first_day_sample == Some(true) || of_template)
    }
}

/// The icon of a sort of file, and its color.
pub fn look(sort: &str) -> (&'static str, Hsla) {
    let (icon, color) = match sort {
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
        "folder" => ("folder", 0x7a8699),
        _ => ("draft", 0x7a8699),
    };
    (icon, gpui::rgb(color).into())
}

/// The files that are not in the trash, nor in a folder that is.
pub fn live(files: Vec<File>) -> Vec<File> {
    let above: HashMap<&str, (Option<&str>, bool)> = files
        .iter()
        .map(|file| {
            let parent = file.parent_id.as_deref();
            (file.id.as_str(), (parent, file.trashed_at.is_some()))
        })
        .collect();
    let is_gone = |file: &File| {
        let (mut at, mut seen) = (Some(file.id.as_str()), HashSet::new());
        while let Some(id) = at.filter(|id| seen.insert(*id)) {
            let Some((parent, trashed)) = above.get(id) else {
                return false;
            };
            if *trashed {
                return true;
            }
            at = *parent;
        }
        false
    };
    let gone: HashSet<String> = files
        .iter()
        .filter(|file| is_gone(file))
        .map(|file| file.id.clone())
        .collect();
    let mut files = files;
    files.retain(|file| !gone.contains(&file.id));
    files
}

/// The last files the person opened.
pub fn recent(files: &[File], most: usize) -> Vec<&File> {
    let mut opened: Vec<_> = files
        .iter()
        .filter(|file| !file.is_folder() && file.opened_at.is_some() && !file.is_untouched_sample())
        .collect();
    opened.sort_by(|a, b| {
        b.opened_at
            .partial_cmp(&a.opened_at)
            .expect("times compare")
    });
    opened.truncate(most);
    opened
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(id: &str, parent: Option<&str>, opened: Option<f64>) -> File {
        File {
            id: id.into(),
            kind: "doc".into(),
            parent_id: parent.map(str::to_owned),
            opened_at: opened,
            ..Default::default()
        }
    }

    #[test]
    fn what_is_in_the_trash_is_not_recent() {
        let mut trashed = file("folder", None, None);
        trashed.trashed_at = Some(1.);
        let mut sample = file("sample-plan", None, Some(9.));
        sample.modified_at = 9.;
        sample.template_id = Some("plan".into());
        let files = live(vec![
            trashed,
            file("inside", Some("folder"), Some(5.)),
            file("old", None, Some(2.)),
            file("new", Some("elsewhere"), Some(7.)),
            file("never", None, None),
            sample,
        ]);
        let names: Vec<_> = recent(&files, 3)
            .iter()
            .map(|file| file.id.clone())
            .collect();
        assert_eq!(names, ["new", "old"]);
    }

    #[test]
    fn a_circle_of_folders_ends() {
        let files = vec![file("a", Some("b"), None), file("b", Some("a"), None)];
        assert_eq!(live(files).len(), 2);
    }

    #[test]
    fn uploads_by_their_names() {
        let mut file = file("a", None, None);
        file.kind = "upload".into();
        file.name = "Budget.XLSX".into();
        assert_eq!(file.sort(), "sheet");
        file.name = "notes".into();
        assert_eq!(file.sort(), "upload");
        assert_eq!(file.cover(), None);
    }
}
