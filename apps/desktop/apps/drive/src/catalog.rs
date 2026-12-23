//! All the files the person can see, as the server last listed them, with the ways through them: by id, by folder,
//! and up to the top. It never changes: another list makes another catalog.

use crate::file::{File, Owner};
use std::collections::HashMap;

#[derive(Debug, Default)]
pub struct Catalog {
    files: Vec<File>,
    by_id: HashMap<String, usize>,
    children: HashMap<String, Vec<usize>>,
    /// Whether each file, or a folder over it, is in the trash.
    trashed: Vec<bool>,
}

impl Catalog {
    pub fn new(files: Vec<File>) -> Self {
        let by_id: HashMap<_, _> = files
            .iter()
            .enumerate()
            .map(|(at, file)| (file.id.clone(), at))
            .collect();
        let mut children: HashMap<String, Vec<usize>> = HashMap::new();
        for (at, file) in files.iter().enumerate() {
            if let Some(parent) = &file.parent_id {
                children.entry(parent.clone()).or_default().push(at);
            }
        }
        let mut catalog = Self {
            trashed: vec![],
            files,
            by_id,
            children,
        };
        catalog.trashed = catalog
            .files
            .iter()
            .map(|file| {
                file.trashed_at.is_some()
                    || catalog.path(file).any(|over| over.trashed_at.is_some())
            })
            .collect();
        catalog
    }

    pub fn all(&self) -> &[File] {
        &self.files
    }
    pub fn get(&self, id: &str) -> Option<&File> {
        self.by_id.get(id).map(|at| &self.files[*at])
    }
    /// Everyone else whose files the person has, by their names.
    pub fn owners(&self) -> Vec<&Owner> {
        let mut owners: Vec<&Owner> = vec![];
        for file in &self.files {
            let owner = &file.owner;
            if !owner.me && !owner.name.is_empty() && !owners.iter().any(|one| one.id == owner.id) {
                owners.push(owner);
            }
        }
        owners.sort_by_key(|owner| owner.name.to_lowercase());
        owners
    }
    pub fn children(&self, id: &str) -> impl Iterator<Item = &File> {
        self.children
            .get(id)
            .into_iter()
            .flatten()
            .map(|at| &self.files[*at])
    }
    pub fn in_trash(&self, id: &str) -> bool {
        self.by_id.get(id).is_some_and(|at| self.trashed[*at])
    }
    /// What is not in the trash.
    pub fn kept(&self) -> impl Iterator<Item = &File> {
        self.files
            .iter()
            .zip(&self.trashed)
            .filter_map(|(file, trashed)| (!trashed).then_some(file))
    }

    /// The folders over a file, from the nearest to the top. Of a folder somebody shared, what is over it is unknown.
    pub fn path<'a>(&'a self, file: &'a File) -> impl Iterator<Item = &'a File> {
        // More steps than there are files can only be a circle.
        std::iter::successors(self.over(file), |over| self.over(over)).take(self.files.len())
    }
    fn over(&self, file: &File) -> Option<&File> {
        self.get(file.parent_id.as_ref()?)
    }
    pub fn is_inside(&self, file: &File, folder: &str) -> bool {
        self.path(file).any(|over| over.id == folder)
    }

    /// A name that is free among the files of a folder: `Plan (1).docx` where there is a `Plan.docx`.
    pub fn free_name(&self, name: &str, folder: Option<&str>) -> String {
        let taken = |name: &str| self.taken(name, folder).is_some();
        if !taken(name) {
            return name.to_owned();
        }
        let stem = crate::file::stem(name);
        let end = &name[stem.len()..];
        (1..)
            .map(|count| format!("{stem} ({count}){end}"))
            .find(|name| !taken(name))
            .expect("there is always another number")
    }
    /// The file that has a name in a folder already, or at the top of the person's own files.
    pub fn taken(&self, name: &str, folder: Option<&str>) -> Option<&File> {
        let is = |file: &&File| file.name == name && file.trashed_at.is_none();
        match folder {
            Some(folder) => self.children(folder).find(is),
            None => self
                .kept()
                .filter(|file| file.parent_id.is_none() && file.owner.me && !file.is_drive())
                .find(is),
        }
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub fn file(id: &str, kind: &str, parent: Option<&str>) -> File {
        File {
            id: id.into(),
            name: id.into(),
            kind: kind.into(),
            parent_id: parent.map(str::to_owned),
            owner: crate::file::Owner {
                id: "ada".into(),
                name: "Ada".into(),
                me: true,
            },
            ..Default::default()
        }
    }

    #[test]
    fn a_folder_in_the_trash_takes_what_is_in_it() {
        let mut thrown = file("old", "folder", None);
        thrown.trashed_at = Some(5.);
        let catalog = Catalog::new(vec![
            thrown,
            file("inner", "folder", Some("old")),
            file("deep", "doc", Some("inner")),
            file("kept", "doc", None),
        ]);
        assert!(catalog.in_trash("deep") && !catalog.in_trash("kept"));
        assert_eq!(catalog.kept().count(), 1);
        let deep = catalog.get("deep").unwrap();
        let path: Vec<_> = catalog.path(deep).map(|file| file.id.as_str()).collect();
        assert_eq!(path, ["inner", "old"]);
        assert!(catalog.is_inside(deep, "old") && !catalog.is_inside(deep, "deep"));
    }

    #[test]
    fn a_circle_of_folders_ends() {
        let catalog = Catalog::new(vec![
            file("a", "folder", Some("b")),
            file("b", "folder", Some("a")),
        ]);
        assert!(!catalog.in_trash("a"));
        assert_eq!(catalog.path(catalog.get("a").unwrap()).count(), 2);
    }

    #[test]
    fn a_name_that_is_taken_gets_a_number() {
        let catalog = Catalog::new(vec![
            file("Plan.docx", "upload", Some("f")),
            file("Plan (1).docx", "upload", Some("f")),
        ]);
        assert_eq!(catalog.free_name("Plan.docx", Some("f")), "Plan (2).docx");
        assert_eq!(catalog.free_name("Plan.docx", None), "Plan.docx");
    }
}
