//! How this client came onto the computer. Each package says so in a file beside the program; a client that was started
//! from its source has none, and changes nothing about the computer.

use std::path::{Path, PathBuf};

/// The file that names the kind of package, and below it everything an archive brought. A macOS application needs none:
/// it is one by its bundle.
const NOTE: &str = "package";

/// `DesktopPackageKind` of the contract.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Dmg,
    Installer,
    Deb,
    Archive,
}
impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Dmg => "dmg",
            Self::Installer => "exe",
            Self::Deb => "deb",
            Self::Archive => "tar.gz",
        }
    }
    fn of(name: &str) -> Option<Self> {
        [Self::Installer, Self::Deb, Self::Archive]
            .into_iter()
            .find(|kind| kind.name() == name)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Installed {
    pub kind: Kind,
    /// Everything that belongs to it: the application on macOS, the folder of the program elsewhere.
    pub root: PathBuf,
    pub program: PathBuf,
}

impl Installed {
    pub fn here() -> Option<Self> {
        Self::at(&std::env::current_exe().ok()?.canonicalize().ok()?)
    }

    fn at(program: &Path) -> Option<Self> {
        let of = |kind, root: &Path| Self {
            kind,
            root: root.to_owned(),
            program: program.to_owned(),
        };
        if cfg!(target_os = "macos") {
            let bundle = program.ancestors().nth(3)?;
            // One that is opened from the disk image, or that macOS runs from a place of its own, is not installed yet.
            let of_its_own = |part: &std::ffi::OsStr| part == "AppTranslocation";
            let elsewhere = bundle.starts_with("/Volumes") || bundle.iter().any(of_its_own);
            return (bundle.extension()? == "app" && !elsewhere).then(|| of(Kind::Dmg, bundle));
        }
        let folder = program.parent()?;
        let note = std::fs::read_to_string(folder.join(NOTE)).ok()?;
        Some(of(Kind::of(note.lines().next()?.trim())?, folder))
    }

    /// Whether the folder holds the client alone. An archive's files may have been put among a person's own, and a
    /// folder that is replaced takes everything in it along.
    pub(crate) fn is_alone(&self) -> bool {
        if self.kind != Kind::Archive {
            return true;
        }
        let Ok(note) = std::fs::read_to_string(self.root.join(NOTE)) else {
            return false;
        };
        let brought: Vec<_> = note.lines().skip(1).map(str::trim).collect();
        std::fs::read_dir(&self.root).is_ok_and(|mut entries| {
            entries.all(|entry| {
                entry.is_ok_and(|entry| brought.iter().any(|name| *name == entry.file_name()))
            })
        })
    }

    /// The command line that came with the client. macOS has a place of its own for programs beside the first.
    pub(crate) fn command(&self) -> PathBuf {
        self.root.join(match self.kind {
            Kind::Dmg => "Contents/Helpers/ows",
            Kind::Installer => r"command\ows.exe",
            Kind::Deb | Kind::Archive => "command/ows",
        })
    }

    /// A file that came beside the program.
    pub(crate) fn part(&self, name: &str) -> PathBuf {
        self.root.join(name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::Folder;

    #[test]
    fn an_archive_knows_whether_its_folder_is_its_own() {
        let folder = Folder::new("alone");
        let archive = Installed {
            kind: Kind::Archive,
            root: folder.0.clone(),
            program: folder.0.join("open-workspace"),
        };
        assert!(!archive.is_alone(), "without its note nothing is known");
        std::fs::write(folder.0.join(NOTE), "tar.gz\nopen-workspace\npackage\n").unwrap();
        std::fs::write(&archive.program, "").unwrap();
        assert!(archive.is_alone());
        std::fs::write(folder.0.join("ripgrep"), "").unwrap();
        assert!(!archive.is_alone());
    }

    #[test]
    fn a_client_knows_how_it_was_installed() {
        assert_eq!(Installed::here(), None, "a test is no package");
        let folder = Folder::new("installed");
        if cfg!(target_os = "macos") {
            let root = Path::new("/Applications/Open Workspace.app");
            let found = Installed::at(&root.join("Contents/MacOS/open-workspace")).unwrap();
            assert_eq!((found.kind, found.root.as_path()), (Kind::Dmg, root));
            let image = "/Volumes/Open Workspace/Open Workspace.app/Contents/MacOS/open-workspace";
            assert_eq!(Installed::at(Path::new(image)), None);
            return;
        }
        std::fs::write(folder.0.join(NOTE), "tar.gz\nopen-workspace\npackage\n").unwrap();
        let found = Installed::at(&folder.0.join("open-workspace")).unwrap();
        assert_eq!((found.kind, &found.root), (Kind::Archive, &folder.0));
    }
}
