//! What the tours of the console share.

use ows_shell::testing::tour;
use ows_ui::{Language, Route, tour::Tour};

/// The console, open in a window. None where no workspace is given to walk through.
pub fn console(name: &str, look: &str, language: Language) -> Option<Tour> {
    let entries = vec![ows_admin::entry()];
    let mut tour = tour(name, look, language, (1360., 860.), entries)?;
    tour.wait("card admin");
    tour.click("card admin");
    tour.wait("page home");
    Some(tour)
}
/// Opens a place of the console by its address, as a link does, and waits for something on it.
#[allow(dead_code)]
pub fn go(tour: &mut Tour, path: &str, there: &str) {
    let route = Route::parse(&format!("#/admin{path}"), "").expect("an address");
    tour.update(|window, cx| ows_ui::open(route, window, cx));
    tour.wait(there);
}
#[allow(dead_code)]
pub const LIGHT: (&str, Language) = ("slack:light", Language::Chinese);
#[allow(dead_code)]
pub const DARK: (&str, Language) = ("slack.emerald:dark", Language::English);
