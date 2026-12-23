//! The client once someone is signed in: the bar over the window, the apps on the left, what is open beside them,
//! search, notifications and settings. It knows the apps only as the list it is given.

mod notices;
mod search;
mod settings;
mod shell;
#[cfg(feature = "testing")]
pub mod testing;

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
                include_str!("notices.rs"),
                include_str!("search.rs"),
                include_str!("settings.rs"),
                include_str!("shell.rs"),
            ],
            &["shell."],
        );
    }
}
