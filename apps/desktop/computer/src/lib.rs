//! What the client does with the computer it runs on, and no window: it runs once, starts with the computer, writes a
//! report when it ends unexpectedly, takes updates, and brings the command line with it. The rules are in
//! `apps/desktop/DESIGN.md`, "On the computer".

pub mod command_line;
pub mod installed;
pub mod once;
pub mod reports;
pub mod start_up;
pub mod update;

pub use installed::Installed;

use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

/// The person's own folder.
pub(crate) fn home() -> Option<PathBuf> {
    let name = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
    std::env::var_os(name).map(PathBuf::from)
}

/// Writes a file that only this person reads, whole or not at all.
pub(crate) fn write_own(path: &Path, text: &str) -> io::Result<()> {
    let partial = path.with_extension("part");
    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut file = options.open(&partial)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()?;
    fs::rename(&partial, path)
}

#[cfg(test)]
pub(crate) mod testing {
    use std::path::PathBuf;

    /// A folder of the test's own, which goes with it.
    pub struct Folder(pub PathBuf);
    impl Folder {
        pub fn new(name: &str) -> Self {
            let mut random = [0u8; 6];
            getrandom::fill(&mut random).unwrap();
            let unique = random.map(|byte| format!("{byte:02x}")).concat();
            let path = std::env::temp_dir().join(format!("ows-{name}-{unique}"));
            std::fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }
    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
}
