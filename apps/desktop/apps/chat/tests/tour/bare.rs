//! A workspace without a message server: Chat says so, and still shows what the other apps tell.

use crate::{open, tours};
use ows_ui::Language;

tours!(bare);

fn bare(look: &str, language: Language, _: &str) {
    if std::env::var("OWS_TOUR_BARE").is_err() {
        return;
    }
    let mut tour = open("chat-bare", look, language).unwrap();
    tour.wait("not-set-up");
    tour.wait("feed tasks");
    tour.shot("empty");
    tour.click("feed tasks");
    tour.wait("feed-all");
    tour.shot("feed");
}
