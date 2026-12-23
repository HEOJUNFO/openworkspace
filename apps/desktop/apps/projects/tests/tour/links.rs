//! What is linked to a project: people, chats, files, approvals, and what is made of them.

use crate::common::*;

#[test]
#[ignore = "needs a workspace that runs"]
fn brings_people_and_files() {
    for (look, language) in LOOKS {
        let Some(mut tour) = begin("projects-links", look, language) else {
            return;
        };
        tour.wait("begin-project");
        fresh(&mut tour, "Tour links");
        section(&mut tour, "people");
        tour.click("add-person");
        opens(&mut tour, "find-person");
        tour.click("find-person");
        tour.write("grace");
        tour.wait("found Grace Hopper");
        tour.click("found Grace Hopper");
        tour.click("person-duty");
        tour.write("The contract");
        settle(&mut tour);
        tour.shot("person");
        tour.click("confirm");
        tour.wait("edit Grace Hopper");
        tour.wait_gone("confirm");
        settle(&mut tour);
        tour.click("link-chat");
        opens(&mut tour, "find-offer");
        tour.click("find-offer");
        tour.write("Atlas");
        tour.wait("offer Atlas launch");
        settle(&mut tour);
        tour.click("offer Atlas launch");
        settle(&mut tour);
        tour.shot("chat");
        tour.click("confirm");
        tour.wait("unlink Atlas launch");
        tour.wait_gone("confirm");
        settle(&mut tour);
        tour.click("make-group");
        opens(&mut tour, "group-name");
        tour.shot("group");
        tour.keys("escape");
        settle(&mut tour);
        tour.click("transfer Grace Hopper");
        opens(&mut tour, "confirm");
        tour.shot("transfer");
        tour.click("cancel");
        settle(&mut tour);

        section(&mut tour, "overview");
        press(&mut tour, "project overview", "add-file");
        opens(&mut tour, "find-file");
        tour.click("find-file");
        tour.write("Atlas budget");
        tour.wait("file Atlas budget");
        settle(&mut tour);
        tour.click("file Atlas budget");
        settle(&mut tour);
        tour.click("confirm");
        opens(&mut tour, "file-version");
        tour.shot("version");
        tour.click("confirm");
        tour.wait_gone("confirm");
        reach(&mut tour, "project overview", "material Atlas budget");
        settle(&mut tour);
        tour.shot("file");
        clear(&mut tour);
    }
}

#[test]
#[ignore = "needs a workspace that runs"]
fn shares_and_reminds() {
    for (look, language) in LOOKS {
        let Some(mut tour) = begin("projects-share", look, language) else {
            return;
        };
        tour.wait("begin-project");
        fresh(&mut tour, "Tour share");
        tour.click("share-project");
        opens(&mut tour, "share-person");
        tour.click("share-person");
        tour.write("grace");
        tour.wait("found Grace Hopper");
        tour.click("found Grace Hopper");
        settle(&mut tour);
        tour.click("give-access");
        tour.wait("take access Grace Hopper");
        settle(&mut tour);
        tour.shot("shared");
        tour.click("share with members");
        settle(&mut tour);
        tour.click("give-access");
        settle(&mut tour);
        tour.shot("everyone");
        tour.keys("escape");
        settle(&mut tour);
        tour.click("take access Grace Hopper");
        opens(&mut tour, "confirm");
        settle(&mut tour);
        tour.shot("take");
        tour.keys("escape");
        settle(&mut tour);
        tour.keys("escape");
        settle(&mut tour);

        press(&mut tour, "project overview", "new-reminder");
        opens(&mut tour, "remind-words");
        tour.click("remind-words");
        tour.write("Ask for the proof");
        tour.shot("reminder");
        tour.click("confirm");
        tour.wait_gone("confirm");
        reach(&mut tour, "project overview", "dismiss Ask for the proof");
        settle(&mut tour);
        tour.shot("reminded");

        tour.click("make-report");
        opens(&mut tour, "report-audience");
        tour.shot("report");
        tour.keys("escape");
        settle(&mut tour);
        tour.click("dismiss Ask for the proof");
        tour.wait_gone("dismiss Ask for the proof");
        clear(&mut tour);
    }
}
