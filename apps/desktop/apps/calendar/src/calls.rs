//! Several calls in a row, with the window for what comes of them.

use gpui::{Context, Window};
use ows_client::Api;
use ows_ui::{Workspace, work::aside};

pub(crate) fn work_in<V: 'static, T: Send + 'static>(
    cx: &mut Context<V>,
    window: &Window,
    work: impl FnOnce(&Api) -> T + Send + 'static,
    then: impl FnOnce(&mut V, T, &mut Window, &mut Context<V>) + 'static,
) {
    let api = Workspace::of(cx).api.clone();
    let answer = aside(move || work(&api));
    cx.spawn_in(window, async move |view, cx| {
        if let Ok(answer) = answer.await {
            let _ = view.update_in(cx, |view, window, cx| {
                then(view, answer, window, cx);
                cx.notify();
            });
        }
    })
    .detach();
}
