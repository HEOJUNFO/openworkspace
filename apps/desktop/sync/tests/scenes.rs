//! What a person sees happen, one scene at a time, against a Drive and a disk in memory.

use ows_sync::{
    files::Kind,
    known::What,
    names::System,
    remote::{Kept, MINE, Rights, Sort},
    report::{Answer, Question, State, Why},
    testing::{cloud::ALL, desk::Desk},
};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

fn desk() -> Desk {
    Desk::new(System::Mac, 1)
}
/// A computer and a Drive that both have these files.
fn with(files: &[(&str, &str)]) -> Desk {
    let mut desk = desk();
    for (path, bytes) in files {
        let mut parent = MINE.to_owned();
        let (folders, name) = path.rsplit_once('/').unwrap_or(("", path));
        let mut at = String::new();
        for folder in folders.split('/').filter(|name| !name.is_empty()) {
            at = format!("{at}/{folder}").trim_matches('/').to_owned();
            parent = match desk.there(&at) {
                Some(id) => id,
                None => desk.cloud.folder(&parent, folder),
            };
        }
        desk.cloud.file(&parent, name, bytes.as_bytes());
    }
    even(&mut desk);
    desk
}
#[track_caller]
fn even(desk: &mut Desk) {
    let status = desk.run();
    assert_eq!((status.state, status.troubles), (State::Even, vec![]));
    assert_eq!(status.waiting, 0);
}
#[track_caller]
fn even_but_for(desk: &mut Desk, troubles: &[(&str, Why)]) {
    let status = desk.run();
    assert_eq!(status.state, State::Even);
    let seen: Vec<_> = status
        .troubles
        .iter()
        .map(|t| (t.path.as_str(), t.why.clone()))
        .collect();
    assert_eq!(seen, troubles);
}
fn happened(desk: &mut Desk) -> Vec<(What, String)> {
    let history = desk.engine().known().history(100);
    history.into_iter().map(|h| (h.what, h.name)).collect()
}
fn drive(desk: &Desk, path: &str) -> Option<String> {
    let bytes = desk.cloud.bytes(&desk.there(path)?)?;
    Some(String::from_utf8(bytes).unwrap())
}

#[test]
fn files_go_both_ways() {
    let mut desk = with(&[("Plan.txt", "plan"), ("Team/Notes.txt", "notes")]);
    assert_eq!(
        desk.here(),
        [
            "My files/",
            "My files/Plan.txt=plan",
            "My files/Team/",
            "My files/Team/Notes.txt=notes"
        ]
    );
    desk.save("My files/Plan.txt", "a better plan");
    desk.make_folder("My files/New");
    desk.make_folder("My files/New/Deep");
    desk.save("My files/New/Deep/a.txt", "a");
    even(&mut desk);
    assert_eq!(drive(&desk, "Plan.txt").unwrap(), "a better plan");
    assert_eq!(drive(&desk, "New/Deep/a.txt").unwrap(), "a");
    let id = desk.there("New/Deep/a.txt").unwrap();
    desk.cloud.save(&id, b"from Drive");
    even(&mut desk);
    assert_eq!(desk.text("My files/New/Deep/a.txt").unwrap(), "from Drive");
    // Nothing goes again after a start.
    let count = desk.cloud.items().len();
    desk.restart();
    even(&mut desk);
    assert_eq!(desk.cloud.items().len(), count);
    assert_eq!(happened(&mut desk), []);
}

