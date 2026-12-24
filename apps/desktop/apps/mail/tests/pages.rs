//! What the system's web view draws of a mail, in real windows that nobody sees:
//! `OWS_TOUR=… OWS_TOUR_COOKIE=… cargo test -p ows-mail --test pages`. Without them it does nothing.

/// Only a Mac's window can be walked through without the screen, the keyboard or the focus of whoever is there.
#[cfg(target_os = "macos")]
#[path = "pages/walk.rs"]
mod walk;

fn main() {
    #[cfg(target_os = "macos")]
    walk::main();
}
