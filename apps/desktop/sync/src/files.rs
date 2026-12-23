//! The computer's files, as the engine needs them. Everything that touches the file system goes through `Files`: the
//! disk in the client, and in the tests a file system in memory that fails at any step. Files that are fetched only
//! when they are opened (File Provider on macOS, Cloud Files on Windows) would be another implementation; they need
//! signed packages and are not here.

use crate::names::System;
use serde::{Deserialize, Serialize};
use std::{
    ffi::OsString,
    io::{self, Read, Seek, Write},
    path::Path,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Kind {
    File,
    Folder,
    /// A symbolic link. It is never followed: what it leads to may be anywhere.
    Link,
    /// A device, a pipe, a folder of another disk.
    Other,
}

/// Whether nothing is at the path that was asked for, also where one of its folders is a file by now.
pub(crate) fn is_absent(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
    )
}

/// What a file is, whatever it is called. A number of the file system is given again after a file is gone, so the
/// time it was made belongs to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Identity {
    pub number: (u64, u64),
    pub born: i64,
}

/// What the system says about an entry without reading it. Two equal ones mean that nobody wrote in between.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Seen {
    pub kind: Kind,
    pub size: u64,
    /// When it was written, in nanoseconds since 1970.
    pub modified: i64,
    /// When anything about it changed, which no program can set back. Zero where the system has none.
    pub changed: i64,
    pub identity: Option<Identity>,
    pub read_only: bool,
}

pub trait Source: Read + Seek + Send {}
impl<T: Read + Seek + Send> Source for T {}

/// A file that is being written.
pub trait Sink: Write + Send {
    /// Everything that was written is on the disk when this returns.
    fn keep(&mut self) -> io::Result<()>;
}

pub trait Files: Send + Sync {
    fn system(&self) -> System {
        System::HERE
    }
    /// The entry itself, never what a symbolic link leads to.
    fn look(&self, path: &Path) -> io::Result<Seen>;
    fn list(&self, folder: &Path) -> io::Result<Vec<(OsString, Seen)>>;
    fn read(&self, path: &Path) -> io::Result<Box<dyn Source>>;
    /// A new file only this person reads and writes, or one that is there to go on with at its end.
    fn write(&self, path: &Path, go_on: bool) -> io::Result<Box<dyn Sink>>;
    /// Gives a file its time and, for one that is only for reading, takes away the right to write. `like` is the file
    /// it takes the place of, whose other rights it gets.
    fn dress(
        &self,
        path: &Path,
        modified_ms: i64,
        read_only: bool,
        like: Option<&Path>,
    ) -> io::Result<()>;
    fn set_read_only(&self, path: &Path, read_only: bool) -> io::Result<()>;
    fn make_folder(&self, path: &Path) -> io::Result<()>;
    /// Renames, and fails with `AlreadyExists` where something is at `to`: it never replaces.
    fn place(&self, from: &Path, to: &Path) -> io::Result<()>;
    /// Puts `new` where `target` is. What was there is afterwards at `old`, whoever wrote it and whenever. A break in
    /// between leaves both, under two of the three names.
    fn replace(&self, new: &Path, target: &Path, old: &Path) -> io::Result<()>;
    /// Removes a file for good. Only for what the engine made itself, and for what it has just compared.
    fn remove(&self, path: &Path) -> io::Result<()>;
    fn remove_empty_folder(&self, path: &Path) -> io::Result<()>;
    /// Moves a file or a folder with everything in it to the system's trash.
    fn trash(&self, path: &Path) -> io::Result<()>;
    /// The names in a folder are on the disk when this returns.
    fn keep_names(&self, folder: &Path) -> io::Result<()>;
    /// How many bytes this person can still write there, where the system says it.
    fn room(&self, path: &Path) -> Option<u64>;
}
