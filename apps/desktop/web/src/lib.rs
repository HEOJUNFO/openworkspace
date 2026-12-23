//! What is made of web content, in the client: a place of the workspace's own page for the editors, Sites and forms
//! ([`WebPage`]), and given text with a layout of its own ([`WebText`]). Both are the system's web view, locked: it
//! goes nowhere but where it is told, and the page cannot reach the client (decision 0138, items 3 and 7).
//!
//! macOS is in `mac/`, and Windows and Linux are in `other.rs`. Nothing outside them knows which system it is.

mod bar;
mod frames;
mod leave;
mod lock;
#[cfg(target_os = "macos")]
#[path = "mac/mod.rs"]
mod native;
#[cfg(not(target_os = "macos"))]
#[path = "other.rs"]
mod native;
mod page;
#[cfg(feature = "testing")]
pub mod testing;
mod text;
mod told;

pub use frames::origins_of_site;
pub use leave::{leave_all, may_close};
pub use page::{Happened, WebPage, Zoom};
pub use text::{Pictures, WebText};

use gpui::{App, Global};
use ows_ui::Workspace;

struct Ready;
impl Global for Ready {}

/// What the first view needs of the client: the texts, the keys, and an end to the session's cookie when the person
/// leaves the workspace.
fn get_ready(cx: &mut App) {
    if cx.has_global::<Ready>() {
        return;
    }
    cx.set_global(Ready);
    ows_ui::texts::add(
        include_str!("../texts/en.json"),
        include_str!("../texts/zh-CN.json"),
    );
    page::keys(cx);
    native::keys(cx);
    cx.observe_global::<Workspace>(|cx| {
        if Workspace::try_of(cx).is_none() {
            native::Native::forget();
        }
    })
    .detach();
}

#[cfg(test)]
mod tests {
    #[test]
    fn both_languages_have_every_text() {
        ows_ui::texts::check(
            include_str!("../texts/en.json"),
            include_str!("../texts/zh-CN.json"),
            &[
                include_str!("bar.rs"),
                include_str!("leave.rs"),
                include_str!("page.rs"),
                include_str!("text.rs"),
            ],
            &["web."],
        );
    }
}
