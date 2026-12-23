//! The way into a call. Everything in this app that starts, joins or answers one comes through `join`.

use crate::call::At;
use gpui::{App, Window};
use ows_ui::open;

/// Goes into the lobby of a meeting, or into a call. It takes the way another app or a link takes, so that all of them
/// end in the same place: the address leads to the app's page, and that to `call::go`.
pub fn join(at: &At, window: &mut Window, cx: &mut App) {
    open(at.route(), window, cx);
}
