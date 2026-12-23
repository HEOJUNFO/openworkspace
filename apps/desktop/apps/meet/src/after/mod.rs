//! What a meeting leaves behind: its recordings, what was said, the minutes, who was there, and what was looked up.

pub mod attendance;
mod files;
pub mod held;
mod minutes;
mod passages;
mod points;
pub mod reader;
pub mod source;
pub mod sources;
mod transcript;

use crate::page::Go;
use gpui::{Context, EventEmitter, KeyDownEvent, SharedString, Task, Window};
use std::time::Duration;

/// A recording with its tracks. Its generated name depends on which capabilities the client uses, so only this line
/// knows it.
pub use ows_api::recording::Recording;

/// Does something in a while. Dropping what it answers calls it off, so that there is one look ahead at a time.
fn later<V: 'static>(
    seconds: u64,
    cx: &mut Context<V>,
    then: impl FnOnce(&mut V, &mut Context<V>) + 'static,
) -> Task<()> {
    cx.spawn(async move |this, cx| {
        cx.background_executor()
            .timer(Duration::from_secs(seconds))
            .await;
        let _ = this.update(cx, then);
    })
}

/// Escape goes back to where the person came from.
fn leave<V: EventEmitter<Go>>(
    _: &mut V,
    event: &KeyDownEvent,
    _: &mut Window,
    cx: &mut Context<V>,
) {
    if event.keystroke.key == "escape" {
        cx.stop_propagation();
        cx.emit(Go::Back);
    }
}

/// Whether a recording is still being made or put away.
fn being_made(recording: &Recording) -> bool {
    !matches!(recording.state.as_str(), "ready" | "partial" | "failed")
}

/// Whether the meeting was recorded for its notes, so that a transcript and minutes follow by themselves.
fn has_notes(recording: &Recording) -> bool {
    let mut marks = recording.marks.iter();
    marks.any(|mark| matches!(mark.kind.as_str(), "notes" | "privateNotes"))
}

/// A time within a recording, as a player shows it.
fn clock_of(ms: i64) -> SharedString {
    ows_ui::when::length(ms / 1000).into()
}
