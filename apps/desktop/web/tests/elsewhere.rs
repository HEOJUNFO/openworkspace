//! A page and a letter in the web view of Windows or Linux, in a real window: `OWS_WEB_TRIAL=1 cargo test -p ows-web
//! --features testing --test elsewhere`. It brings its own small workspace, and ends by itself within a minute. A Mac
//! has `pages.rs`.

#[cfg(not(target_os = "macos"))]
#[path = "elsewhere/trial.rs"]
mod trial;

fn main() {
    #[cfg(not(target_os = "macos"))]
    trial::main();
}
