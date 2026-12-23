//! Cut, Copy, Paste and the like. On a Mac they are an application's Edit menu's, and a page gets none of them from the
//! keyboard alone.

use super::Native;
use gpui::{App, InteractiveElement, IntoElement, KeyBinding, ParentElement, Styled, actions, div};
use objc2::{runtime::Sel, sel};

actions!(web, [Cut, Copy, Paste, SelectAll, Undo, Redo]);
const CONTEXT: &str = "WebView";

pub(crate) fn keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("cmd-x", Cut, Some(CONTEXT)),
        KeyBinding::new("cmd-c", Copy, Some(CONTEXT)),
        KeyBinding::new("cmd-v", Paste, Some(CONTEXT)),
        KeyBinding::new("cmd-a", SelectAll, Some(CONTEXT)),
        KeyBinding::new("cmd-z", Undo, Some(CONTEXT)),
        KeyBinding::new("cmd-shift-z", Redo, Some(CONTEXT)),
    ]);
}

/// The view, with the keys of an Edit menu.
pub(super) fn editable(native: &Native) -> impl IntoElement {
    let ask = |action: Sel| {
        let view = native.view.clone();
        // SAFETY: Each is an action of AppKit's responders, which take the one who asks, or nobody.
        move || {
            unsafe { view.tryToPerform_with(action, None) };
        }
    };
    let [cut, copy, paste] = [ask(sel!(cut:)), ask(sel!(copy:)), ask(sel!(paste:))];
    let [all, undo, redo] = [ask(sel!(selectAll:)), ask(sel!(undo:)), ask(sel!(redo:))];
    div()
        .size_full()
        .key_context(CONTEXT)
        .on_action(move |_: &Cut, _, _| cut())
        .on_action(move |_: &Copy, _, _| copy())
        .on_action(move |_: &Paste, _, _| paste())
        .on_action(move |_: &SelectAll, _, _| all())
        .on_action(move |_: &Undo, _, _| undo())
        .on_action(move |_: &Redo, _, _| redo())
        .child(native.element.clone())
}