#[test]
fn both_versions_stay_after_a_conflict() {
    let mut desk = with(&[("Plan.txt", "plan")]);
    let id = desk.there("Plan.txt").unwrap();
    desk.save("My files/Plan.txt", "from the computer");
    desk.cloud.save(&id, b"from Grace");
    even(&mut desk);
    let copy = "Plan (Ada's conflicted copy 2023-11-14).txt";
    assert_eq!(desk.text("My files/Plan.txt").unwrap(), "from Grace");
    assert_eq!(
        desk.text(&format!("My files/{copy}")).unwrap(),
        "from the computer"
    );
    assert_eq!(drive(&desk, "Plan.txt").unwrap(), "from Grace");
    assert_eq!(drive(&desk, copy).unwrap(), "from the computer");
    assert_eq!(
        happened(&mut desk),
        [(What::Conflict, format!("My files/{copy}"))]
    );
    // The same change on both sides is none.
    desk.save("My files/Plan.txt", "same");
    desk.cloud.save(&id, b"same");
    even(&mut desk);
    assert_eq!(happened(&mut desk).len(), 1);
}

#[test]
fn a_version_saved_at_the_last_moment_is_not_written_over() {
    let mut desk = with(&[("Plan.txt", "plan")]);
    let id = desk.there("Plan.txt").unwrap();
    let (mut once, cloud) = (Some(id), desk.cloud.clone());
    *desk.fuse.meanwhile.lock().unwrap() = Some(Box::new(move |call| {
        // The upload is on its way when Grace saves.
        if call == "send"
            && let Some(id) = once.take()
        {
            cloud.save(&id, b"from Grace");
        }
    }));
    desk.save("My files/Plan.txt", "from the computer");
    even(&mut desk);
    assert_eq!(drive(&desk, "Plan.txt").unwrap(), "from Grace");
    assert_eq!(desk.here().len(), 3);
}

#[test]
fn a_name_given_in_drive_while_the_file_moves_comes_here() {
    let mut desk = with(&[("Plan.txt", "plan"), ("Team/b.txt", "b")]);
    let id = desk.there("Plan.txt").unwrap();
    let (mut once, cloud) = (Some(id), desk.cloud.clone());
    *desk.fuse.meanwhile.lock().unwrap() = Some(Box::new(move |call| {
        if call == "shift"
            && let Some(id) = once.take()
        {
            cloud.change(&id, |item| item.name = "Plan of May.txt".into());
        }
    }));
    desk.rename("My files/Plan.txt", "My files/Team/Plan.txt");
    even(&mut desk);
    assert_eq!(
        desk.text("My files/Team/Plan of May.txt").as_deref(),
        Some("plan")
    );
    assert!(desk.there("Team/Plan of May.txt").is_some());
}

#[test]
fn a_file_that_became_protected_holds_up_no_new_folder() {
    let mut desk = with(&[("Plan.txt", "plan"), ("Team/Old/b.txt", "b")]);
    let (plan, team) = (desk.there("Plan.txt").unwrap(), desk.there("Team").unwrap());
    // Moved and changed here, while Grace protects it and removes the folder it went into.
    desk.rename("My files/Plan.txt", "My files/Team/Old/Plan.txt");
    desk.save("My files/Team/Old/Plan.txt", "changed");
    desk.save("My files/Team/New.txt", "new");
    desk.cloud
        .change(&plan, |item| item.kept_there = Some(Kept::Protected));
    desk.cloud.change(&team, |item| item.trashed = true);
    even_but_for(
        &mut desk,
        &[("My files/Team/Old/Plan.txt", Why::ChangedAndProtected)],
    );
    assert_eq!(drive(&desk, "Team/New.txt").unwrap(), "new");
    assert_eq!(
        desk.text("My files/Team/Old/Plan.txt").as_deref(),
        Some("changed")
    );
}

#[test]
fn a_newer_version_than_was_asked_for_is_fetched_once() {
    let mut desk = with(&[("Plan.txt", "plan")]);
    let id = desk.there("Plan.txt").unwrap();
    let (mut once, cloud) = (Some(id.clone()), desk.cloud.clone());
    let fetched = Arc::new(AtomicUsize::new(0));
    let count = fetched.clone();
    *desk.fuse.meanwhile.lock().unwrap() = Some(Box::new(move |call| {
        if call == "fetch" {
            count.fetch_add(1, Ordering::SeqCst);
            // She saves again before the first of the two versions is on its way, and the live channel misses it.
            if let Some(id) = once.take() {
                cloud.save(&id, b"second");
                cloud.news();
            }
        }
    }));
    desk.cloud.save(&id, b"first");
    even(&mut desk);
    assert_eq!(desk.text("My files/Plan.txt").as_deref(), Some("second"));
    assert_eq!(fetched.load(Ordering::SeqCst), 1);
}

