//! Drive, walked through as a person: `OWS_TOUR=… OWS_TOUR_COOKIE=… cargo test -p ows-drive --test tour -- --ignored`.

use gpui::Modifiers;
use ows_client::{Address, Api, Client};
use ows_shell::testing::tour;
use ows_ui::{Language, Route, open, tour::Tour};
use serde_json::{Value, json};
use std::{path::PathBuf, time::Duration};

/// Someone of the workspace beside the app that is walked through: to see what arrived there.
struct Person(Api);
impl Person {
    /// The one who walks.
    fn me() -> Self {
        Self::of("OWS_TOUR_COOKIE")
    }
    /// The second person, whose cookie `OWS_TOUR_OTHER` names: what is shared has to arrive somewhere.
    fn other() -> Self {
        Self::of("OWS_TOUR_OTHER")
    }
    fn of(variable: &str) -> Self {
        let address = std::env::var("OWS_TOUR").unwrap();
        let cookie =
            std::env::var(variable).unwrap_or_else(|_| panic!("{variable} names a cookie"));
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
    fn id(&self) -> String {
        let session: Value = self.0.get("/workspace-api/session").unwrap();
        session["principal"]["user"]["id"]
            .as_str()
            .unwrap()
            .to_owned()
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
    let (other, mark) = (Person::other(), mark());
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
    let (other, mark) = (Person::other(), mark());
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
    tour.click(&line);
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

/// Labels of a file, with the values of their fields. The organization's labels are made before the walk.
fn labels(look: &str, language: Language) {
    let Some(mut tour) = begin("drive-labels", look, language) else {
        return;
    };
    let mark = mark();
    folder(&mut tour, &mark);
    let file = format!("{mark}.txt");
    send(&mut tour, &file, "to be labelled");
    tour.click(&format!("file {file}"));
    tour.click("do info");
    tour.wait("choose-label");
    tour.click("choose-label");
    tour.pass(Duration::from_millis(300));
    tour.shot("choosing");
    let definitions = Person::me().call("drive.label.definition.list", json!({}));
    let id = |name: &str| {
        let all = definitions.as_array().unwrap();
        let found = all.iter().find(|one| one["name"] == name);
        found.unwrap()["id"].as_str().unwrap().to_owned()
    };
    tour.click(&format!("choose {}", id("Confidentiality")));
    tour.wait("field Level");
    // What is required and not given is said before anything is sent.
    tour.scroll("field Level", 900.);
    tour.click("save-label");
    tour.pass(Duration::from_millis(300));
    tour.shot("required");
    tour.click("field Level");
    tour.click("choose secret");
    tour.click("field Copies");
    tour.write("3");
    tour.click("field Reason");
    tour.write("Before the launch");
    tour.scroll("field Reason", 900.);
    tour.click("field-yes");
    tour.shot("filled");
    tour.click("save-label");
    let known = Person::me().file(&file).unwrap();
    let known = known["id"].as_str().unwrap().to_owned();
    let list = || Person::me().call("drive.file.label.list", json!({ "id": known }));
    tour.until("the label is on the file", |_| {
        (list()[0]["values"]["level"] == "secret").then_some(())
    });
    assert_eq!(list()[0]["values"]["copies"], 3);
    assert_eq!(list()[0]["values"]["personal_data"], true);
    tour.wait("edit label Confidentiality");
    tour.shot("labelled");
    tour.click("remove label Confidentiality");
    tour.wait_gone("edit label Confidentiality");
    assert_eq!(list().as_array().unwrap().len(), 0);
    clean(&mut tour, &mark);
}

#[test]
#[ignore = "walks through a running workspace"]
fn labels_in_english() {
    labels("google:light", Language::English);
}
#[test]
#[ignore = "walks through a running workspace"]
fn labels_in_chinese() {
    labels("slack:dark", Language::Chinese);
}

/// An address that opens nothing for the person: they ask, the owner agrees, and the folder opens.
fn asking(look: &str, language: Language) {
    let Some(mut tour) = begin("drive-asking", look, language) else {
        return;
    };
    let (other, mark) = (Person::other(), mark());
    let folder = other.call("drive.folder.create", json!({ "name": mark }));
    let id = folder["id"].as_str().unwrap().to_owned();
    let place = Route::of(["drive", "folder", &id]);
    let again = place.clone();
    tour.update(|window, cx| open(place, window, cx));
    tour.wait("ask");
    assert!(!tour.sees("filter-type"), "there is nothing to filter");
    tour.shot("unknown");
    tour.click("place files");
    tour.wait("filter-type");
    tour.update(|window, cx| open(again, window, cx));
    tour.wait("ask");
    tour.click("ask-role");
    tour.click("choose editor");
    tour.click("ask-message");
    tour.write("I write the second part");
    tour.click("ask");
    tour.wait("asked");
    tour.shot("asked");
    // Whoever owns the folder agrees, and it opens where the person asked for it.
    let waiting = other.call(
        "workspace.request.list",
        json!({ "role": "decider", "states": ["waiting"] }),
    );
    let request = waiting
        .as_array()
        .unwrap()
        .iter()
        .find(|one| one["kind"] == "access");
    let request = request.unwrap_or_else(|| panic!("nobody was asked: {waiting}"));
    other.call(
        "workspace.request.decide",
        json!({ "id": request["id"], "decision": "approve" }),
    );
    tour.wait("empty");
    tour.shot("granted");
}

#[test]
#[ignore = "walks through a running workspace"]
fn asking_in_english() {
    asking("google:light", Language::English);
}
#[test]
#[ignore = "walks through a running workspace"]
fn asking_in_chinese() {
    asking("slack:dark", Language::Chinese);
}
