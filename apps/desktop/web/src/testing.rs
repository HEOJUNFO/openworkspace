//! For the tests with real pages: what stands in for the person's browser and for the dialog that saves a file, and on a
//! Mac a window that is walked through without anyone seeing it.

#[cfg(target_os = "macos")]
pub use crate::native::stage::{OnPage, Stage, Stages, choose, play, print_into};

use crate::{WebPage, WebText};
use futures_channel::oneshot;
use std::{cell::RefCell, path::PathBuf};

thread_local! {
    static SAVES: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
    static BROWSED: RefCell<Vec<String>> = const { RefCell::new(vec![]) };
}

pub(crate) fn save_to(name: &str) -> Option<PathBuf> {
    SAVES.with_borrow(|folder| folder.as_ref().map(|folder| folder.join(name)))
}
/// The folder that files are saved in without asking.
pub fn save_in(folder: impl Into<PathBuf>) {
    SAVES.set(Some(folder.into()));
}

pub(crate) fn note_browsed(address: String) {
    BROWSED.with_borrow_mut(|browsed| browsed.push(address));
}
/// What would have opened in the person's browser since this was last asked.
pub fn browsed() -> Vec<String> {
    BROWSED.take()
}

/// What a script of the client's answers in a page.
pub fn ask_page(page: &WebPage, script: &str) -> Option<oneshot::Receiver<Option<String>>> {
    page.run(script)
}
/// The same in given text.
pub fn ask_text(text: &WebText, script: &str) -> Option<oneshot::Receiver<Option<String>>> {
    text.run(script)
}