#[test]
fn a_file_with_a_temporary_name_holds_up_no_new_folder() {
    let mut desk = with(&[("Team/Plan.txt", "plan"), ("Team/b.txt", "b")]);
    let (plan, team) = (
        desk.there("Team/Plan.txt").unwrap(),
        desk.there("Team").unwrap(),
    );
    // A program has it under another name, while Grace takes it out of the folder and removes that.
    desk.rename("My files/Team/Plan.txt", "My files/Team/Plan.tmp");
    desk.save("My files/Team/New.txt", "new");
    desk.cloud.change(&plan, |item| item.parent = MINE.into());
    desk.cloud.change(&team, |item| item.trashed = true);
    desk.run();
    assert_eq!(drive(&desk, "Team/New.txt").unwrap(), "new");
    assert_eq!(desk.text("My files/Plan.txt").as_deref(), Some("plan"));
    assert_eq!(desk.text("My files/Team/Plan.tmp").as_deref(), Some("plan"));
}

#[test]
fn moves_and_names_keep_the_file_in_drive() {
    let mut desk = with(&[("a.txt", "a"), ("Team/b.txt", "b"), ("Team/c.txt", "c")]);
    let (a, b, team) = (
        desk.there("a.txt").unwrap(),
        desk.there("Team/b.txt").unwrap(),
        desk.there("Team").unwrap(),
    );
    desk.rename("My files/a.txt", "My files/Team/z.txt");
    desk.rename("My files/Team", "My files/Crew");
    even(&mut desk);
    assert_eq!(desk.there("Crew"), Some(team.clone()));
    assert_eq!(desk.there("Crew/z.txt"), Some(a.clone()));
    // Changed and renamed at once.
    desk.rename("My files/Crew/z.txt", "My files/y.txt");
    desk.save("My files/y.txt", "more");
    even(&mut desk);
    assert_eq!(desk.there("y.txt"), Some(a.clone()));
    assert_eq!(drive(&desk, "y.txt").unwrap(), "more");
    // And in Drive.
    desk.cloud.change(&b, |item| {
        (item.name, item.parent) = ("bee.txt".into(), MINE.into())
    });
    desk.cloud.change(&team, |item| item.name = "Group".into());
    even(&mut desk);
    assert_eq!(
        desk.here(),
        [
            "My files/",
            "My files/Group/",
            "My files/Group/c.txt=c",
            "My files/bee.txt=b",
            "My files/y.txt=more"
        ]
    );
    // Two that change their names with each other, on either side.
    desk.rename("My files/bee.txt", "My files/t");
    desk.rename("My files/y.txt", "My files/bee.txt");
    desk.rename("My files/t", "My files/y.txt");
    even(&mut desk);
    assert_eq!(
        (desk.there("y.txt"), desk.there("bee.txt")),
        (Some(b.clone()), Some(a.clone()))
    );
    desk.cloud.change(&a, |item| item.name = "y.txt".into());
    desk.cloud.change(&b, |item| item.name = "bee.txt".into());
    even(&mut desk);
    assert_eq!(desk.text("My files/bee.txt").unwrap(), "b");
    assert_eq!(desk.text("My files/y.txt").unwrap(), "more");
    assert_eq!(happened(&mut desk), []);
}

