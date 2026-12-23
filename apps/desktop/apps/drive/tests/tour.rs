//! Drive, walked through as a person: `OWS_TOUR=… OWS_TOUR_COOKIE=… cargo test -p ows-drive --test tour -- --ignored`.

use gpui::Modifiers;
use ows_client::{Address, Api, Client};
use ows_shell::testing::tour;
use ows_ui::{Language, tour::Tour};
use serde_json::{Value, json};
use std::{path::PathBuf, time::Duration};

/// The second person of the workspace, whose cookie `OWS_TOUR_OTHER` names: what is shared has to arrive somewhere.
struct Other(Api);
impl Other {
    fn new() -> Self {
        let address = std::env::var("OWS_TOUR").unwrap();
        let cookie = std::env::var("OWS_TOUR_OTHER").expect("OWS_TOUR_OTHER names a cookie");
        let cookie = std::fs::read_to_string(cookie).unwrap();
        let address = Address::parse(&address).unwrap().unencrypted();
        Self(Api::with_cookie(
            &Client::default(),
            address,
            cookie.trim(),
            "en-US",
        ))
    }
    fn call(&self, id: &str, input: Value) -> Value {
        self.0
            .call_value(id, &input)
            .unwrap_or_else(|error| panic!("{id}: {error:?}"))
    }
    /// A file as they have it, by its name.
    fn file(&self, name: &str) -> Option<Value> {
        let files: Vec<Value> = self.0.get("/workspace-api/files").unwrap();
        files.into_iter().find(|file| file["name"] == name)
    }
    /// Their name, as others see it.
    fn name(&self) -> String {
        let session: Value = self.0.get("/workspace-api/session").unwrap();
        session["principal"]["user"]["name"]
            .as_str()
            .unwrap()
            .to_owned()
    }
}

/// Something in the names of what a tour makes, so that it finds its own files, and nobody takes them for theirs.
fn mark() -> String {
    let now = std::time::SystemTime::UNIX_EPOCH.elapsed().unwrap();
    format!("Drive tour {}", now.as_millis() % 100_000_000)
}

fn begin(name: &str, look: &str, language: Language) -> Option<Tour> {
    let mut tour = tour(
        name,
        look,
        language,
        (1280., 800.),
        vec![ows_drive::entry()],
    )?;
    tour.wait("place files");
    Some(tour)
}

/// A folder of its own in the person's files, open.
fn folder(tour: &mut Tour, name: &str) {
    tour.click("place files");
    tour.wait("new");
    tour.click("new");
    tour.wait("new-folder");
    tour.click("new-folder");
    tour.wait("confirm");
    tour.keys("secondary-a");
    tour.write(name);
    tour.keys("enter");
    tour.wait(&format!("file {name}"));
    tour.double_click(&format!("file {name}"));
    tour.wait("step files");
    tour.wait("empty");
}

/// Moves the tour's folder to the trash, and deletes it there for good.
fn clean(tour: &mut Tour, name: &str) {
    tour.click("place files");
    tour.wait(&format!("file {name}"));
    tour.click(&format!("file {name}"));
    tour.shot("before-trash");
    tour.click("do trash");
    tour.wait_gone(&format!("file {name}"));
    tour.click("place trash");
    tour.wait(&format!("file {name}"));
    tour.click(&format!("file {name}"));
    tour.click("do delete");
    tour.wait("confirm");
    tour.shot("delete");
    tour.click("confirm");
    tour.wait_gone(&format!("file {name}"));
}

/// Files of the computer to send, in a folder of the test's own.
fn local(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let folder = std::env::temp_dir().join(name);
    for (file, words) in files {
        let path = folder.join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, words).unwrap();
    }
    folder
}

fn places(look: &str, language: Language) {
    let Some(mut tour) = begin("drive-places", look, language) else {
        return;
    };
    for place in [
        "home",
        "files",
        "shared-drives",
        "shared",
        "recent",
        "starred",
        "trash",
        "storage",
    ] {
        tour.click(&format!("place {place}"));
        tour.pass(Duration::from_millis(400));
        tour.shot(place);
    }
    tour.click("place files");
    tour.click("layout");
    tour.pass(Duration::from_millis(1500));
    tour.shot("cards");
    tour.click("layout");
}

