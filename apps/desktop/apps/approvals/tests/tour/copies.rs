//! A template made out of another one, with the steps of its route and the file its results go to; and the templates a
//! person keeps at the top. The walk needs a Base named "Approval results".

use crate::common::*;

#[test]
#[ignore = "needs a workspace that runs"]
fn copies_a_template() {
    for (look, language) in LOOKS {
        let Some(mut tour) = begin("approvals-copies", look, language) else {
            return;
        };
        tour.click("templates");
        tour.wait("templates-page");
        settle(&mut tour);
        settle(&mut tour);
        press(&mut tour, "templates-page", "copy Time with a customer");
        tour.wait("design");
        settle(&mut tour);
        tour.shot("copy");
        let name = of_now("Tour copy");
        press(&mut tour, "design", "at /name");
        tour.keys("cmd-a");
        tour.write(&name);
        if tour.sees("setup") {
            tour.click("setup");
            settle(&mut tour);
        }
        press(&mut tour, "design", "copy Lead");
        settle(&mut tour);
        reach(&mut tour, "design", "remove Lead");
        settle(&mut tour);
        tour.shot("twins");
        tour.click("remove Lead");
        settle(&mut tour);
        press(&mut tour, "design", "report-file");
        opens(&mut tour, "find-file");
        tour.click("find-file");
        tour.write("Approval results");
        tour.wait("file Approval results");
        settle(&mut tour);
        tour.click("file Approval results");
        tour.click("confirm");
        tour.wait("no-report-file");
        settle(&mut tour);
        tour.click("save-draft");
        settle(&mut tour);
        tour.wait_gone("discard-design");
        press(&mut tour, "design", "sync-report");
        settle(&mut tour);
        settle(&mut tour);
        tour.shot("results");
        press(&mut tour, "design", "no-report-file");
        settle(&mut tour);
        tour.click("save-draft");
        settle(&mut tour);
        tour.wait_gone("discard-design");
        tour.click("leave-design");
        press(&mut tour, "templates-page", &format!("archive {name}"));
        agree(&mut tour);
        settle(&mut tour);
        tour.shot("archived");
    }
}

#[test]
#[ignore = "needs a workspace that runs"]
fn keeps_templates_at_the_top() {
    for (look, language) in LOOKS {
        let Some(mut tour) = begin("approvals-stars", look, language) else {
            return;
        };
        tour.click("new-request");
        tour.wait("template Event request");
        settle(&mut tour);
        tour.click("star Event request");
        settle(&mut tour);
        tour.shot("star");
        tour.click("star Event request");
        settle(&mut tour);
        tour.shot("without");
        // Choosing several is left again without deciding anything.
        tour.click("awaiting_me");
        tour.wait("choose-several");
        tour.click("choose-several");
        settle(&mut tour);
        tour.click("stop-choosing");
        settle(&mut tour);
        tour.shot("stopped");
    }
}