#[test]
fn a_program_that_saves_by_replacing_keeps_the_file() {
    let mut desk = with(&[("Plan.txt", "plan")]);
    let id = desk.there("Plan.txt").unwrap();
    let path = desk.path("My files/Plan.txt");
    desk.memory.save_anew(&path, b"saved anew").unwrap();
    desk.hear(&["My files/Plan.txt"]);
    even(&mut desk);
    assert_eq!(desk.there("Plan.txt"), Some(id.clone()));
    assert_eq!(drive(&desk, "Plan.txt").unwrap(), "saved anew");
    // By way of a temporary name, seen in the middle.
    desk.rename("My files/Plan.txt", "My files/Plan.tmp");
    even_but_for(&mut desk, &[("My files/Plan.txt", Why::Renamed)]);
    desk.save("My files/Plan.txt", "third");
    desk.delete("My files/Plan.tmp");
    even(&mut desk);
    assert_eq!(desk.there("Plan.txt"), Some(id));
    assert_eq!(drive(&desk, "Plan.txt").unwrap(), "third");
}

#[test]
fn what_is_removed_goes_to_the_other_trash() {
    let mut desk = with(&[
        ("a.txt", "a"),
        ("b.txt", "b"),
        ("Team/c.txt", "c"),
        ("d.txt", "d"),
    ]);
    let (a, b, team) = (
        desk.there("a.txt").unwrap(),
        desk.there("b.txt").unwrap(),
        desk.there("Team").unwrap(),
    );
    desk.delete("My files/a.txt");
    desk.cloud.change(&b, |item| item.trashed = true);
    desk.delete("My files/Team");
    even(&mut desk);
    let items = desk.cloud.items();
    assert!(items[&a].trashed && items[&team].trashed);
    // The folder went as a whole, with what is in it.
    assert_eq!(items.values().filter(|item| item.trashed).count(), 3);
    assert_eq!(desk.here(), ["My files/", "My files/d.txt=d"]);
    let trash = desk.memory.all(std::path::Path::new("/trash"));
    assert_eq!(trash.len(), 1);
    assert_eq!(trash[0].1.as_deref(), Some(&b"b"[..]));
    // A change wins over a removal, on both sides.
    let d = desk.there("d.txt").unwrap();
    desk.delete("My files/d.txt");
    desk.cloud.save(&d, b"d again");
    even(&mut desk);
    assert_eq!(desk.text("My files/d.txt").unwrap(), "d again");
    desk.save("My files/d.txt", "changed here");
    desk.cloud.change(&d, |item| item.trashed = true);
    even(&mut desk);
    assert_eq!(drive(&desk, "d.txt").unwrap(), "changed here");
    assert_ne!(desk.there("d.txt"), Some(d));
}

#[test]
fn many_removals_are_asked_about() {
    let names: Vec<String> = (0..20).map(|n| format!("{n:02}.txt")).collect();
    let files: Vec<(&str, &str)> = names.iter().map(|name| (name.as_str(), "x")).collect();
    let mut desk = with(&files);
    for name in &names[..15] {
        desk.delete(&format!("My files/{name}"));
    }
    let status = desk.run();
    let State::Asking(Question::ManyGoneHere { files: 15, some }) = status.state else {
        panic!("{:?}", status.state);
    };
    assert_eq!(some.len(), 5);
    desk.save("My files/19.txt", "waits for the answer");
    desk.run();
    assert_eq!(drive(&desk, "19.txt").unwrap(), "x");
    desk.engine().answer(Answer::Back).unwrap();
    even(&mut desk);
    assert_eq!(desk.here().len(), 21);
    assert_eq!(drive(&desk, "19.txt").unwrap(), "waits for the answer");
    // From the other side, and agreed to.
    for name in &names[..15] {
        let id = desk.there(name).unwrap();
        desk.cloud.change(&id, |item| item.trashed = true);
    }
    let status = desk.run();
    assert!(matches!(
        status.state,
        State::Asking(Question::ManyGoneThere { files: 15, .. })
    ));
    assert_eq!(desk.here().len(), 21);
    desk.engine().answer(Answer::Go).unwrap();
    even(&mut desk);
    assert_eq!(desk.here().len(), 6);
}