#[test]
#[ignore = "walks through a running workspace"]
fn places_in_english() {
    places("slack:light", Language::English);
}
#[test]
#[ignore = "walks through a running workspace"]
fn places_in_chinese() {
    places("slack.emerald:dark", Language::Chinese);
}

fn files(look: &str, language: Language) {
    let Some(mut tour) = begin("drive-files", look, language) else {
        return;
    };
    let mark = mark();
    folder(&mut tour, &mark);
    tour.shot("empty");
    // Three files and a folder with two more, dropped from the computer.
    let here = local(
        &mark,
        &[
            ("alpha.txt", "first"),
            ("beta.md", "# Second"),
            ("gamma.csv", "a,b\n1,2"),
            ("Trip/plan.txt", "go"),
            ("Trip/Tickets/one.txt", "seat 1"),
        ],
    );
    let dropped = ["alpha.txt", "beta.md", "gamma.csv", "Trip"].map(|name| here.join(name));
    tour.drop_files(dropped.to_vec(), "files", |tour| tour.shot("dropping"));
    tour.wait("file alpha.txt");
    tour.wait("file Trip");
    tour.wait("transfer one.txt");
    tour.wait("close-transfers");
    tour.shot("uploaded");
    tour.click("close-transfers");
    // The same name once more: both are kept.
    tour.drop_files(vec![here.join("alpha.txt")], "files", |_| {});
    tour.wait("taken-replace");
    tour.shot("taken");
    tour.click("confirm");
    tour.wait("file alpha (1).txt");
    tour.wait("close-transfers");
    tour.click("close-transfers");
    // Choosing: one, one more, a range, all, none.
    tour.click("file alpha.txt");
    let one_more = tour.update(|_, cx| Modifiers::secondary_key(cx));
    tour.click_with("file gamma.csv", one_more);
    tour.shot("two-chosen");
    tour.click_with("file alpha.txt", Modifiers::shift());
    tour.keys("secondary-a");
    tour.shot("all-chosen");
    tour.keys("escape");
    tour.keys("down down enter");
    tour.pass(Duration::from_millis(300));
    std::fs::remove_dir_all(here).unwrap();
    clean(&mut tour, &mark);
}

#[test]
#[ignore = "walks through a running workspace"]
fn files_in_english() {
    files("slack:light", Language::English);
}

/// Sends one text file of this name into the folder that is open.
fn send(tour: &mut Tour, name: &str, text: &str) {
    let here = local(name, &[(name, text)]);
    tour.drop_files(vec![here.join(name)], "files", |_| {});
    tour.wait(&format!("file {name}"));
    tour.wait("close-transfers");
    tour.click("close-transfers");
    std::fs::remove_dir_all(here).unwrap();
}

/// Shares a file with the second person, who then has it, and takes it back.
fn sharing(look: &str, language: Language) {
    let Some(mut tour) = begin("drive-sharing", look, language) else {
        return;
    };
    let (other, mark) = (Other::new(), mark());
    let name = other.name();
    folder(&mut tour, &mark);
    let here = local(&mark, &[("shared.txt", "for both")]);
    let file = format!("{mark}.txt");
    std::fs::rename(here.join("shared.txt"), here.join(&file)).unwrap();
    tour.drop_files(vec![here.join(&file)], "files", |_| {});
    tour.wait(&format!("file {file}"));
    tour.wait("close-transfers");
    tour.click("close-transfers");
    assert_eq!(other.file(&file), None);
    tour.click(&format!("file {file}"));
    tour.click("do share");
    tour.wait("general");
    tour.shot("alone");
    tour.click("add-people");
    tour.write(&name[..4]);
    tour.wait(&format!("found {name}"));
    tour.shot("finding");
    tour.click(&format!("found {name}"));
    tour.wait("new-role");
    tour.click("new-role");
    tour.wait("choose commenter");
    tour.shot("role");
    tour.click("choose commenter");
    tour.click("send");
    let role = format!("role {name}");
    tour.wait(&role);
    tour.shot("given");
    assert_eq!(other.file(&file).unwrap()["role"], "commenter");
    tour.click(&role);
    tour.click("choose editor");
    tour.until("the second person edits", |_| {
        (other.file(&file).unwrap()["role"] == "editor").then_some(())
    });
    tour.click("general");
    tour.click("choose members");
    tour.wait("general-role");
    tour.shot("open-to-all");
    tour.click("share-settings");
    tour.wait("editors-out");
    tour.shot("settings");
    tour.click("viewers-out");
    tour.pass(Duration::from_millis(500));
    tour.shot("settings-changed");
    tour.click("back");
    tour.click(&role);
    tour.click("choose remove");
    tour.wait_gone(&role);
    tour.click("general");
    tour.click("choose restricted");
    tour.wait_gone("general-role");
    assert_eq!(other.file(&file), None);
    tour.click("done");
    tour.pass(Duration::from_millis(500));
    std::fs::remove_dir_all(here).unwrap();
    clean(&mut tour, &mark);
}

