//! What the tours of the console share.

use gpui_component::WindowExt;
use ows_shell::testing::tour;
use ows_ui::{Language, Route, Words, tour::Tour};
use std::time::Duration;

/// The console, open in a window. None where no workspace is given to walk through.
#[allow(dead_code)] // `gallery` opens the console by itself.
pub fn console(name: &str, look: &str, language: Language) -> Option<Tour> {
    let entries = vec![ows_admin::entry()];
    let mut tour = tour(name, look, language, (1360., 860.), entries)?;
    tour.wait("card admin");
    tour.click("card admin");
    tour.wait("page home");
    // Away from the side, where what is under the pointer would look chosen in every picture.
    tour.hover("title");
    Some(tour)
}
/// What a walk writes is told apart by its language and by when it ran: each leaves what it made.
#[allow(dead_code)]
pub fn own(language: Language) -> String {
    let language = match language {
        Language::Chinese => "zh",
        _ => "en",
    };
    let since = std::time::SystemTime::UNIX_EPOCH.elapsed();
    format!(
        "{language}{}",
        since.map_or(0, |since| since.as_secs() % 100_000)
    )
}
/// What the walks do again and again.
#[allow(dead_code)]
pub trait Walk {
    /// Opens a place of the console by its address, as a link does, and waits for something on it.
    fn go(&mut self, path: &str, there: &str);
    /// Looks for something on the page, further down where it is not at the top: what is not on the screen is not drawn.
    fn reach(&mut self, name: &str) -> bool;
    /// Clicks, waits for what that brings, and takes a picture.
    fn step(&mut self, click: &str, there: &str, picture: &str);
    /// Agrees to a dialog, and waits until it is gone and the page has caught up.
    fn agree(&mut self);
    /// Writes over what a field holds.
    fn fill(&mut self, field: &str, text: &str);
    /// Chooses from a list by the value, or from a menu by the id of the choice's text.
    fn choose(&mut self, field: &str, choice: &str);
    /// A picture once what is under way has come in.
    fn later(&mut self, picture: &str);
    /// The same, and then what said that it is done is taken away, for it lies over the page.
    fn settle(&mut self, picture: &str);
}
impl Walk for Tour {
    fn go(&mut self, path: &str, there: &str) {
        let route = Route::parse(&format!("#/admin{path}"), "").expect("an address");
        self.update(|window, cx| ows_ui::open(route, window, cx));
        self.wait(there);
    }
    fn reach(&mut self, name: &str) -> bool {
        for _ in 0..6 {
            for _ in 0..20 {
                if self.sees(name) {
                    return true;
                }
                self.pass(Duration::from_millis(100));
            }
            if self.sees("parts") {
                self.scroll("parts", 450.);
            }
        }
        self.sees(name)
    }
    fn step(&mut self, click: &str, there: &str, picture: &str) {
        self.click(click);
        self.wait(there);
        self.shot(picture);
    }
    fn agree(&mut self) {
        self.click("confirm");
        self.wait_gone("confirm");
        self.pass(Duration::from_millis(500));
        // What says that it is done lies over the page for a while.
        self.update(|window, cx| window.clear_notifications(cx));
    }
    fn fill(&mut self, field: &str, text: &str) {
        self.click(field);
        self.keys("secondary-a");
        self.write(text);
    }
    fn choose(&mut self, field: &str, choice: &str) {
        let search = format!("search {field}");
        if self.sees(&search) {
            self.click(&search);
            self.write(choice);
        }
        let listed = format!("{field} {choice}");
        if self.sees(&listed) {
            return self.click(&listed);
        }
        let choice = self.update(|_, cx| cx.text(choice));
        self.click(field);
        self.click(&format!("choose {choice}"));
    }
    fn later(&mut self, picture: &str) {
        self.pass(Duration::from_millis(600));
        self.shot(picture);
    }
    fn settle(&mut self, picture: &str) {
        self.later(picture);
        self.update(|window, cx| window.clear_notifications(cx));
        self.pass(Duration::from_millis(100));
    }
}
#[allow(dead_code)]
pub const LIGHT: (&str, Language) = ("slack:light", Language::Chinese);
#[allow(dead_code)]
pub const DARK: (&str, Language) = ("slack.emerald:dark", Language::English);
/// Writes the two tests of a walk: light in Chinese, and dark in English.
#[macro_export]
macro_rules! walks {
    ($name:ident, $walk:ident) => {
        mod $name {
            #[test]
            #[ignore = "needs a workspace that runs"]
            fn light_in_chinese() {
                super::$walk($crate::support::LIGHT);
            }
            #[test]
            #[ignore = "needs a workspace that runs"]
            fn dark_in_english() {
                super::$walk($crate::support::DARK);
            }
        }
    };
}
