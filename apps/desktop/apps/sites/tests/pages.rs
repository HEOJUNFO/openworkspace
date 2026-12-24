//! What the page draws of a site, in real windows that nobody sees:
//! `OWS_TOUR=… OWS_TOUR_COOKIE=… cargo test -p ows-sites --test pages`. Without them it does nothing. A word after `--`
//! names the one part to run: `company` changes who the organization's home belongs to, and is only for a workspace of
//! one's own, so it runs when it is named.

/// Only a Mac's window can be walked through without the screen, the keyboard or the focus of whoever is there.
#[cfg(target_os = "macos")]
#[path = "pages/walk.rs"]
mod walk;

fn main() {
    #[cfg(target_os = "macos")]
    walk::main();
}
