//! What is shared with a second person, and what they ask for.

use super::*;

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
