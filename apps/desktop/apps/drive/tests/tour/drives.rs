//! Shared drives, their members and settings, and publishing.

use super::*;

/// A shared drive from its making to its trash: members, settings, rules, a file published into it, and asking for it.
/// It changes the rules of an organization's drive, so it is walked in a workspace of its own.
fn shared_drive(look: &str, language: Language) {
    let Some(mut tour) = begin("drive-shared", look, language) else {
        return;
    };
    let (other, mark) = (Person::other(), mark());
    let name = other.name();
    tour.click("new");
    tour.click("new-drive");
    tour.wait("name");
    tour.shot("new");
    tour.write(&mark);
    tour.click("confirm");
    tour.wait(&format!("drive {mark}"));
    tour.wait("empty");
    tour.shot("empty");
    tour.click("place shared-drives");
    let line = format!("file {mark}");
    tour.wait(&line);
    tour.click("name-drives");
    tour.write("nobody has this one");
    tour.wait_gone(&line);
    tour.keys("secondary-a");
    tour.write(&mark);
    tour.wait(&line);
    tour.shot("named");
    tour.click(&line);
    tour.click("do info");
    tour.wait("close-details");
    tour.pass(Duration::from_millis(500));
    tour.shot("details");
    tour.click("close-details");
    tour.click("do manage");
    tour.wait("new-member");
    tour.pass(Duration::from_millis(500));
    tour.click("new-member");
    tour.pass(Duration::from_millis(300));
    tour.shot("choosing");
    let id = other.id();
    tour.click(&format!("choose {id}"));
    tour.click("new-member-role");
    tour.click("choose contributor");
    tour.click("add-member");
    let role = format!("role {name}");
    tour.wait(&role);
    tour.shot("members");
    let theirs = other.file(&mark).expect("the drive is theirs too");
    // Whoever contributes to a drive edits what is in it.
    assert_eq!(theirs["role"], "editor");
    tour.click(&role);
    tour.click("choose viewer");
    tour.until("the second person only reads", |_| {
        (other.file(&mark).unwrap()["role"] == "viewer").then_some(())
    });
    tour.click("drive-settings");
    tour.wait("owner-department");
    tour.pass(Duration::from_millis(500));
    tour.shot("settings");
    tour.click("allowViewerCopies");
    tour.pass(Duration::from_millis(600));
    tour.scroll("panel", 900.);
    tour.pass(Duration::from_millis(300));
    tour.shot("rules");
    tour.click("publish-enabled");
    tour.wait("publish-source");
    tour.scroll("panel", 900.);
    tour.pass(Duration::from_millis(300));
    tour.shot("publishing");
    tour.click("save-rules");
    tour.pass(Duration::from_millis(800));
    tour.scroll("save-rules", 900.);
    tour.pass(Duration::from_millis(300));
    tour.shot("saved");
    let id = theirs["id"].as_str().unwrap();
    let rules = Person::me().call("drive.drive.governance.get", json!({ "id": id }));
    assert_eq!(rules["governance"]["publishApproval"]["enabled"], true);
    tour.click("done");
    tour.wait_gone("done");
    tour.pass(Duration::from_millis(500));
    // A file of the person's own is sent to be published there.
    tour.click("place files");
    let file = format!("{mark}.txt");
    send(&mut tour, &file, "to be published");
    tour.right_click(&format!("file {file}"));
    tour.click("publish");
    tour.wait("target");
    tour.pass(Duration::from_millis(500));
    tour.click("note");
    tour.write("The final text");
    tour.shot("publish");
    tour.click("send");
    tour.wait("see-request");
    tour.shot("published");
    tour.click("done");
    tour.click(&format!("file {file}"));
    tour.click("do trash");
    tour.click("place shared-drives");
    tour.click(&line);
    tour.click("do trash");
    tour.wait_gone(&line);
    tour.shot("trashed");
}

#[test]
#[ignore = "walks through a running workspace"]
fn shared_drive_in_english() {
    shared_drive("slack:light", Language::English);
}
#[test]
#[ignore = "walks through a running workspace"]
fn shared_drive_in_chinese() {
    shared_drive("slack.plum:dark", Language::Chinese);
}
