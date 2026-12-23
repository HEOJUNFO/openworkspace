//! The synced folder itself: which one can be it, how it is known again wherever it is, and how it is left.

use crate::{
    engine::{Engine, Options},
    files::{Files, Kind, is_absent},
    known::{Fault, Folder, TOP},
    names::{HOLD, passed_over},
    report::Trouble,
    tree::Tree,
};
use std::{
    io,
    path::{Path, PathBuf},
};

/// Why a folder cannot become the synced one.
#[derive(Debug)]
pub enum Unfit {
    /// There is something in it already.
    NotEmpty,
    /// Another program keeps this folder the same as its cloud. Two of them in one folder undo each other's work.
    InCloud(&'static str),
    Here(io::Error),
    Store(Fault),
}

impl Engine {
    /// Makes `folder` the synced folder. It is made where it is not there, and has to be empty where it is, unless
    /// `merge` says that its files are to be compared with Drive's.
    pub fn found(mut options: Options, folder: &Path, merge: bool) -> Result<Self, Unfit> {
        if let Some(cloud) = other_cloud(folder) {
            return Err(Unfit::InCloud(cloud));
        }
        let files = &options.files;
        let mut above = folder.ancestors().skip(1);
        if above.any(|above| files.look(&above.join(HOLD)).is_ok()) {
            return Err(Unfit::InCloud("Open Workspace"));
        }
        match files.look(folder) {
            Err(error) if is_absent(&error) => {
                files.make_folder(folder).map_err(Unfit::Here)?;
            }
            Err(error) => return Err(Unfit::Here(error)),
            Ok(seen) if seen.kind != Kind::Folder => return Err(Unfit::NotEmpty),
            Ok(_) => {}
        }
        let strange = files.list(folder).map_err(Unfit::Here)?;
        let strange = strange.iter().any(|(name, _)| {
            let name = name.to_string_lossy();
            name != HOLD && !passed_over(&name)
        });
        if strange && !merge {
            return Err(Unfit::NotEmpty);
        }
        let mark = write_mark(files.as_ref(), folder).map_err(Unfit::Here)?;
        let kept = Folder {
            path: folder.to_string_lossy().into_owned(),
            mark,
        };
        let my_files = options.words.my_files.clone();
        let known = &mut options.known;
        known
            .set("folder", &kept)
            .and_then(|()| known.set("my files", &my_files))
            .map_err(Unfit::Store)?;
        let engine = Self::open(options).map_err(Unfit::Store)?;
        Ok(engine.expect("a folder was just set"))
    }

    pub(crate) fn set_folder(&mut self, mark: String) -> Result<(), Fault> {
        let folder = Folder {
            path: self.root.to_string_lossy().into_owned(),
            mark,
        };
        self.known.set("folder", &folder)?;
        self.mark = folder.mark;
        Ok(())
    }

    /// The synced folder is somewhere else now, moved there by the person. Answers whether it is the same one.
    pub fn moved_to(&mut self, folder: &Path) -> Result<bool, Fault> {
        if read_mark(self.files.as_ref(), folder).as_deref() != Some(&self.mark) {
            return Ok(false);
        }
        self.root = folder.to_owned();
        self.carrier.root = folder.to_owned();
        self.tree = Tree::new(folder.to_owned());
        self.set_folder(self.mark.clone())?;
        self.look_at_everything();
        Ok(true)
    }

    /// Ends syncing for good. The files stay as they are, as ordinary files.
    pub fn stop(mut self) -> Result<Vec<Trouble>, Fault> {
        let troubles = self.status().troubles;
        if self.folder_is_there() {
            let _ = self.mend();
        }
        self.known.clear()?;
        let hold = self.root.join(HOLD);
        if let Ok(left) = self.files.list(&hold) {
            for (name, _) in left {
                let name = name.to_string_lossy();
                // Bytes that were on their way here are in Drive. Anything else is somebody's.
                if name == MARK || name.ends_with(".part") {
                    let _ = self.files.remove(&hold.join(&*name));
                }
            }
            let _ = self.files.remove_empty_folder(&hold);
        }
        Ok(troubles)
    }

    pub(crate) fn folder_is_there(&mut self) -> bool {
        match read_mark(self.files.as_ref(), &self.root) {
            Some(mark) => mark == self.mark,
            None => {
                // Somebody tidied up the hidden folder. What was synced says whether this is the same folder.
                let is_there = self.files.look(&self.root).is_ok()
                    && self.known.entries().values().any(|entry| {
                        entry.parent == TOP
                            && entry.seen.identity.is_some()
                            && self
                                .files
                                .look(&self.root.join(&entry.here))
                                .is_ok_and(|seen| seen.identity == entry.seen.identity)
                    });
                is_there
                    && write_mark(self.files.as_ref(), &self.root)
                        .is_ok_and(|mark| self.set_folder(mark).is_ok())
            }
        }
    }
}

/// The program that already keeps a folder in step with something else, as far as its path says so.
fn other_cloud(folder: &Path) -> Option<&'static str> {
    const FOLDERS: [(&str, &str); 9] = [
        ("Mobile Documents", "iCloud Drive"),
        ("iCloudDrive", "iCloud Drive"),
        ("CloudStorage", "macOS"),
        ("Dropbox", "Dropbox"),
        ("OneDrive", "OneDrive"),
        ("Google Drive", "Google Drive"),
        ("GoogleDrive", "Google Drive"),
        ("Nextcloud", "Nextcloud"),
        ("Box", "Box"),
    ];
    if cfg!(target_os = "macos")
        && let Some(home) = std::env::var_os("HOME").map(PathBuf::from)
        && let Ok(inner) = folder.strip_prefix(&home)
        && let Some(first @ ("Desktop" | "Documents")) =
            inner.iter().next().and_then(|name| name.to_str())
        && home
            .join("Library/Mobile Documents/com~apple~CloudDocs")
            .join(first)
            .exists()
    {
        // The person has these two in iCloud as well.
        return Some("iCloud Drive");
    }
    folder.components().find_map(|part| {
        let part = part.as_os_str().to_string_lossy();
        let named = |(name, _): &&(&str, &str)| {
            // `OneDrive - Company` and `Dropbox (Personal)` too.
            part.strip_prefix(name)
                .is_some_and(|rest| rest.is_empty() || rest.starts_with([' ', '-']))
        };
        FOLDERS.iter().find(named).map(|(_, program)| *program)
    })
}

pub(crate) const MARK: &str = "folder";

/// Writes the mark by which the folder is known again, and makes the place where files arrive.
pub(crate) fn write_mark(files: &dyn Files, folder: &Path) -> io::Result<String> {
    let hold = folder.join(HOLD);
    match files.make_folder(&hold) {
        Err(error) if error.kind() != io::ErrorKind::AlreadyExists => return Err(error),
        _ => {}
    }
    let mut bytes = [0u8; 12];
    getrandom::fill(&mut bytes).expect("the system gives random bytes");
    let mark: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
    let path = hold.join(MARK);
    if files.look(&path).is_ok() {
        files.remove(&path)?;
    }
    let mut file = files.write(&path, false)?;
    file.write_all(mark.as_bytes())?;
    file.keep()?;
    drop(file);
    files.keep_names(&hold)?;
    Ok(mark)
}
fn read_mark(files: &dyn Files, folder: &Path) -> Option<String> {
    let mut mark = String::new();
    let mut file = files.read(&folder.join(HOLD).join(MARK)).ok()?;
    io::Read::read_to_string(&mut file, &mut mark).ok()?;
    Some(mark)
}
