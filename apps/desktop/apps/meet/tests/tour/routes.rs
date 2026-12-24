//! Every address of the page's app leads somewhere here.

use super::{Style, begin, moment, open, prepared, walks};

walks! {
    routes: routes_in_chinese, routes_in_english;
}

fn routes(style: Style) {
    let ids = ["weeklyCode", "call", "transcript", "summary", "running"].map(prepared);
    let [
        Some(code),
        Some(call),
        Some(transcript),
        Some(summary),
        Some(running),
    ] = ids
    else {
        return;
    };
    let Some(mut tour) = begin(style) else {
        return;
    };
    open(&mut tour, "calls");
    tour.wait("people");
    open(&mut tour, &code);
    tour.wait("lobby");
    moment(&mut tour);
    tour.shot("lobby-link");
    // The lobby is left to where the person came from.
    tour.click("back");
    tour.wait("people");
    open(&mut tour, &format!("m/{code}"));
    tour.wait("lobby");
    open(&mut tour, &format!("join/{running}"));
    moment(&mut tour);
    tour.wait("detail");
    tour.shot("running");
    // That call is over.
    open(&mut tour, &format!("call/{call}?answer=1"));
    tour.wait("over meet.ended.failed");
    tour.shot("call-over");
    open(&mut tour, &format!("minutes/{summary}/2"));
    tour.wait("point 2");
    tour.shot("minutes-link");
    open(&mut tour, &format!("minutes/{summary}/0/999"));
    tour.wait("gone");
    tour.shot("minutes-gone");
    open(&mut tour, "minutes/restricted");
    tour.wait("gone");
    open(
        &mut tour,
        &format!("transcript/{transcript}/3?segment=mic-1%3A1"),
    );
    tour.wait("passage 1");
    tour.shot("transcript-link");
    open(
        &mut tour,
        &format!("transcript/{transcript}/77?segment=none"),
    );
    tour.wait("gone");
    open(&mut tour, "join/00000000-0000-0000-0000-000000000000");
    tour.wait("gone");
    tour.shot("no-such-meeting");
    open(&mut tour, "abc-defg-hij");
    tour.wait("trouble");
    tour.shot("no-such-code");
    open(&mut tour, "not-a-code");
    tour.wait("trouble");
    tour.shot("no-such-place");
}
