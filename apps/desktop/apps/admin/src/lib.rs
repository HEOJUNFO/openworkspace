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
mod assistant;
mod catalog;
mod code;
mod common;
mod connections;
mod console;
mod developer;
mod directory;
mod home;
mod intelligence;
mod knowledge;
mod known;
mod mail;
mod module;
mod office;
mod own_security;
mod pages;
mod reporting;
mod security;
mod settings;
mod storage;

use gpui::AppContext;
use ows_ui::{Entry, board::Board, page};

fn add_texts() {
    ows_ui::texts::add(
        include_str!("../texts/en.json"),
        include_str!("../texts/zh-CN.json"),
    );
}

/// "Signing in and security": the person's own ways to sign in. Everyone has it, among their own settings.
pub fn security() -> Entry {
    add_texts();
    Entry {
        id: "security",
        name: "admin.identity.security.title",
        icon: "shield",
        module: "identity",
        routes: &["security"],
        pinned: false,
        admins: false,
        page: |window, cx| {
            Box::new(cx.new(|cx| Board::new(window, cx, own_security::Security::new)))
        },
    }
}

pub fn entry() -> Entry {
    add_texts();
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
