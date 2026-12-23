//! The sync folder: files of Drive as ordinary files on this computer, kept the same on both sides.
//!
//! `decide.rs` holds the rules, pure and with a table of every combination. `tree.rs` looks at the synced folder,
//! `view.rs` at Drive, `known.rs` keeps what both last agreed on; `plan.rs` makes acts of the three. `act.rs`
//! and `moves.rs` carry them out, `carry.rs` moves the bytes, `settle.rs` puts them in place and `mend.rs` clears up
//! after a break. `folder.rs` is the synced folder itself.
//! `engine.rs` holds it together without a thread or a clock of its own; `run.rs` gives it both, and `watch.rs` ears.
//!
//! What touches the computer's files is behind `files::Files`, and what asks Drive behind `remote::Remote`.

mod act;
pub mod carry;
pub mod decide;
pub mod disk;
pub mod drive;
pub mod engine;
pub mod files;
pub mod folder;
pub mod known;
pub mod link;
mod mend;
mod moves;
pub mod names;
pub mod plan;
pub mod remote;
pub mod report;
pub mod run;
mod settle;
#[cfg(feature = "testing")]
pub mod testing;
pub mod tree;
pub mod view;
mod watch;
