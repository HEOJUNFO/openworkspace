//! Drive, as the engine needs it. `drive.rs` is the workspace; the tests have a stand-in that breaks where they say.

use ows_client::api::Answer;
use std::io::Write;

/// The id of an entry in Drive.
pub type Id = String;
/// Where "My files" would stand among ids: the top of the person's own Drive has none.
pub const MINE: &str = "";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sort {
    Folder,
    /// Bytes someone uploaded.
    File,
    /// What an app of the workspace makes, by its kind. On the computer it is a link to it.
    Document(String),
}

/// Why an entry of Drive is not on the computer, whatever is done there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kept {
    /// It opens only in a browser that was approved for it (decision 0044).
    Protected,
    /// Its settings let this person read it and take no copy.
    NoCopies,
}

/// What the person may do with an entry.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rights {
    pub edit: bool,
    /// Put something new into this folder.
    pub add: bool,
    pub shift: bool,
    pub trash: bool,
    /// Nobody changes it until it is unlocked, as while it waits for approval.
    pub locked: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub id: Id,
    /// The folder it is in. `MINE` for the top of the person's own Drive, and none where that is not theirs to see.
    pub parent: Option<Id>,
    pub name: String,
    pub sort: Sort,
    /// Goes up with every change of the content, and with nothing else. A document's is always zero: its link stays.
    pub revision: i64,
    pub size: u64,
    pub modified_ms: i64,
    pub rights: Rights,
    pub kept_there: Option<Kept>,
    pub trashed: bool,
}

/// A file's bytes as they begin to arrive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Arriving {
    /// The revision the bytes are at least of.
    pub revision: i64,
    pub length: Option<u64>,
}

/// Bytes on their way to Drive. It is kept on the computer, so that a start goes on with it.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Sending {
    pub upload: String,
    /// The file it makes, or whose bytes it replaces.
    pub file: Id,
    pub size: u64,
    pub offset: u64,
    /// A part that is not the last is a multiple of this.
    pub part: u64,
    /// Where the last part begins. Until it is sent, nothing in Drive has changed.
    pub last: u64,
    pub finished: bool,
}

/// Where bytes go.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum To {
    New { folder: Id, name: String },
    File(Id),
}

/// Hears how many bytes went and says whether to go on.
pub type GoOn<'a> = &'a mut dyn FnMut(u64) -> bool;

pub trait Remote: Send + Sync {
    /// The workspace's address, for links.
    fn address(&self) -> String;
    /// Every entry the person can see, those in Trash included.
    fn list(&self) -> Answer<Vec<Entry>>;
    fn one(&self, id: &str) -> Answer<Option<Entry>>;
    /// The SHA-256 of a revision's bytes, where Drive knows it.
    fn hash(&self, id: &str, revision: i64) -> Answer<Option<String>>;
    /// The revision whose bytes have this hash, the newest first.
    fn revision_of(&self, id: &str, sha256: &str) -> Answer<Option<i64>>;
    /// Whether the version right before `revision` is `seen`: false where someone's version was replaced unseen.
    fn follows(&self, id: &str, revision: i64, seen: i64) -> Answer<bool>;
    /// Writes the bytes from `from` on. `begin` hears first what arrives and says whether to take it. Answers false
    /// where it was not taken, or `go_on` ended it.
    fn fetch(
        &self,
        id: &str,
        from: u64,
        begin: &mut dyn FnMut(Arriving) -> bool,
        out: &mut dyn Write,
        go_on: GoOn,
    ) -> Answer<bool>;
    fn send_begin(&self, to: &To, size: u64, sha256: &str) -> Answer<Sending>;
    fn send_again(&self, upload: &str) -> Answer<Sending>;
    /// Sends the bytes from `sending.offset` up to `until`. Answers false where `go_on` ended it.
    fn send(
        &self,
        sending: &mut Sending,
        from: &mut dyn crate::files::Source,
        until: u64,
        go_on: GoOn,
    ) -> Answer<bool>;
    fn send_end(&self, upload: &str);
    fn make_folder(&self, folder: &str, name: &str) -> Answer<Entry>;
    fn shift(&self, id: &str, name: Option<&str>, folder: Option<&str>) -> Answer<Entry>;
    fn trash(&self, id: &str) -> Answer<()>;
}
