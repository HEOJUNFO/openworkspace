//! The sync folder: files of Drive as ordinary files on this computer, kept the same on both sides.
//!
//! What touches the computer's files is behind `files::Files`, and what asks Drive behind `remote::Remote`.

pub mod decide;
pub mod disk;
pub mod drive;
pub mod files;
pub mod known;
pub mod link;
pub mod names;
pub mod remote;
