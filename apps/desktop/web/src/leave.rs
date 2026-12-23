//! Leaving a page that has changes: it saves on its own once nobody looks at it, so the client waits for that, and asks
//! only when it does not get there.

use crate::WebPage;
use futures_channel::oneshot;
use gpui::{App, AsyncWindowContext, Context, Global, Task, WeakEntity, Window};
use ows_ui::{Words, parts};
use std::{
    rc::Rc,
    time::{Duration, Instant},
};

/// How long the page has for saving before the person is asked.
const PATIENCE: Duration = Duration::from_secs(8);
const ROUND: Duration = Duration::from_millis(100);

/// Asks the page as a browser does before it closes one: whoever has something to lose objects. Right after a key an
/// editor does not know yet that it has, and it has to stay in sight until it does.
const UNSAVED: &str = r#"(() => {
  if (performance.now() - globalThis.openWorkspaceTouched < HOLDS) return "typing";
  const leaving = new Event("beforeunload", { cancelable: true });
  window.dispatchEvent(leaving);
  return leaving.defaultPrevented ? "unsaved" : "saved";
})()"#;

/// The pages that are open, for the window that closes and the client that quits.
#[derive(Default)]
pub(crate) struct Opened(Vec<WeakEntity<WebPage>>);
impl Global for Opened {}

impl Opened {
    pub fn add(page: WeakEntity<WebPage>, cx: &mut App) {
        let pages = &mut cx.default_global::<Self>().0;
        pages.retain(|page| page.upgrade().is_some());
        pages.push(page);
    }
    fn all(cx: &App) -> Vec<WeakEntity<WebPage>> {
        cx.try_global::<Self>()
            .map(|pages| pages.0.clone())
            .unwrap_or_default()
    }
}

impl WebPage {
    /// Whether the page may be closed or left: at once when nothing is unsaved, and otherwise when it has saved, or
    /// the person gives the changes up.
    pub fn leave(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Task<bool> {
        if !self.may_have_changes() {
            return Task::ready(true);
        }
        cx.spawn_in(window, async move |page, cx| {
            let saved = saves(&page, cx).await;
            let may = saved || gives_up(cx).await;
            let _ = page.update(cx, |page, cx| page.set_leaving(false, cx));
            may
        })
    }
}

/// Waits until the page has saved. False when it takes too long.
async fn saves(page: &WeakEntity<WebPage>, cx: &mut AsyncWindowContext) -> bool {
    let started = Instant::now();
    loop {
        let Ok(asked) = page.update(cx, |page, _| {
            page.run(&UNSAVED.replace("HOLDS", &page.holds().as_millis().to_string()))
        }) else {
            return true;
        };
        // A page that does not answer has nothing to lose, or nothing that waiting would save.
        let answer = match asked {
            Some(answer) => answer.await.ok().flatten(),
            None => None,
        };
        match answer.as_deref() {
            Some("typing") => {}
            Some("unsaved") if started.elapsed() > PATIENCE => return false,
            // Out of sight, the page saves at once instead of waiting for a pause in the typing.
            Some("unsaved") => {
                let _ = page.update(cx, |page, cx| page.set_leaving(true, cx));
            }
            _ => return true,
        }
        cx.background_executor().timer(ROUND).await;
    }
}

async fn gives_up(cx: &mut AsyncWindowContext) -> bool {
    let (send, answer) = oneshot::channel();
    let send = Rc::new(std::cell::RefCell::new(Some(send)));
    let asked = cx.update(|window, cx| {
        parts::confirm(
            cx.text("web.leave.title"),
            cx.text("web.leave.lead"),
            cx.text("web.leave.action"),
            true,
            move |_, _| {
                if let Some(send) = send.take() {
                    let _ = send.send(());
                }
            },
            window,
            cx,
        );
    });
    // Closing the dialog drops the way to say yes.
    asked.is_ok() && answer.await.is_ok()
}

/// Whether every open page may be left. The first that may not ends it.
pub fn leave_all(window: &mut Window, cx: &mut App) -> Task<bool> {
    let pages = Opened::all(cx);
    window.spawn(cx, async move |cx| {
        for page in pages {
            let Ok(leaves) = page.update_in(cx, |page, window, cx| page.leave(window, cx)) else {
                continue;
            };
            if !leaves.await {
                return false;
            }
        }
        true
    })
}

/// For `Window::on_window_should_close`, which wants its answer at once: true when nothing is open that could have
/// changes. Otherwise the pages are asked, and `then` closes the window, or quits, when they agree.
pub fn may_close(
    window: &mut Window,
    cx: &mut App,
    then: impl FnOnce(&mut Window, &mut App) + 'static,
) -> bool {
    let waits = Opened::all(cx).iter().any(|page| {
        page.upgrade()
            .is_some_and(|page| page.read(cx).may_have_changes())
    });
    if !waits {
        return true;
    }
    let leaves = leave_all(window, cx);
    window
        .spawn(cx, async move |cx| {
            if leaves.await {
                let _ = cx.update(then);
            }
        })
        .detach();
    false
}
