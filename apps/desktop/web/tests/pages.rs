//! Real documents of a running workspace in real windows, which nobody sees and which take no focus:
//! `OWS_TOUR=… OWS_TOUR_COOKIE=… cargo test -p ows-web --features testing --test pages`. Without them it does nothing.
//! A word after `--` names the one part to run.

/// Only a Mac's window can be walked through without the screen, the keyboard or the focus of whoever is there.
#[cfg(target_os = "macos")]
#[path = "pages/walk.rs"]
mod walk;

fn main() {
    #[cfg(target_os = "macos")]
    walk::main();
}