#[test]
fn a_folder_that_is_not_there_removes_nothing() {
    let mut desk = with(&[("a.txt", "a"), ("b.txt", "b")]);
    // The whole folder, as when its disk is not connected.
    let (root, away) = (desk.path(""), std::path::Path::new("/away"));
    desk.memory.rename(&root, away).unwrap();
    desk.hear(&[""]);
    assert!(!desk.engine().step().again);
    assert_eq!(desk.status().state, State::Asking(Question::FolderGone));
    // Another empty folder in its place is not the one.
    desk.memory.folder(&root).unwrap();
    desk.engine().step();
    assert_eq!(desk.status().state, State::Asking(Question::FolderGone));
    desk.memory.delete(&root).unwrap();
    desk.memory.rename(away, &root).unwrap();
    even(&mut desk);
    // One of the kept folders alone.
    desk.delete("My files");
    let status = desk.run();
    assert!(matches!(
        status.state,
        State::Asking(Question::PlaceGoneHere { .. })
    ));
    assert!(desk.there("a.txt").is_some());
    desk.engine().answer(Answer::Back).unwrap();
    even(&mut desk);
    assert_eq!(
        desk.here(),
        ["My files/", "My files/a.txt=a", "My files/b.txt=b"]
    );
    // Made anew after it is really gone.
    desk.memory.delete(&root).unwrap();
    desk.engine().step();
    assert_eq!(desk.status().state, State::Asking(Question::FolderGone));
    desk.engine().answer(Answer::Back).unwrap();
    even(&mut desk);
    assert_eq!(desk.here().len(), 3);
    // The hidden folder alone was tidied away.
    desk.memory.delete(&root.join(".open-workspace")).unwrap();
    even(&mut desk);
    assert_eq!(desk.here().len(), 3);
}

#[test]
fn only_chosen_folders_are_here() {
    let mut desk = Desk::empty(System::Mac, 1);
    let team = desk.cloud.folder("elsewhere", "Team");
    let private = desk.cloud.folder(MINE, "Private");
    desk.cloud.file(&team, "a.txt", b"a");
    desk.cloud.file(&private, "p.txt", b"p");
    even(&mut desk);
    assert!(desk.here().is_empty());
    desk.engine().keep(&team).unwrap();
    even(&mut desk);
    assert_eq!(desk.here(), ["Team/", "Team/a.txt=a"]);
    // Beside the folders nothing is sent.
    desk.save("lone.txt", "lone");
    even_but_for(&mut desk, &[("lone.txt", Why::OutsidePlaces)]);
    desk.delete("lone.txt");
    // No longer kept: what is in Drive goes to the trash here, and work that is not goes to Drive first.
    desk.save("Team/a.txt", "changed");
    desk.engine().leave(&team).unwrap();
    even(&mut desk);
    assert!(desk.here().is_empty(), "{:?}", desk.here());
    let file = desk
        .cloud
        .items()
        .into_values()
        .find(|item| item.name == "a.txt")
        .unwrap();
    assert_eq!(*file.versions.last().unwrap().bytes, b"changed");
    assert!(!file.trashed);
}

