//! Files that are dragged out of the window, onto the desktop or into another program. The system takes files of the
//! disk alone, so they are fetched as soon as the drag begins, and go along if they have arrived when it leaves.

use crate::{Drive, disk::name_on_disk, file::File};
use gpui::{App, Context, Entity, ExternalDragPayload, FileDragPaths, Window};
use ows_client::{CallError, transfer};
use ows_ui::{Answer, Calls, Words, parts::toast};
use std::{collections::HashMap, path::PathBuf};

/// What is fetched ahead for a drag, in bytes. More would seldom arrive in time.
const MOST: i64 = 64 << 20;

/// Where the copies are, by the files' ids. One that is on its way has none yet.
#[derive(Default)]
pub struct Leaving(HashMap<String, Option<PathBuf>>);

/// Whether all of them can be handed to another program as they are.
fn can_leave(files: &[File]) -> bool {
    let may = |file: &File| {
        file.kind == "upload" && file.capabilities.can_download && !file.is_protected()
    };
    !files.is_empty()
        && files.iter().all(may)
        && files.iter().map(|file| file.bytes().max(0)).sum::<i64>() <= MOST
}

impl Drive {
    /// Fetches the files that are being dragged, for the case that they leave the window.
    pub fn prepare_to_leave(&mut self, files: &[File], cx: &mut Context<Self>) {
        if !can_leave(files) {
            return;
        }
        // What was dragged before was taken long ago.
        self.leaving.0.clear();
        let folder = std::env::temp_dir().join("open-workspace-dragged");
        for file in files {
            self.leaving.0.insert(file.id.clone(), None);
            // Two files of one name stay apart.
            let folder = folder.join(name_on_disk(&file.id));
            let (id, name) = (file.id.clone(), name_on_disk(&file.name));
            let route = transfer::content_of(&file.id);
            cx.work(
                move |api| {
                    let failed = |error: std::io::Error| CallError::Unreadable(error.to_string());
                    let _ = std::fs::remove_dir_all(&folder);
                    std::fs::create_dir_all(&folder).map_err(failed)?;
                    let path = folder.join(name);
                    transfer::download(&api, &route, &path, |_, _| true)?;
                    Ok(path)
                },
                move |this, answer: Answer<PathBuf>, _| {
                    if let (Ok(path), Some(copy)) = (answer, this.leaving.0.get_mut(&id)) {
                        *copy = Some(path);
                    }
                },
            );
        }
    }
}

/// What the system gets when the drag leaves the window.
pub fn payload(
    drive: &Entity<Drive>,
    files: &[File],
    window: &mut Window,
    cx: &mut App,
) -> Option<ExternalDragPayload> {
    if !can_leave(files) {
        toast(cx.text("drive.dragDownload"), window, cx);
        return None;
    }
    let copies = &drive.read(cx).leaving.0;
    let paths: Option<Vec<_>> = files
        .iter()
        .map(|file| Some((copies.get(&file.id)?.clone()?, false)))
        .collect();
    if paths.is_none() {
        toast(cx.text("drive.dragTooSoon"), window, cx);
    }
    paths.map(|paths| ExternalDragPayload::Files(FileDragPaths::new(paths)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_bytes_that_may_be_downloaded_leave() {
        let mut file = File {
            kind: "upload".into(),
            ..Default::default()
        };
        assert!(can_leave(std::slice::from_ref(&file)));
        file.capabilities.can_download = false;
        assert!(!can_leave(std::slice::from_ref(&file)));
        let document = File {
            kind: "doc".into(),
            ..Default::default()
        };
        assert!(!can_leave(&[document]) && !can_leave(&[]));
    }
}
