//! The shell around an app, for the app's own tour: the bar, the rail and the app, against a workspace that runs.

use crate::{Appearance, Begin, Shell};
use gpui::{App, AppContext, Entity, Window};
use ows_client::{Address, Api, Client, Store};
use ows_ui::{Entry, Language, tour::Tour};

/// Tours the workspace of `OWS_TOUR` with the apps of `entries`, as whoever `OWS_TOUR_COOKIE` signs in.
pub fn tour(
    name: &str,
    look: &str,
    language: Language,
    size: (f32, f32),
    entries: Vec<Entry>,
) -> Option<Tour> {
    let (address, cookie) = Tour::at()?;
    Some(tour_at(
        &address, &cookie, name, look, language, size, entries,
    ))
}

/// The same at another address, such as a line to the workspace that the test cuts.
pub fn tour_at(
    address: &str,
    cookie: &str,
    name: &str,
    look: &str,
    language: Language,
    size: (f32, f32),
    entries: Vec<Entry>,
) -> Tour {
    let shell = shell_at(address, cookie, look, language, entries);
    Tour::open(name, look, language, size, shell)
}

/// What makes the shell for a tour, for one that brings its own window.
pub fn shell(
    look: &str,
    language: Language,
    entries: Vec<Entry>,
) -> Option<impl FnOnce(&mut Window, &mut App) -> Entity<Shell> + use<>> {
    let (address, cookie) = Tour::at()?;
    Some(shell_at(&address, &cookie, look, language, entries))
}

fn shell_at(
    address: &str,
    cookie: &str,
    look: &str,
    language: Language,
    entries: Vec<Entry>,
) -> impl FnOnce(&mut Window, &mut App) -> Entity<Shell> + use<> {
    crate::init();
    let address = Address::parse(address)
        .expect("the workspace has an address")
        .unencrypted();
    let api = Api::with_cookie(&Client::default(), address, cookie, language.tag());
    let store = Store::in_memory();
    let (palette, mode) = look.split_once(':').expect("a palette and a mode");
    let kept = Appearance {
        palette: palette.to_owned(),
        dark: Some(mode == "dark"),
    };
    kept.keep(&store);
    let mut begin = Begin::read(&api, &store).expect("the workspace answers");
    // The tour says which language it is in, whatever the person chose.
    begin.forget_language();
    move |window: &mut Window, cx: &mut App| {
        crate::keys(cx);
        cx.new(|cx| Shell::new(api, store, begin, entries, window, cx))
    }
}