#[test]
fn what_may_only_be_read_stays_as_it_is_in_drive() {
    let mut desk = desk();
    let shared = desk.cloud.folder("elsewhere", "Policies");
    let id = desk.cloud.file(&shared, "Rules.txt", b"rules");
    for id in [&shared, &id] {
        desk.cloud
            .change(id, |item| item.rights = Rights::default());
    }
    desk.engine().keep(&shared).unwrap();
    even(&mut desk);
    let rules = desk.path("Policies/Rules.txt");
    assert!(desk.memory.save(&rules, b"x").is_err());
    // A program that saves by replacing gets past that.
    desk.memory.save_anew(&rules, b"my rules").unwrap();
    desk.hear(&["Policies/Rules.txt"]);
    let copy = "Policies/Rules (Ada's copy 2023-11-14).txt";
    even_but_for(&mut desk, &[(copy, Why::NoRightToAdd)]);
    assert_eq!(desk.text("Policies/Rules.txt").unwrap(), "rules");
    assert_eq!(desk.text(copy).unwrap(), "my rules");
    assert_eq!(happened(&mut desk)[0].0, What::CopyOfReadOnly);
    // Removed here, it comes back; what is not in Drive is not touched when the right to see it ends.
    desk.delete("Policies/Rules.txt");
    even_but_for(&mut desk, &[(copy, Why::NoRightToAdd)]);
    assert_eq!(desk.text("Policies/Rules.txt").unwrap(), "rules");
    desk.cloud.change(&shared, |item| item.hidden = true);
    desk.cloud.change(&id, |item| item.hidden = true);
    even_but_for(&mut desk, &[("Policies", Why::PlaceGone)]);
    assert_eq!(
        desk.here(),
        ["My files/", "Policies/", &format!("{copy}=my rules")]
    );
}

#[test]
fn protected_files_are_not_here() {
    let mut desk = with(&[
        ("Secret.pdf", "secret"),
        ("Read.pdf", "read"),
        ("Open.pdf", "open"),
    ]);
    let (secret, read) = (
        desk.there("Secret.pdf").unwrap(),
        desk.there("Read.pdf").unwrap(),
    );
    desk.cloud
        .change(&secret, |item| item.kept_there = Some(Kept::Protected));
    desk.cloud
        .change(&read, |item| item.kept_there = Some(Kept::NoCopies));
    let listed = [
        ("My files/Read.pdf", Why::NoCopies),
        ("My files/Secret.pdf", Why::Protected),
    ];
    even_but_for(&mut desk, &listed);
    assert_eq!(desk.here(), ["My files/", "My files/Open.pdf=open"]);
    assert_eq!(desk.memory.all(std::path::Path::new("/trash")), []);
    // One that was changed here is not thrown away.
    let open = desk.there("Open.pdf").unwrap();
    desk.save("My files/Open.pdf", "work");
    desk.cloud
        .change(&open, |item| item.kept_there = Some(Kept::Protected));
    let status = desk.run();
    assert!(
        status
            .troubles
            .iter()
            .any(|t| t.why == Why::ChangedAndProtected)
    );
    assert_eq!(desk.text("My files/Open.pdf").unwrap(), "work");
}

#[test]
fn documents_are_links() {
    let mut desk = with(&[("a.txt", "a")]);
    let sheet = desk
        .cloud
        .add(MINE, "Budget", Sort::Document("sheet".into()));
    even(&mut desk);
    let link = desk.text("My files/Budget.owlink").unwrap();
    assert!(
        link.contains(&sheet) && link.contains("https://workspace.test"),
        "{link}"
    );
    // Renamed and moved like a file.
    desk.make_folder("My files/Money");
    desk.rename("My files/Budget.owlink", "My files/Money/Plan.owlink");
    even(&mut desk);
    assert_eq!(desk.there("Money/Plan"), Some(sheet.clone()));
    // A copy of the link is no copy of the document.
    desk.save("My files/Copy.owlink", &link);
    even_but_for(&mut desk, &[("My files/Copy.owlink", Why::CopyOfLink)]);
    // Without its ending nothing would open it.
    desk.delete("My files/Copy.owlink");
    desk.rename("My files/Money/Plan.owlink", "My files/Money/Next");
    even(&mut desk);
    assert_eq!(desk.there("Money/Next"), Some(sheet.clone()));
    assert_eq!(desk.text("My files/Money/Next.owlink").unwrap(), link);
    desk.delete("My files/Money/Next.owlink");
    even(&mut desk);
    assert!(desk.cloud.items()[&sheet].trashed);
}

