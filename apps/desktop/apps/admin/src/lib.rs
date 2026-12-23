//! Admin: the console of the organization's administrators, and of those who hold a part of it. The page's app is
//! `modules/admin/client`, with the pages every module adds to it. And the page where a person looks after their own
//! account: `modules/identity/client/SecurityPage.tsx`.

/// A privilege over Admin itself. It is no text of the app, though it begins as they do.
macro_rules! admin {
    ($name:literal) => {
        concat!("admin.", $name)
    };
}

mod account;
mod apps;
mod catalog;
mod code;
mod common;
mod connections;
mod console;
mod directory;
mod home;
mod intelligence;
mod known;
mod module;
mod pages;
mod reporting;
mod security;
mod settings;
mod storage;

use ows_ui::{Entry, page};

pub fn entry() -> Entry {
    ows_ui::texts::add(
        include_str!("../texts/en.json"),
        include_str!("../texts/zh-CN.json"),
    );
    Entry {
        id: "admin",
        name: "admin.name",
        icon: "admin_panel_settings",
        module: "admin",
        routes: &["admin"],
        pinned: false,
        admins: true,
        page: page!(console::Console),
    }
}

#[cfg(test)]
mod tests {
    use std::{fs, path::Path};

    fn code(folder: &Path, files: &mut Vec<String>) {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                code(&path, files);
            } else {
                files.push(fs::read_to_string(path).unwrap());
            }
        }
    }

    #[test]
    fn texts_are_complete() {
        let mut files = vec![];
        code(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
            &mut files,
        );
        ows_ui::texts::check(
            include_str!("../texts/en.json"),
            include_str!("../texts/zh-CN.json"),
            &files.iter().map(String::as_str).collect::<Vec<_>>(),
            &["admin."],
        );
    }
}
