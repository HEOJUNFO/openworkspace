//! Two people and two computers in one shared drive of a real workspace. Both are signed in already:
//! `OWS_TOUR=http://… OWS_TOUR_COOKIE=ada.cookie OWS_TOUR_COOKIE_2=grace.cookie cargo test -p ows-sync --test workspace -- --ignored`.
//! What they make is in a shared drive of its own, which is deleted for good at the end. One person with two computers
//! needs a workspace that nobody else uses, since the whole of its "My files" is synced: `OWS_TOUR_ALONE=http://…`.

mod alone;
mod ground;

use ground::*;
use ows_sync::{
    disk::Disk,
    files::Files as _,
    remote::To,
    report::{State, Why},
};
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::Ordering,
};

#[test]
#[ignore = "needs a workspace and two people"]
fn two_people_keep_one_folder() {
    let address = env("OWS_TOUR").trim_end_matches('/').to_owned();
    let ada = Person::new(&address, Some(&env("OWS_TOUR_COOKIE")));
    let grace = Person::new(&address, Some(&env("OWS_TOUR_COOKIE_2")));
    let now = std::time::SystemTime::UNIX_EPOCH
        .elapsed()
        .unwrap()
        .as_secs();
    let name = format!("Sync {now}");
    let made = ada.call("drive.drive.create", json!({ "name": name }));
    let made = made["id"].as_str().expect("a shared drive").to_owned();
    let ground = Ground {
        owner: &ada,
        address,
        id: made.clone(),
    };
    let member = |what: &str, role: Option<&str>| {
        let mut input = json!({ "id": made, "userId": grace.user });
        if let Some(role) = role {
            input["role"] = role.into();
        }
        ada.call(&format!("drive.drive.member.{what}"), input);
    };
    member("add", Some("contentManager"));
    let into = |name: &str| To::New {
        folder: made.clone(),
        name: name.into(),
    };
    let plan = grace.send(&into("Plan.txt"), b"first");
    let empty = grace.send(&into("Empty.txt"), b"");

    let (one, two) = (
        Computer::new("one", &ada, &name),
        Computer::new("two", &grace, &name),
    );
    let adas = one.begin(&made);
    let graces = two.begin(&made);
    wait("a file of Drive on both computers", || {
        [&one, &two]
            .iter()
            .all(|at| at.read("Plan.txt").as_deref() == Some("first"))
    });
    wait("an empty file", || {
        one.read("Empty.txt").as_deref() == Some("")
    });

    // From one computer over Drive to the other. A colon, which a program can write but the Finder shows as a slash,
    // comes as something every Mac shows alike.
    fs::create_dir_all(one.at("Team/Notes")).unwrap();
    one.write("Team/Notes/Émile: a?.txt", "from Ada");
    wait("a new file in new folders", || {
        two.read("Team/Notes/Émile%3A a?.txt").as_deref() == Some("from Ada")
    });
    two.write("Team/Notes/Émile%3A a?.txt", "from Grace");
    wait("its change on the way back", || {
        one.read("Team/Notes/Émile: a?.txt").as_deref() == Some("from Grace")
    });
    one.write("Empty.txt", "no longer");
    wait("an empty file that was filled", || {
        ground.owner.bytes(&empty) == b"no longer"
    });
    one.write("Nothing.txt", "");
    wait("a new empty file", || {
        two.read("Nothing.txt").as_deref() == Some("")
    });

    // Another name and another place: the same file, with its history.
    fs::rename(one.at("Plan.txt"), one.at("Team/Plan of ours.txt")).unwrap();
    wait("a move", || {
        two.read("Team/Plan of ours.txt").as_deref() == Some("first")
            && !two.at("Plan.txt").exists()
    });
    assert_eq!(ground.find("Plan of ours.txt").unwrap().id, plan);
    fs::rename(two.at("Team"), two.at("team")).unwrap();
    wait("another way to write a folder's name", || {
        one.names("").contains(&"team".to_owned())
    });

    // Both write at once. Drive's version keeps the name, and the other one is a copy that both get.
    wait("rest", || {
        adas.state() == State::Even && graces.state() == State::Even
    });
    adas.sync.pause(true);
    wait("the pause", || adas.state() == State::Paused);
    one.write("team/Plan of ours.txt", "second, by Ada");
    grace.send(&To::File(plan.clone()), b"second, by Grace");
    wait("Grace's version", || {
        two.read("team/Plan of ours.txt").as_deref() == Some("second, by Grace")
    });
    adas.sync.pause(false);
    wait("both versions on both computers", || {
        [&one, &two].iter().all(|at| {
            let texts: Vec<_> = at
                .names("team")
                .iter()
                .filter_map(|name| at.read(&format!("team/{name}")))
                .collect();
            texts.contains(&"second, by Ada".to_owned())
                && at.read("team/Plan of ours.txt").as_deref() == Some("second, by Grace")
        })
    });
    println!("{:?}", one.names("team"));

    // Locked in Drive: nothing goes there until it is unlocked, and nothing is lost.
    grace.call(
        "drive.file.lock",
        json!({ "id": plan, "reason": "Under review" }),
    );
    one.write("team/Plan of ours.txt", "third, by Ada");
    wait("the lock", || adas.whys().contains(&Why::Locked));
    assert_eq!(ada.bytes(&plan), b"second, by Grace");
    grace.call("drive.file.unlock", json!({ "id": plan }));
    wait("the change once it is unlocked", || {
        ada.bytes(&plan) == b"third, by Ada"
    });

    // Removed here is in Drive's trash; removed there is in this computer's.
    fs::remove_file(one.at("Nothing.txt")).unwrap();
    wait("a removal on a computer", || {
        !two.at("Nothing.txt").exists()
    });
    let gone = ground
        .list()
        .into_iter()
        .find(|entry| entry.name == "Nothing.txt")
        .unwrap();
    assert!(gone.trashed);
    assert!(fs::read_dir(two.place.join("trash")).unwrap().count() > 0);

    // A document is a link here.
    let sheet = ada.api.post::<Value>(
        "/workspace-api/files",
        &json!({ "name": "Budget", "kind": "sheet", "parentId": made }),
    );
    let sheet = sheet.unwrap()["id"].as_str().unwrap().to_owned();
    wait("a document's link", || {
        one.read("Budget.owlink")
            .is_some_and(|link| link.contains(&sheet))
    });

    // Large files go on where they ended.
    let large: String = (0..1_200_000)
        .map(|number| format!("{number:>9}\n"))
        .collect();
    let up = |line: &Line| {
        line.began
            .lock()
            .unwrap()
            .iter()
            .filter(|(way, _)| *way == "up")
            .count()
    };
    one.line.pause.store(1_500, Ordering::Relaxed);
    let before = up(&one.line);
    one.write("Large.txt", &large);
    wait("some of an upload", || {
        let moving = adas.sync.shown().status.moving;
        up(&one.line) > before && moving.iter().any(|one| one.up && one.done > 6_000_000)
    });
    drop(adas);
    assert!(
        ground.find("Large.txt").is_none(),
        "half a file is not in Drive"
    );
    one.line.pause.store(0, Ordering::Relaxed);
    two.line.pause.store(150, Ordering::Relaxed);
    let adas = one.open();
    wait("the rest of the upload", || {
        ground.find("Large.txt").is_some()
    });
    println!("the upload went on at {:?}", one.line.began("up"));
    wait("some of a download", || {
        graces
            .sync
            .shown()
            .status
            .moving
            .iter()
            .any(|one| !one.up && one.done > 3_000_000)
    });
    drop(graces);
    assert!(
        !two.at("Large.txt").exists(),
        "half a file is not in the folder"
    );
    two.line.pause.store(0, Ordering::Relaxed);
    let graces = two.open();
    wait("the rest of the download", || {
        two.read("Large.txt").as_deref() == Some(&large)
    });
    println!("the download went on at {:?}", two.line.began("down"));
    assert!(two.line.began("down") > Some(1_000_000));

    // Somebody who may only read gets files that can only be read, but for the ones they made.
    member("update", Some("viewer"));
    wait("a file that can only be read", || {
        fs::metadata(two.at("Large.txt")).is_ok_and(|about| about.permissions().readonly())
    });
    wait("rest", || {
        adas.state() == State::Even && graces.state() == State::Even
    });
    println!("{:?} {:?}", adas.whys(), graces.whys());

    // Access is gone: what is not in Drive stays on the computer.
    let own = two.at("Large.txt");
    Disk::default().set_read_only(&own, false).unwrap();
    fs::write(&own, "only here").unwrap();
    member("remove", None);
    graces.sync.changed_there(None);
    wait("the place that is gone", || {
        graces.whys().contains(&Why::PlaceGone)
    });
    let found = find(&two.place.join("Open Workspace"), "only here");
    assert!(found.is_some(), "work that is not in Drive stays");
    println!("it is at {found:?}");
}

fn find(folder: &Path, text: &str) -> Option<PathBuf> {
    fs::read_dir(folder).ok()?.flatten().find_map(|one| {
        let path = one.path();
        if path.is_dir() {
            find(&path, text)
        } else {
            (fs::read_to_string(&path).ok()? == text).then_some(path)
        }
    })
}