#[test]
fn names_that_the_computer_does_not_take_come_and_go_back() {
    let mut desk = Desk::new(System::Windows, 1);
    let ids: Vec<_> = ["a:b?.txt", "CON", "dot.", "Same.txt", "same.txt"]
        .iter()
        .map(|name| desk.cloud.file(MINE, name, name.as_bytes()))
        .collect();
    even(&mut desk);
    assert_eq!(desk.here().len(), 6, "{:?}", desk.here());
    assert_eq!(desk.text("My files/Same.txt").unwrap(), "Same.txt");
    assert_eq!(desk.text("My files/same (2).txt").unwrap(), "same.txt");
    // Both change without losing their names in Drive.
    let here = desk.here();
    for entry in &here[1..] {
        desk.save(entry.split_once('=').unwrap().0, "changed");
    }
    even(&mut desk);
    let items = desk.cloud.items();
    for (id, name) in ids
        .iter()
        .zip(["a:b?.txt", "CON", "dot.", "Same.txt", "same.txt"])
    {
        assert_eq!(items[id].name, name);
        assert_eq!(*items[id].versions.last().unwrap().bytes, b"changed");
    }
    // When the name is free, it gets it.
    desk.cloud.change(&ids[3], |item| item.trashed = true);
    even(&mut desk);
    assert_eq!(desk.text("My files/same.txt").unwrap(), "changed");
    assert_eq!(desk.text("My files/same (2).txt"), None);
}

#[test]
fn what_nobody_means_to_share_stays() {
    let mut desk = with(&[]);
    desk.save("My files/.DS_Store", "x");
    desk.save("My files/~$Plan.docx", "x");
    desk.save("My files/a.tmp", "x");
    let (link, pipe) = (desk.path("My files/link"), desk.path("My files/pipe"));
    desk.memory.special(&link, Kind::Link).unwrap();
    desk.memory.special(&pipe, Kind::Other).unwrap();
    desk.hear(&["My files/link", "My files/pipe"]);
    even_but_for(
        &mut desk,
        &[
            ("My files/link", Why::NoFile),
            ("My files/pipe", Why::NoFile),
        ],
    );
    assert!(desk.cloud.items().is_empty());
}

#[test]
fn an_open_document_is_not_replaced() {
    let mut desk = with(&[("Plan.docx", "plan")]);
    let id = desk.there("Plan.docx").unwrap();
    desk.save("My files/~$an.docx", "Ada");
    desk.cloud.save(&id, b"newer");
    desk.engine();
    for _ in 0..5 {
        desk.hear(&[]);
        desk.round();
    }
    assert_eq!(desk.text("My files/Plan.docx").unwrap(), "plan");
    assert_eq!(desk.status().troubles[0].why, Why::InUse);
    desk.delete("My files/~$an.docx");
    even(&mut desk);
    assert_eq!(desk.text("My files/Plan.docx").unwrap(), "newer");
}

#[test]
fn a_locked_file_waits() {
    let mut desk = with(&[("Plan.txt", "plan")]);
    let id = desk.there("Plan.txt").unwrap();
    desk.cloud.change(&id, |item| item.rights.locked = true);
    desk.save("My files/Plan.txt", "more");
    even_but_for(&mut desk, &[("My files/Plan.txt", Why::Locked)]);
    desk.cloud.change(&id, |item| item.rights = ALL);
    even(&mut desk);
    assert_eq!(drive(&desk, "Plan.txt").unwrap(), "more");
}

