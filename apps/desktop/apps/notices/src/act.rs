//! What a person does with an attention item, wherever it stands: in the list, in its details or on the card.

use crate::words::sentence;
use gpui::{App, SharedString, Window};
use ows_api::{
    Capability,
    copilot::{PendingchangeUndo, PendingchangeUndoInput},
    notifications::{
        AttentionRestore, AttentionRestoreInput,
        attention_list::{Action, Item},
    },
    todos::{ItemReopen, ItemReopenInput},
};
use ows_client::api::Answer;
use ows_ui::{
    Words, Workspace,
    parts::{toast, toast_problem, toast_with},
    work,
};

/// Calls the workspace from where there is no view to answer to: a message at the foot outlives what it speaks of.
fn send<C: Capability>(
    input: C::Input,
    then: impl FnOnce(Answer<C::Output>, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) {
    let api = Workspace::of(cx).api.clone();
    let answer = work::aside(move || api.call::<C>(&input));
    window
        .spawn(cx, async move |cx| {
            if let Ok(answer) = answer.await {
                let _ = cx.update(|window, cx| then(answer, window, cx));
            }
        })
        .detach();
}
fn undo<C: Capability>(
    text: SharedString,
    input: impl Fn() -> C::Input + 'static,
    window: &mut Window,
    cx: &mut App,
) {
    let take_back = move |window: &mut Window, cx: &mut App| {
        let heard = |answer: Answer<C::Output>, window: &mut Window, cx: &mut App| {
            if let Err(error) = answer {
                toast_problem(&error, window, cx);
            }
        };
        send::<C>(input(), heard, window, cx);
    };
    toast_with(
        text,
        cx.text("notices.attention.undo"),
        take_back,
        window,
        cx,
    );
}

/// Says that an action was done, and offers to take it back where that can be: a to-do is opened again, and a change
/// an agent made is undone.
pub fn done(item: &Item, action: &Action, window: &mut Window, cx: &mut App) {
    let label = sentence(cx.language(), &action.label);
    let text = cx.text_with(
        "notices.attention.actionDone",
        &[("action", label.as_ref().into())],
    );
    let input = action.input.clone().unwrap_or_default();
    let of = |name: &str| input[name].as_str().map(str::to_owned);
    match action.capability.as_str() {
        "todos.item.complete" if item.can_undo && of("item").is_some() => {
            let todo = of("item").unwrap_or_default();
            let input = move || ItemReopenInput { item: todo.clone() };
            undo::<ItemReopen>(text, input, window, cx);
        }
        "copilot.pendingchange.confirm" if item.can_undo && of("id").is_some() => {
            let change = of("id").unwrap_or_default();
            let input = move || PendingchangeUndoInput {
                id: change.clone(),
                kind: Some("pending_change".into()),
            };
            undo::<PendingchangeUndo>(text, input, window, cx);
        }
        _ => toast(text, window, cx),
    }
}

/// Says that an item was dismissed, and offers to bring it back.
pub fn dismissed(id: String, window: &mut Window, cx: &mut App) {
    let input = move || AttentionRestoreInput { id: id.clone() };
    undo::<AttentionRestore>(cx.text("notices.dismissed"), input, window, cx);
}

/// When "later" ends: a quarter of an hour, an hour, or a day from now.
pub const LATER: [(&str, &str, i64); 3] = [
    (
        "later 15",
        "notices.attention.snooze15m",
        crate::pacing::SHORT,
    ),
    ("later 60", "notices.attention.snooze1h", 60 * 60_000),
    (
        "later tomorrow",
        "notices.attention.snoozeTomorrow",
        24 * 60 * 60_000,
    ),
];
