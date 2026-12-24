//! What the people in a call do beside talking: files in their messages, and recording it.

use super::*;
use ows_client::transfer::{self, Destination, media_type};
use std::path::Path;

/// Files on this computer, for the time of a walk.
struct Folder(PathBuf);
impl Folder {
    fn new() -> Self {
        let folder = std::env::temp_dir().join(format!("ows-call-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        Self(folder)
    }
    fn holds(&self, name: &str, bytes: &[u8]) -> PathBuf {
        let path = self.0.join(name);
        std::fs::write(&path, bytes).unwrap();
        path
    }
}
impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Everyone in the organization may open a file.
fn share(grace: &Other, file: &str) {
    let everyone = json!({ "id": file, "subject": { "kind": "members" }, "role": "viewer" });
    grace.asks("drive.access.grant", everyone);
}

/// Grace writes with a file, which the others may open or not. Answers which file it is.
fn sends(grace: &Other, path: &Path, text: &str, shared: bool) -> String {
    let folder = grace
        .api
        .call_value("meet.upload.prepare", &json!({ "call": grace.id }))
        .unwrap();
    let name = path.file_name().unwrap().to_string_lossy().into_owned();
    let to = Destination {
        media_type: media_type(&name).map(str::to_owned),
        folder: folder["folder"].as_str().map(str::to_owned),
        name: Some(name),
        ..Destination::default()
    };
    let id = transfer::upload(&grace.api, path, &to, |_, _| true).unwrap();
    let id = id.unwrap();
    if shared {
        share(grace, &id);
    }
    grace.asks(
        "meet.message.post",
        json!({ "call": grace.id, "text": text, "files": [id] }),
    );
    id
}

fn files(look: &str, language: Language) {
    let Some(place) = Workspace::known() else {
        return;
    };
    let folder = Folder::new();
    let picture = include_bytes!("../../../../app/icons/256.png");
    let plan = folder.holds("Floor plan.png", picture);
    let notes = folder.holds("Notes.txt", b"Three points for today.\n");
    let budget = folder.holds("Budget.csv", b"month,sum\nMay,1200\n");
    let ada = place.api("ada");
    let (code, link) = meeting(&ada, "Move to the new office", "open");
    let grace = Other::joins(place.api("grace"), &code, &[Control::Camera], false);
    let mut tour = place.tour("files", look, language, SIZE);
    enter(&mut tour, &link);
    tour.click("join");
    tour.wait(&format!("seen {}", grace.participant));
    sends(&grace, &plan, "This is the floor we could take.", true);
    let lease = folder.holds("Lease.txt", b"From May on.\n");
    let lease = sends(&grace, &lease, "And this is the lease.", false);
    tour.click("chat");
    tour.wait("picture Floor plan.png");
    // Being in the call does not open a file for anyone.
    tour.wait("file-shut");
    share(&grace, &lease);

    // One is chosen and one is dropped. One that cannot be read says so, and can be tried again.
    tour.answer([notes.clone()]);
    tour.click("attach");
    tour.wait("attached Notes.txt");
    tour.drop_files(vec![budget.clone()], "message", |_| {});
    tour.wait("attached Budget.csv");
    let gone = folder.holds("Route.txt", b"Line 4\n");
    std::fs::set_permissions(&gone, unreadable(true)).unwrap();
    tour.answer([gone.clone()]);
    tour.click("attach");
    tour.wait("failed Route.txt");
    tour.click("message");
    tour.write("Here is what it costs.");
    tour.shot("write");
    std::fs::set_permissions(&gone, unreadable(false)).unwrap();
    tour.click("again Route.txt");
    tour.wait("attached Route.txt");
    // What was sent for the message and is not wanted any more goes to Trash.
    tour.click("take-out Budget.csv");
    tour.wait_gone("attached Budget.csv");
    tour.click("send");
    tour.wait("file Notes.txt");
    tour.wait("file Route.txt");
    tour.wait("file Lease.txt");
    tour.wait_gone("attached Notes.txt");
    tour.pass(Duration::from_millis(900));
    tour.shot("sent");
    let read = grace
        .api
        .call_value("meet.message.list", &json!({ "call": grace.id }))
        .unwrap();
    let last = read["messages"].as_array().unwrap().last().unwrap();
    assert_eq!(last["text"], "Here is what it costs.");
    assert_eq!(last["files"].as_array().unwrap().len(), 2);
    let trash = ada
        .call_value(
            "drive.file.search",
            &json!({ "query": "Budget", "trashed": true }),
        )
        .unwrap();
    assert!(trash.to_string().contains("Budget.csv"), "{trash}");

    // It is seen large, and saved where the person says.
    tour.click("picture Floor plan.png");
    tour.wait("picture-viewer");
    tour.pass(Duration::from_millis(500));
    tour.shot("large");
    tour.keys("escape");
    tour.wait_gone("picture-viewer");
    let kept = folder.0.join("kept.png");
    tour.answer([kept.clone()]);
    tour.click("save Floor plan.png");
    let began = Instant::now();
    while std::fs::read(&kept).map_or(0, |file| file.len()) != picture.len() {
        assert!(began.elapsed() < Duration::from_secs(10), "it is not saved");
        tour.pass(Duration::from_millis(100));
    }
    tour.click("info");
    tour.wait("copy-link");
    tour.pass(Duration::from_millis(900));
    tour.shot("info");
    tour.click("close-panel");
    end_for_all(&mut tour);
    tour.wait("over meet.ended.ended");
}

fn unreadable(yes: bool) -> std::fs::Permissions {
    use std::os::unix::fs::PermissionsExt;
    std::fs::Permissions::from_mode(if yes { 0o000 } else { 0o644 })
}

#[test]
#[ignore = "needs a workspace with a media service"]
fn files_in_the_light() {
    files("google:light", Language::English);
}
#[test]
#[ignore = "needs a workspace with a media service"]
fn files_in_the_dark() {
    files("slack:dark", Language::Chinese);
}

/// Ada starts recording and stops it, and Grace's side and hers say so while it lasts.
fn recorded(look: &str, language: Language) {
    let Some(place) = Workspace::known() else {
        return;
    };
    let ada = place.api("ada");
    let (code, link) = meeting(&ada, "Quarterly planning", "open");
    let on = [Control::Microphone, Control::Camera];
    let grace = Other::joins(place.api("grace"), &code, &on, false);
    let mut tour = place.tour("records", look, language, SIZE);
    enter(&mut tour, &link);
    tour.wait("join");
    tour.click("microphone");
    tour.click("join");
    tour.wait(&format!("seen {}", grace.participant));
    tour.click("recording");
    tour.wait("start-recording");
    tour.pass(Duration::from_millis(600));
    tour.shot("before");
    tour.click("start-recording");
    tour.wait("include-video");
    tour.pass(Duration::from_millis(500));
    tour.shot("asks");
    tour.click("confirm");
    tour.wait("recorded");
    let state = |who: &Api| {
        let read = who.call_value("recording.call.get", &json!({ "call": grace.id }));
        read.unwrap()["recording"].clone()
    };
    let until = |tour: &mut Tour, wanted: &str| {
        let began = Instant::now();
        while state(&grace.api)["state"] != wanted {
            let now = state(&grace.api);
            assert!(began.elapsed() < Duration::from_secs(40), "{wanted}: {now}");
            tour.pass(Duration::from_millis(200));
        }
    };
    until(&mut tour, "recording");
    assert_eq!(state(&grace.api)["mode"], "audio");
    tour.wait("add-video");
    tour.pass(Duration::from_millis(600));
    tour.shot("runs");
    // From now on with pictures, in the same recording.
    tour.click("add-video");
    tour.wait("recording-quality");
    tour.pass(Duration::from_millis(500));
    tour.shot("adds-video");
    tour.click("confirm");
    tour.wait_gone("add-video");
    assert_eq!(state(&grace.api)["mode"], "tracks");
    tour.pass(Duration::from_millis(3000));
    tour.shot("with-video");
    tour.click("close-panel");
    tour.pass(Duration::from_millis(500));
    tour.shot("told");
    tour.click("recording");
    tour.click("stop-recording");
    tour.wait("confirm");
    tour.pass(Duration::from_millis(500));
    tour.shot("stops");
    tour.click("confirm");
    tour.wait("start-recording");
    tour.wait_gone("recorded");
    tour.pass(Duration::from_millis(600));
    tour.shot("after");
    let now = state(&ada);
    let states = ["finalizing", "ready", "partial"];
    assert!(states.contains(&now["state"].as_str().unwrap()), "{now}");
    end_for_all(&mut tour);
    tour.wait("over meet.ended.ended");
}

#[test]
#[ignore = "needs a workspace with a media service and a recorder"]
fn a_recorded_meeting_in_the_light() {
    recorded("google:light", Language::English);
}
#[test]
#[ignore = "needs a workspace with a media service and a recorder"]
fn a_recorded_meeting_in_the_dark() {
    recorded("slack:dark", Language::Chinese);
}

/// The workspace has a recorder, and it does not answer.
#[test]
#[ignore = "needs a workspace whose recorder is not running"]
fn a_recorder_that_is_not_there() {
    let Some(place) = Workspace::known() else {
        return;
    };
    let (code, link) = meeting(&place.api("ada"), "Quarterly planning", "open");
    let grace = Other::joins(place.api("grace"), &code, &[Control::Camera], false);
    let mut tour = place.tour("lost", "google:dark", Language::English, SIZE);
    enter(&mut tour, &link);
    tour.click("join");
    tour.wait(&format!("seen {}", grace.participant));
    tour.click("recording");
    tour.click("start-recording");
    tour.wait("include-video");
    tour.pass(Duration::from_millis(500));
    tour.click("confirm");
    tour.wait("recorded");
    let began = Instant::now();
    while !tour.sees("recording-lost") {
        assert!(began.elapsed() < Duration::from_secs(100), "nobody is told");
        tour.pass(Duration::from_millis(500));
    }
    tour.pass(Duration::from_millis(600));
    tour.shot("told");
    tour.click("forgive-recording");
    tour.wait_gone("recording-lost");
    end_for_all(&mut tour);
    tour.wait("over meet.ended.ended");
}