#[test]
#[ignore = "walks through a running workspace"]
fn sharing_in_english() {
    sharing("slack:light", Language::English);
}
#[test]
#[ignore = "walks through a running workspace"]
fn sharing_in_chinese() {
    sharing("google:dark", Language::Chinese);
}

/// The details of a file: its facts, what is told about it, its lock, and an approval the second person gives.
fn details(look: &str, language: Language) {
    let Some(mut tour) = begin("drive-details", look, language) else {
        return;
    };
    let (other, mark) = (Other::new(), mark());
    let name = other.name();
    folder(&mut tour, &mark);
    let file = format!("{mark}.txt");
    send(&mut tour, &file, "to be approved");
    tour.click(&format!("file {file}"));
    tour.click("do info");
    tour.wait("details");
    tour.pass(Duration::from_millis(800));
    tour.shot("facts");
    tour.right_click(&format!("file {file}"));
    tour.wait("notify");
    tour.shot("menu");
    tour.click("notify");
    tour.wait("save");
    tour.pass(Duration::from_millis(500));
    tour.click("edits all");
    tour.shot("notify");
    tour.click("save");
    tour.wait_gone("save");
    tour.click("tab-review");
    tour.wait("lock");
    tour.shot("versions");
    tour.click("lock");
    tour.wait("unlock");
    tour.shot("locked");
    tour.click("unlock-reason");
    tour.write("Checked");
    tour.click("unlock");
    tour.wait("lock");
    tour.click("request-approval");
    tour.wait("approver");
    // The dialog is still coming down.
    tour.pass(Duration::from_millis(500));
    tour.click("approver");
    tour.write(&name[..4]);
    tour.click(&format!("found {name}"));
    tour.wait(&format!("approver {name}"));
    tour.click("message");
    tour.write("Please look at the numbers.");
    tour.click("lock-on-request");
    tour.shot("request");
    tour.click("send");
    // The second person cannot open the file yet.
    tour.wait("give");
    tour.shot("lacking");
    tour.click("send");
    tour.wait("cancel-request");
    tour.pass(Duration::from_millis(800));
    tour.shot("pending");
    let id = other.file(&file).expect("the second person has the file")["id"].clone();
    let known = other.call("drive.file.versions", json!({ "id": id }));
    let approval = &known["approvals"][0];
    other.call(
        "drive.approval.decide",
        json!({
            "id": approval["id"], "decision": "approved", "comment": "Fine with me",
            "stepId": approval["actionableStepIds"][0], "expectedVersion": approval["versionNumber"],
        }),
    );
    tour.wait_gone("cancel-request");
    tour.pass(Duration::from_millis(500));
    tour.shot("approved");
    if tour.sees("unlock") {
        tour.click("unlock");
        tour.wait("lock");
    }
    tour.click("close-details");
    tour.wait_gone("details");
    clean(&mut tour, &mark);
}

#[test]
#[ignore = "walks through a running workspace"]
fn details_in_english() {
    details("slack:light", Language::English);
}
#[test]
#[ignore = "walks through a running workspace"]
fn details_in_chinese() {
    details("google:dark", Language::Chinese);
}
