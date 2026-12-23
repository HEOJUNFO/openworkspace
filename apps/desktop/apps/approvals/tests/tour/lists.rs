//! The lists, and a request that waits.

use crate::common::*;

#[test]
#[ignore = "needs a workspace that runs"]
fn lists() {
    for (look, language) in LOOKS {
        let Some(mut tour) = begin("approvals-lists", look, language) else {
            return;
        };
        settle(&mut tour);
        tour.shot("waiting");
        for view in ["sent", "decided_by_me", "copied_to_me", "all", "records"] {
            tour.click(view);
            settle(&mut tour);
            tour.shot(view);
        }
        tour.click("awaiting_me");
        settle(&mut tour);
        press(&mut tour, "requests", "request Visit Initech");
        tour.wait("approve");
        settle(&mut tour);
        tour.shot("request");
    }
}
