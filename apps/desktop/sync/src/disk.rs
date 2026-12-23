//! The computer's own disk.

use crate::files::{Files, Identity, Kind, Seen, Sink, Source};
use std::{
    ffi::OsString,
    fs::{self, File, Metadata, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

/// `trash` is where removed files go. The client leaves it out and uses the system's; a test names a folder.
#[derive(Clone, Debug, Default)]
pub struct Disk {
    trash: Option<PathBuf>,
}

impl Disk {
    /// A disk whose trash is a folder of the caller's.
    pub fn with_trash(folder: impl Into<PathBuf>) -> Self {
        Self {
            trash: Some(folder.into()),
        }
    }
}

struct Written(File);
impl Write for Written {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.write(bytes)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.0.flush()
    }
}
impl Sink for Written {
    fn keep(&mut self) -> io::Result<()> {
        self.0.sync_all()
    }
}

fn nanoseconds(time: io::Result<SystemTime>) -> i64 {
    let Ok(time) = time else { return 0 };
    match time.duration_since(UNIX_EPOCH) {
        Ok(since) => since.as_nanos() as i64,
        Err(before) => -(before.duration().as_nanos() as i64),
    }
}

fn seen(path: &Path, about: &Metadata, disk: Option<u64>) -> Seen {
    let kind = if about.is_file() {
        Kind::File
    } else if about.is_symlink() {
        Kind::Link
    } else if about.is_dir() && disk.is_none_or(|disk| system::disk_of(about) == disk) {
        Kind::Folder
    } else {
        Kind::Other
    };
    let born = nanoseconds(about.created());
    Seen {
        kind,
        size: if kind == Kind::File { about.len() } else { 0 },
        modified: nanoseconds(about.modified()),
        changed: system::changed(about),
        identity: system::number(path, about).map(|number| Identity { number, born }),
        read_only: system::read_only(about),
    }
}

impl Files for Disk {
    fn look(&self, path: &Path) -> io::Result<Seen> {
        Ok(seen(path, &fs::symlink_metadata(path)?, None))
    }

    fn list(&self, folder: &Path) -> io::Result<Vec<(OsString, Seen)>> {
        let disk = system::disk_of(&fs::symlink_metadata(folder)?);
        let mut found = vec![];
        for entry in fs::read_dir(folder)? {
            let entry = entry?;
            match entry.metadata() {
                Ok(about) => {
                    found.push((entry.file_name(), seen(&entry.path(), &about, Some(disk))));
                }
                // It went between the two questions.
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => return Err(error),
            }
        }
        Ok(found)
    }

    fn read(&self, path: &Path) -> io::Result<Box<dyn Source>> {
        Ok(Box::new(File::open(path)?))
    }

    fn write(&self, path: &Path, go_on: bool) -> io::Result<Box<dyn Sink>> {
        let mut options = OpenOptions::new();
        if go_on {
            options.append(true);
        } else {
            options.write(true).create_new(true);
            system::own(&mut options);
        }
        Ok(Box::new(Written(options.open(path)?)))
    }

    fn dress(
        &self,
        path: &Path,
        modified_ms: i64,
        read_only: bool,
        like: Option<&Path>,
    ) -> io::Result<()> {
        let time = Duration::from_millis(modified_ms.unsigned_abs());
        let time = if modified_ms < 0 {
            UNIX_EPOCH - time
        } else {
            UNIX_EPOCH + time
        };
        File::options().write(true).open(path)?.set_modified(time)?;
        if let Some(like) = like.and_then(|like| fs::symlink_metadata(like).ok()) {
            fs::set_permissions(path, like.permissions())?;
        }
        self.set_read_only(path, read_only)
    }

    fn set_read_only(&self, path: &Path, read_only: bool) -> io::Result<()> {
        let about = fs::symlink_metadata(path)?;
        if system::read_only(&about) == read_only || !about.is_file() {
            return Ok(());
        }
        fs::set_permissions(path, system::with_read_only(about.permissions(), read_only))
    }

    fn make_folder(&self, path: &Path) -> io::Result<()> {
        system::make_own_folder(path)
    }

    fn place(&self, from: &Path, to: &Path) -> io::Result<()> {
        if let Some(done) = system::rename_new(from, to) {
            return done;
        }
        // A disk that cannot rename so, such as a memory card or a network folder. A second name of the file fails
        // where something is there; without second names too, the gap between looking and renaming is a moment.
        if fs::hard_link(from, to).is_ok() {
            return fs::remove_file(from);
        }
        match fs::symlink_metadata(to) {
            Ok(_) => Err(io::ErrorKind::AlreadyExists.into()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => fs::rename(from, to),
            Err(error) => Err(error),
        }
    }

    fn replace(&self, new: &Path, target: &Path, old: &Path) -> io::Result<()> {
        if system::exchange(new, target).is_some_and(|done| done.is_ok()) {
            return self.place(new, old);
        }
        self.place(target, old)?;
        self.place(new, target).inspect_err(|_| {
            // Back to what it was. Where this fails too, the start of the engine puts it back (`mend.rs`).
            let _ = self.place(old, target);
        })
    }

    fn remove(&self, path: &Path) -> io::Result<()> {
        if cfg!(windows) {
            // Windows removes no file that is only for reading.
            self.set_read_only(path, false)?;
        }
        fs::remove_file(path)
    }

    fn remove_empty_folder(&self, path: &Path) -> io::Result<()> {
        fs::remove_dir(path)
    }

    fn trash(&self, path: &Path) -> io::Result<()> {
        let Some(folder) = &self.trash else {
            return system::trash(path);
        };
        fs::create_dir_all(folder)?;
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let mut number = 1;
        loop {
            match self.place(path, &folder.join(format!("{number} {name}"))) {
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => number += 1,
                done => return done,
            }
        }
    }

    fn keep_names(&self, folder: &Path) -> io::Result<()> {
        system::keep_names(folder)
    }

    fn room(&self, path: &Path) -> Option<u64> {
        system::room(path)
    }
}

#[cfg(unix)]
mod system {
    use super::*;
    use rustix::fs::{CWD, RenameFlags, renameat_with, statvfs};
    use std::{
        fs::Permissions,
        os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt},
    };

    pub fn disk_of(about: &Metadata) -> u64 {
        about.dev()
    }
    pub fn changed(about: &Metadata) -> i64 {
        about.ctime() * 1_000_000_000 + about.ctime_nsec()
    }
    pub fn number(_: &Path, about: &Metadata) -> Option<(u64, u64)> {
        Some((about.ino(), 0))
    }
    pub fn read_only(about: &Metadata) -> bool {
        about.is_file() && about.mode() & 0o200 == 0
    }
    pub fn with_read_only(rights: Permissions, read_only: bool) -> Permissions {
        let mode = rights.mode() & 0o7777;
        Permissions::from_mode(if read_only {
            mode & !0o222
        } else {
            mode | 0o200
        })
    }
    pub fn own(options: &mut OpenOptions) {
        options.mode(0o600);
    }
    pub fn make_own_folder(path: &Path) -> io::Result<()> {
        fs::DirBuilder::new().mode(0o700).create(path)
    }

    /// Nothing where the disk cannot do it.
    fn renamed(from: &Path, to: &Path, how: RenameFlags) -> Option<io::Result<()>> {
        use rustix::io::Errno;
        match renameat_with(CWD, from, CWD, to, how) {
            Err(Errno::INVAL | Errno::NOTSUP | Errno::NOSYS) => None,
            done => Some(done.map_err(Into::into)),
        }
    }
    pub fn rename_new(from: &Path, to: &Path) -> Option<io::Result<()>> {
        renamed(from, to, RenameFlags::NOREPLACE)
    }
    pub fn exchange(one: &Path, other: &Path) -> Option<io::Result<()>> {
        renamed(one, other, RenameFlags::EXCHANGE)
    }
    pub fn keep_names(folder: &Path) -> io::Result<()> {
        File::open(folder)?.sync_all()
    }
    pub fn room(path: &Path) -> Option<u64> {
        let disk = statvfs(path).ok()?;
        Some(disk.f_bavail.saturating_mul(disk.f_frsize))
    }

    #[cfg(target_os = "macos")]
    pub fn trash(path: &Path) -> io::Result<()> {
        use objc2_foundation::{NSFileManager, NSURL};
        let name = path.to_str().ok_or(io::ErrorKind::InvalidFilename)?;
        let url = NSURL::fileURLWithPath(&objc2_foundation::NSString::from_str(name));
        NSFileManager::defaultManager()
            .trashItemAtURL_resultingItemURL_error(&url, None)
            .map_err(|error| io::Error::other(error.localizedDescription().to_string()))
    }

    /// The trash of the freedesktop.org specification, version 1.0: the person's own, or that of the file's disk.
    #[cfg(not(target_os = "macos"))]
    pub fn trash(path: &Path) -> io::Result<()> {
        let disk = fs::symlink_metadata(path)?.dev();
        let home = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .filter(|folder| folder.is_absolute())
            .or_else(|| Some(PathBuf::from(std::env::var_os("HOME")?).join(".local/share")))
            .ok_or(io::ErrorKind::NotFound)?;
        let mut own = fs::DirBuilder::new();
        own.recursive(true).mode(0o700);
        let _ = own.create(&home);
        let (trash, top) = if fs::metadata(&home).is_ok_and(|about| about.dev() == disk) {
            (home.join("Trash"), None)
        } else {
            let top = path
                .ancestors()
                .skip(1)
                .take_while(|folder| fs::metadata(folder).is_ok_and(|about| about.dev() == disk))
                .last()
                .ok_or(io::ErrorKind::NotFound)?;
            let user = rustix::process::getuid().as_raw();
            (top.join(format!(".Trash-{user}")), Some(top))
        };
        for folder in ["info", "files"] {
            own.create(trash.join(folder))?;
        }
        let from = top
            .and_then(|top| path.strip_prefix(top).ok())
            .unwrap_or(path);
        let mut address = String::new();
        for byte in std::os::unix::ffi::OsStrExt::as_bytes(from.as_os_str()) {
            match byte {
                b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'/' | b'-' | b'.' | b'_' | b'~' => {
                    address.push(*byte as char);
                }
                _ => address.push_str(&format!("%{byte:02X}")),
            }
        }
        let now = jiff::Timestamp::now().to_zoned_datetime(jiff::tz::TimeZone::system());
        let now = now.strftime("%Y-%m-%dT%H:%M:%S").to_string();
        let name = path.file_name().ok_or(io::ErrorKind::InvalidFilename)?;
        for number in 1.. {
            let mut kept = name.to_owned();
            if number > 1 {
                kept.push(format!(".{number}"));
            }
            let mut about = kept.clone();
            about.push(".trashinfo");
            let about = trash.join("info").join(about);
            // Making the note is what reserves the name.
            let mut note = match File::create_new(&about) {
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                note => note?,
            };
            note.write_all(
                format!("[Trash Info]\nPath={address}\nDeletionDate={now}\n").as_bytes(),
            )?;
            return Disk::default()
                .place(path, &trash.join("files").join(kept))
                .inspect_err(|_| drop(fs::remove_file(&about)));
        }
        unreachable!("numbers do not end")
    }
}

#[cfg(windows)]
mod system {
    use super::*;
    use std::{fs::Permissions, os::windows::ffi::OsStrExt};
    use windows_sys::Win32::UI::Shell::{
        FO_DELETE, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_NOERRORUI, FOF_SILENT,
        FOF_WANTNUKEWARNING, SHFILEOPSTRUCTW, SHFileOperationW,
    };

    /// A folder of another disk is a reparse point, which the standard library calls no folder.
    pub fn disk_of(_: &Metadata) -> u64 {
        0
    }
    pub fn changed(_: &Metadata) -> i64 {
        0
    }
    pub fn number(path: &Path, about: &Metadata) -> Option<(u64, u64)> {
        use file_id::FileId;
        if about.is_symlink() {
            return None;
        }
        match file_id::get_file_id(path).ok()? {
            FileId::Inode {
                device_id,
                inode_number,
            } => Some((inode_number, device_id)),
            FileId::LowRes {
                volume_serial_number,
                file_index,
            } => Some((file_index, volume_serial_number.into())),
            FileId::HighRes { file_id, .. } => Some((file_id as u64, (file_id >> 64) as u64)),
        }
    }
    pub fn read_only(about: &Metadata) -> bool {
        about.is_file() && about.permissions().readonly()
    }
    pub fn with_read_only(mut rights: Permissions, read_only: bool) -> Permissions {
        rights.set_readonly(read_only);
        rights
    }
    /// A new file gets the rights of the folder it is made in, which is the person's own.
    pub fn own(_: &mut OpenOptions) {}
    pub fn make_own_folder(path: &Path) -> io::Result<()> {
        fs::create_dir(path)
    }
    pub fn rename_new(_: &Path, _: &Path) -> Option<io::Result<()>> {
        None
    }
    pub fn exchange(_: &Path, _: &Path) -> Option<io::Result<()>> {
        None
    }
    /// NTFS keeps names in its journal; a folder cannot be flushed.
    pub fn keep_names(_: &Path) -> io::Result<()> {
        Ok(())
    }
    pub fn room(_: &Path) -> Option<u64> {
        None
    }
    pub fn trash(path: &Path) -> io::Result<()> {
        // The list of names ends with two zeros.
        let names: Vec<u16> = path.as_os_str().encode_wide().chain([0, 0]).collect();
        // Without the warning, what does not fit into the Recycle Bin would be gone for good and nobody told.
        let how =
            FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_NOERRORUI | FOF_SILENT | FOF_WANTNUKEWARNING;
        let mut asked = SHFILEOPSTRUCTW {
            wFunc: FO_DELETE,
            pFrom: names.as_ptr(),
            fFlags: how as u16,
            ..Default::default()
        };
        // SAFETY: the structure is whole, and the names live until the call returns.
        let answer = unsafe { SHFileOperationW(&mut asked) };
        if answer != 0 || asked.fAnyOperationsAborted != 0 {
            return Err(io::Error::other(format!(
                "the Recycle Bin did not take it ({answer})"
            )));
        }
        Ok(())
    }
}
