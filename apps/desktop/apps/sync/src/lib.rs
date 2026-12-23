//! Drive's files on this computer: the view that chooses the folder and what is kept in it, and says how things stand,
//! what waits, what the person has to decide and what did not go. The engine is the crate `ows-sync`.

mod begin;
mod choose;
mod folder;
mod trouble;
mod view;

pub use folder::{Folder, Means, Stands, begin};
pub use view::{Begun, SyncFolder};

use ows_ui::{Entry, page};

pub fn entry() -> Entry {
    texts();
    Entry {
        id: "sync",
        name: "sync.name",
        icon: "cloud_sync",
        module: "drive",
        routes: &["sync"],
        pinned: false,
        admins: false,
        page: page!(SyncFolder),
    }
}

/// Adds the texts, for whoever shows the view without the entry, as the first run does.
pub fn texts() {
    ows_ui::texts::add(
        include_str!("../texts/en.json"),
        include_str!("../texts/zh-CN.json"),
    );
}
