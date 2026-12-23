//! What is shared with a second person, and what they ask for.

use super::*;

/// Shares with a department, called in the language of the person. One without members, so that nobody is told.
fn department(tour: &mut Tour, other: &Person, language: Language) {
    let known = other.call("organization.department.list", json!({}));
    let mut known = known["departments"].as_array().unwrap().iter();
    let Some(name) = known
        .find(|one| one["directMemberCount"] == 0)
        .and_then(|one| one["name"].as_str())
    else {
        return;
    };
    let alone = match language {
        Language::English => format!("{name} (direct only)"),
        _ => format!("{name}\u{ff08}\u{4ec5}\u{672c}\u{90e8}\u{95e8}\u{ff09}"),
    };
    tour.click("add-people");
    tour.write(name);
    tour.wait(&format!("found {alone}"));
    tour.shot("departments");
    tour.click(&format!("found {alone}"));
    tour.wait("send");
    tour.click("send");
    let role = format!("role {alone}");
    tour.wait(&role);
    tour.shot("department");
    tour.click(&role);
    tour.click("choose remove");
    tour.wait_gone(&role);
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
    department(&mut tour, &other, language);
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

/// Another app asks who has a file, by its address: one's own, one that is only read, and one that is not there.
fn linking(look: &str, language: Language) {
    let Some(mut tour) = begin("drive-linking", look, language) else {
        return;
    };
    let (me, other, mark) = (Person::me(), Person::other(), mark());
    let go = |tour: &mut Tour, id: &str| {
        let place = Route::of(["drive", "share", id]);
        tour.update(|window, cx| open(place, window, cx));
    };
    let parent = me.call("drive.folder.create", json!({ "name": mark }));
    let input = json!({ "kind": "sheet", "name": "Own plan", "parentId": parent["id"] });
    let own: Value = me.0.post("/workspace-api/files", &input).unwrap();
    // The list may not have it yet: the dialog comes as soon as it does.
    go(&mut tour, own["id"].as_str().unwrap());
    tour.wait("add-people");
    tour.wait("general");
    tour.pass(Duration::from_millis(500));
    tour.shot("own");
    tour.click("done");
    tour.wait("file Own plan");
    assert!(tour.sees("do share"), "the file is chosen where it lies");

    let theirs = format!("{mark} to read");
    let input = json!({ "kind": "sheet", "name": theirs, "parentId": null });
    let made: Value = other.0.post("/workspace-api/files", &input).unwrap();
    let id = made["id"].as_str().unwrap().to_owned();
    let grant = json!({
        "id": id, "role": "viewer", "notify": false,
        "subject": { "kind": "user", "id": me.id() },
    });
    other.call("drive.access.grant", grant);
    go(&mut tour, &id);
    tour.wait("done");
    tour.pass(Duration::from_millis(900));
    assert!(!tour.sees("add-people") && !tour.sees("general"));
    tour.shot("only-read");
    // Whoever may share nothing can still give up what they have.
    let file = format!("file {theirs}");
    assert!(tour.sees(&file));
    tour.click(&format!("role {}", me.name()));
    tour.wait("choose remove");
    tour.shot("leaving");
    tour.click("choose remove");
    tour.wait_gone(&file);
    tour.wait_gone("done");
    assert_eq!(me.file(&theirs), None);

    go(&mut tour, "no-such-file");
    tour.wait("ask");
    assert!(!tour.sees("filter-type"), "there is nothing to filter");
    tour.shot("not-here");
    tour.click("place files");
    tour.wait("filter-type");
    assert!(!tour.sees("ask"));

    // What was thrown away is shown in the trash, and says what to do first.
    me.call("drive.file.trash", json!({ "id": own["id"] }));
    tour.pass(Duration::from_millis(900));
    go(&mut tour, own["id"].as_str().unwrap());
    tour.wait("file Own plan");
    assert!(!tour.sees("done"));
    tour.shot("thrown-away");
    me.call("drive.file.restore", json!({ "id": own["id"] }));
    other.call("drive.file.trash", json!({ "id": id }));
    clean(&mut tour, &mark);
}

#[test]
#[ignore = "walks through a running workspace"]
fn linking_in_english() {
    linking("google:light", Language::English);
}
#[test]
#[ignore = "walks through a running workspace"]
fn linking_in_chinese() {
    linking("slack:dark", Language::Chinese);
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

/// What a second person shares arrives, and what they write is answered from the activity.
fn receiving(look: &str, language: Language) {
    let Some(mut tour) = begin("drive-receiving", look, language) else {
        return;
    };
    let (me, other, mark) = (Person::me(), Person::other(), mark());
    let input = json!({ "kind": "sheet", "name": mark, "parentId": null });
    let made: Value = other.0.post("/workspace-api/files", &input).unwrap();
    let id = made["id"].as_str().unwrap().to_owned();
    let grant = json!({
        "id": id, "role": "commenter", "notify": true,
        "subject": { "kind": "user", "id": me.id() },
    });
    other.call("drive.access.grant", grant);
    // It comes by itself, while the place is open.
    tour.click("place shared");
    let file = format!("file {mark}");
    tour.wait(&file);
    tour.shot("arrived");
    tour.click(&file);
    tour.wait("do info");
    tour.click("do info");
    tour.pass(Duration::from_millis(900));
    tour.shot("their-file");
    tour.keys("escape");
    let comment = json!({
        "id": id, "cell": "A1", "text": "Is this the final sum?",
        "mentions": [{ "person": me.id() }],
    });
    let comment = other.call("office.comment.add", comment);
    tour.click("place activity");
    tour.wait("reply");
    tour.shot("activity");
    tour.click("reply");
    tour.wait("answer");
    tour.pass(Duration::from_millis(400));
    tour.write("Yes, it is.");
    tour.shot("answering");
    tour.click("send-answer");
    tour.wait("answered");
    let thread = json!({ "id": id, "threadId": comment["threadId"] });
    let thread = other.call("office.comment.list", thread);
    let comments = &thread["threads"][0]["comments"];
    assert_eq!(comments[1]["text"], "Yes, it is.", "{thread}");
    tour.click("activity-unread");
    tour.pass(Duration::from_millis(900));
    tour.shot("unread");
    tour.click("activity-all");
    tour.wait("resolve");
    tour.click("resolve");
    tour.wait("resolved");
    tour.shot("resolved");
    // Taken back, it is gone from here too.
    tour.click("place shared");
    tour.wait(&file);
    let revoke = json!({ "id": id, "subject": { "kind": "user", "id": me.id() } });
    other.call("drive.access.revoke", revoke);
    tour.wait_gone(&file);
    other.call("drive.file.trash", json!({ "id": id }));
}

#[test]
#[ignore = "walks through a running workspace"]
fn receiving_in_english() {
    receiving("slack:light", Language::English);
}
#[test]
#[ignore = "walks through a running workspace"]
fn receiving_in_chinese() {
    receiving("google:dark", Language::Chinese);
}
