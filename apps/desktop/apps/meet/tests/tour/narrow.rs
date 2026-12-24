//! The window as narrow as the client lets it be: what stands beside each other elsewhere comes one after another.

use super::{Style, moment, open, prepared, walks};
use gpui::px;
use ows_shell::testing::tour;

walks! {
    narrow: narrow_in_chinese, narrow_in_english;
}

fn narrow((look, language): Style) {
    let (Some(weekly), Some(ready)) = (prepared("weekly"), prepared("ready")) else {
        return;
    };
    let entries = vec![ows_meet::entry()];
    let Some(mut tour) = tour("meet-narrow", look, language, (860., 600.), entries) else {
        return;
    };
    tour.wait("place meetings");
    tour.wait("new-meeting");
    moment(&mut tour);
    tour.shot("home");
    open(&mut tour, &format!("join/{weekly}"));
    let detail = tour.wait("detail");
    assert!(detail.size.width > px(500.), "{detail:?}");
    assert!(!tour.sees("new-meeting"));
    moment(&mut tour);
    tour.shot("detail");
    tour.click("tab held");
    tour.wait("held");
    tour.click("held");
    let post = tour.wait("minutes-post");
    assert!(post.size.width > px(400.), "{post:?}");
    moment(&mut tour);
    tour.shot("held");
    tour.click("back");
    tour.wait("detail");
    tour.click("close-detail");
    tour.wait("new-meeting");
    // A wrong code is told beside nothing: the list has its place back.
    open(&mut tour, "not-a-code");
    tour.wait("trouble");
    moment(&mut tour);
    tour.shot("trouble");
    open(&mut tour, &format!("recording/{ready}"));
    let said = tour.wait("passage 0");
    let point = tour.wait("point 0");
    assert!(point.top() > said.bottom(), "the minutes stand under it");
    moment(&mut tour);
    tour.shot("recording");
}
