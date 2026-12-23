//! Hears from the system what changes in the synced folder: FSEvents, inotify or ReadDirectoryChangesW.
//!
//! It is a hint and no more. A path that comes is looked at again, everything is when the system lost count, and once
//! in an hour everything is in any case.

use notify::{Event, EventHandler, EventKind, RecommendedWatcher, RecursiveMode, Watcher as _};
use std::path::{Path, PathBuf};

/// Ends when it is dropped.
pub struct Watch {
    _watcher: RecommendedWatcher,
}

/// Turns what the system says into paths of the synced folder.
struct Ear<Tell> {
    /// The folder as the person named it, and as the system does.
    root: PathBuf,
    real: PathBuf,
    tell: Tell,
}

impl<Tell: Fn(Option<Vec<PathBuf>>) + Send + 'static> EventHandler for Ear<Tell> {
    fn handle_event(&mut self, event: notify::Result<Event>) {
        let Ok(event) = event else {
            (self.tell)(None);
            return;
        };
        if event.need_rescan() {
            (self.tell)(None);
            return;
        }
        if matches!(event.kind, EventKind::Access(_)) {
            return;
        }
        let paths = event
            .paths
            .iter()
            .map(|path| match path.strip_prefix(&self.real) {
                Ok(inner) => self.root.join(inner),
                Err(_) => path.clone(),
            });
        (self.tell)(Some(paths.collect()));
    }
}

/// None where the system cannot watch the folder, as on some network disks. It is looked at more often then.
pub fn watch(root: &Path, tell: impl Fn(Option<Vec<PathBuf>>) + Send + 'static) -> Option<Watch> {
    let real = root.canonicalize().ok()?;
    let ear = Ear {
        root: root.to_owned(),
        real: real.clone(),
        tell,
    };
    let mut watcher = notify::recommended_watcher(ear).ok()?;
    watcher.watch(&real, RecursiveMode::Recursive).ok()?;
    Some(Watch { _watcher: watcher })
}
