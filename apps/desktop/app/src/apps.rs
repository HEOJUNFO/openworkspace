//! The apps of the client, in the order of the rail. An app is a crate of its own under `apps/desktop/apps`.

use ows_ui::Entry;

pub fn all() -> Vec<Entry> {
    vec![ows_todos::entry()]
}
