//! What the engine tells the person: how things stand, what did not go and what can be done about it, and what it
//! asks. No text for people is here; the interface says it in their language.

use crate::{remote::Id, tree::Inner};

/// Why an entry is not the same on both sides.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Why {
    // It is in Drive alone, and that is how it is.
    /// It opens only in a browser that was approved for it.
    Protected,
    /// Its settings let the person read it and take no copy.
    NoCopies,
    /// Its name in Drive is one that this computer uses for temporary files.
    TemporaryName,
    /// Nobody has put any bytes into it yet.
    NotThereYet,

    // It is on this computer alone.
    /// It is in the synced folder and in none of the folders that are kept in step.
    OutsidePlaces,
    /// The person may not put anything into that folder of Drive.
    NoRightToAdd,
    /// A symbolic link, a device, a folder of another disk.
    NoFile,
    /// A copy of the link to a document. The document itself is copied in Drive.
    CopyOfLink,
    /// A program gave a synced file the name of a temporary one, and it is still called so.
    Renamed,
    /// Its name is no text that could be a name in Drive.
    NoName,
    /// It is larger than the workspace takes, which is this many bytes.
    TooLarge(Option<u64>),
    /// The folder of Drive it is in is gone, or no longer shared.
    PlaceGone,
    /// It was changed here and became protected in Drive.
    ChangedAndProtected,

    // It waits, and goes on by itself.
    /// The entry in Drive is locked, as while it waits for approval.
    Locked,
    /// Another program has it open.
    InUse,
    /// Drive has no room for it.
    StorageFull,
    /// This computer has no room for it.
    DiskFull,
    /// The system does not let the client read or write it.
    Denied,
    /// Its path is longer than the system takes.
    TooLong,
    /// The workspace refused it, in its own words.
    Refused(String),
    /// The system refused it, in its own words.
    System(String),
}

/// What a person does about it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Weight {
    /// Work is on this computer alone, or something does not go on without the person.
    Attention,
    /// It is tried again by itself.
    Waiting,
    /// It is so on purpose.
    Told,
}

impl Why {
    pub fn weight(&self) -> Weight {
        match self {
            Self::Protected
            | Self::NoCopies
            | Self::TemporaryName
            | Self::NotThereYet
            | Self::NoFile
            | Self::CopyOfLink => Weight::Told,
            Self::Locked | Self::InUse | Self::Renamed => Weight::Waiting,
            _ => Weight::Attention,
        }
    }

    /// Whether there is a file of it on this computer.
    pub fn is_here(&self) -> bool {
        !matches!(
            self,
            Self::Protected
                | Self::NoCopies
                | Self::TemporaryName
                | Self::NotThereYet
                | Self::DiskFull
                | Self::TooLong
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trouble {
    /// Its path in the synced folder, or where it would be.
    pub path: Inner,
    /// Its id in Drive, where it has one.
    pub id: Option<Id>,
    pub why: Why,
}

/// What the engine does not do without an answer. Nothing else moves until then.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Question {
    /// Many files are gone from this computer. `Go` moves them to Drive's trash, `Back` brings them here again.
    ManyGoneHere { files: usize, some: Vec<Inner> },
    /// Many files are gone from Drive. `Go` moves them to this computer's trash, `Back` keeps them as new files.
    ManyGoneThere { files: usize, some: Vec<Inner> },
    /// A folder that is kept here was removed from the synced folder. `Go` stops keeping it, `Back` brings it here.
    PlaceGoneHere { id: Id, name: String },
    /// The synced folder is not there: it was removed or renamed, or its disk is not connected. `Back` makes it anew.
    /// There is no `Go`: the person connects the disk, says where it is, or stops syncing.
    FolderGone,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    Go,
    Back,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum State {
    /// Looking at both sides for the first time since the start.
    #[default]
    Looking,
    Working,
    /// Both sides are the same, but for the troubles.
    Even,
    Paused,
    Offline,
    /// The session ended. What is not in Drive yet waits on this computer.
    SignedOut,
    Asking(Question),
    /// The client's own store cannot be written, which stops everything.
    Stuck(String),
    /// The engine met a fault of its own and does nothing until the person says to try again.
    Broken,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Moving {
    pub name: String,
    pub up: bool,
    pub done: u64,
    pub size: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Status {
    pub state: State,
    /// Files on their way now.
    pub moving: Vec<Moving>,
    /// How many files still have to go one way or the other, those on their way included.
    pub waiting: usize,
    /// How many files both sides agree on.
    pub files: usize,
    pub troubles: Vec<Trouble>,
}
