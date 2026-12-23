//! Groups: the groups of the organization, their conversations and collaborative inboxes, their members, and their
//! settings. The page's app is `modules/organization/client/GroupsApp.tsx`.

mod app;
mod conversations;
mod create;
mod group;
mod list;
mod members;
mod moderation;
mod settings;
mod shared;
mod spaces;
mod thread;

use ows_ui::{Entry, page};

pub fn entry() -> Entry {
    ows_ui::texts::add(
        include_str!("../texts/en.json"),
        include_str!("../texts/zh-CN.json"),
    );
    Entry {
        id: "groups",
        name: "groups.app.title",
        icon: "group",
        module: "organization",
        routes: &["groups"],
        pinned: false,
        admins: false,
        page: page!(app::Groups),
    }
}

#[cfg(test)]
mod tests {
    use std::{fs, path::Path};

    #[test]
    fn texts_are_complete() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let files = fs::read_dir(folder).unwrap();
        let files: Vec<_> = files
            .map(|file| fs::read_to_string(file.unwrap().path()).unwrap())
            .collect();
        ows_ui::texts::check(
            include_str!("../texts/en.json"),
            include_str!("../texts/zh-CN.json"),
            &files.iter().map(String::as_str).collect::<Vec<_>>(),
            &["groups."],
        );
    }
}