#[test]
fn limits_are_said_and_tried_again() {
    let mut desk = with(&[("a.txt", "a")]);
    desk.cloud.options.lock().unwrap().largest = Some(10);
    desk.save("My files/big.txt", "more than ten bytes");
    let step = |desk: &mut Desk| {
        for _ in 0..6 {
            desk.round();
        }
        desk.status()
    };
    assert!(matches!(step(&mut desk).troubles[0].why, Why::TooLarge(_)));
    desk.cloud.options.lock().unwrap().largest = None;
    desk.engine().try_again();
    even(&mut desk);
    assert!(desk.there("big.txt").is_some());
    // No room here, then room again.
    desk.memory.options.lock().unwrap().room = Some(60);
    let id = desk.there("a.txt").unwrap();
    desk.cloud.save(&id, &[b'x'; 100]);
    desk.hear(&[]);
    let status = step(&mut desk);
    assert_eq!(status.troubles[0].why, Why::DiskFull);
    assert_eq!(desk.text("My files/a.txt").unwrap(), "a");
    desk.memory.options.lock().unwrap().room = None;
    even(&mut desk);
    assert_eq!(desk.text("My files/a.txt").unwrap().len(), 100);
    // No right to read a file here.
    desk.save("My files/closed.txt", "closed");
    desk.memory.options.lock().unwrap().denied = vec!["closed".into()];
    assert_eq!(step(&mut desk).troubles[0].why, Why::Denied);
    desk.memory.options.lock().unwrap().denied.clear();
    even(&mut desk);
    assert!(desk.there("closed.txt").is_some());
}

#[test]
fn a_folder_nobody_may_read_is_not_empty() {
    let mut desk = with(&[("Team/a.txt", "a"), ("Team/b.txt", "b")]);
    desk.memory.options.lock().unwrap().denied = vec!["Team".into()];
    desk.engine().look_at_everything();
    for _ in 0..20 {
        desk.round();
    }
    assert!(desk.there("Team/a.txt").is_some());
    assert_eq!(desk.status().troubles[0].why, Why::Denied);
    desk.memory.options.lock().unwrap().denied.clear();
    even(&mut desk);
}

#[test]
fn without_a_network_or_a_session_work_waits() {
    let mut desk = with(&[("a.txt", "a")]);
    desk.cloud.options.lock().unwrap().offline = true;
    desk.save("My files/a.txt", "offline work");
    desk.save("My files/new.txt", "new");
    for _ in 0..10 {
        desk.round();
    }
    assert_eq!(desk.status().state, State::Offline);
    desk.restart();
    desk.round();
    assert_eq!(desk.status().state, State::Offline);
    desk.cloud.options.lock().unwrap().offline = false;
    desk.cloud.options.lock().unwrap().signed_out = true;
    desk.run();
    assert_eq!(desk.status().state, State::SignedOut);
    assert_eq!(desk.text("My files/a.txt").unwrap(), "offline work");
    desk.cloud.options.lock().unwrap().signed_out = false;
    desk.engine().look_at_everything();
    even(&mut desk);
    assert_eq!(drive(&desk, "a.txt").unwrap(), "offline work");
    assert_eq!(drive(&desk, "new.txt").unwrap(), "new");
}

#[test]
fn paused_and_stopped() {
    let mut desk = with(&[("a.txt", "a")]);
    desk.engine().pause(true).unwrap();
    desk.save("My files/a.txt", "b");
    desk.run();
    assert_eq!(desk.status().state, State::Paused);
    desk.restart();
    desk.run();
    assert_eq!(desk.status().state, State::Paused);
    assert_eq!(drive(&desk, "a.txt").unwrap(), "a");
    desk.engine().pause(false).unwrap();
    even(&mut desk);
    assert_eq!(drive(&desk, "a.txt").unwrap(), "b");
}

#[test]
fn both_sides_have_the_same_already() {
    let mut desk = desk();
    for (path, bytes) in [("a.txt", "a"), ("b.txt", "b")] {
        desk.cloud.file(MINE, path, bytes.as_bytes());
    }
    // As after the store was lost, or a folder that was copied here.
    desk.make_folder("My files");
    desk.save("My files/a.txt", "a");
    desk.save("My files/b.txt", "another");
    even(&mut desk);
    assert_eq!(desk.here().len(), 4);
    assert_eq!(happened(&mut desk).len(), 1);
    assert_eq!(desk.cloud.items().len(), 3);
}
