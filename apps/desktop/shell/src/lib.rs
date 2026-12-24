//! The client once someone is signed in: the bar over the window, the apps on the left, what is open beside them,
//! search, notifications and settings. It knows the apps only as the list it is given.

mod account;
mod computer;
mod notices;
pub mod report;
mod search;
mod settings;
mod setup;
mod shell;
#[cfg(feature = "testing")]
pub mod testing;
pub mod updates;

pub use computer::keeps_running;
pub use setup::{Offered, Setup};
pub use shell::{Appearance, Begin, Ended, Shell};

/// The keys of the shell and its search.
pub fn keys(cx: &mut gpui::App) {
    shell::keys(cx);
    search::keys(cx);
}

/// Adds the shell's texts. Called once, before a window opens.
pub fn init() {
    ows_ui::texts::add(
        include_str!("../texts/en.json"),
        include_str!("../texts/zh-CN.json"),
    );
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_shells_texts() {
        ows_ui::texts::check(
            include_str!("../texts/en.json"),
            include_str!("../texts/zh-CN.json"),
            &[
                include_str!("account.rs"),
                include_str!("computer.rs"),
                include_str!("notices.rs"),
                include_str!("report.rs"),
                include_str!("search.rs"),
                include_str!("settings.rs"),
                include_str!("shell.rs"),
                include_str!("updates.rs"),
            ],
            &["shell."],
        );
    }
}
