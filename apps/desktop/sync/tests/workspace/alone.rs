//! One person who works on two computers at once, faster than either keeps up, and closes the client in between.

use crate::ground::*;
use ows_sync::{
    remote::{MINE, Remote, Sort},
    report::State,
};
use serde_json::json;
use std::{
    fs,
    io::Write as _,
    path::{Path, PathBuf},
    time::Duration,
};

/// Every file below a folder with its text.
fn texts(folder: &Path) -> Vec<(String, String)> {
    let mut all = vec![];
    let mut waiting = vec![folder.to_owned()];
    while let Some(at) = waiting.pop() {
        for one in fs::read_dir(&at).into_iter().flatten().flatten() {
            let path = one.path();
            if path.is_dir() {
                waiting.push(path);
            } else if let Ok(text) = fs::read_to_string(&path) {
                let inner = path
                    .strip_prefix(folder)
                    .unwrap()
                    .to_string_lossy()
                    .into_owned();
                all.push((inner, text));
            }
        }
    }
    all.sort();
    all
}
fn folders(folder: &Path) -> Vec<PathBuf> {
    let mut all = vec![folder.to_owned()];
    let mut at = 0;
    while at < all.len() {
        let inside = fs::read_dir(&all[at]).into_iter().flatten().flatten();
        all.extend(inside.map(|one| one.path()).filter(|path| path.is_dir()));
        at += 1;
    }
    all
}

/// Somebody who works on both computers without waiting for either.
struct Hands {
    random: fastrand::Rng,
    written: usize,
    /// What was replaced or removed by somebody who had it in front of them.
    over: Vec<String>,
}
impl Hands {
    fn token(&mut self) -> String {
        self.written += 1;
        format!("<{}>{}", self.written, "x".repeat(self.random.usize(0..40)))
    }
    fn work(&mut self, at: &Path) {
        let names = [
            "a.txt",
            "A.txt",
            "b.txt",
            "Team",
            "team",
            "Notes",
            "d%3Ae.txt",
            "é.txt",
        ];
        let all = folders(at);
        let folder = all[self.random.usize(0..all.len())].clone();
        let new =
            all[self.random.usize(0..all.len())].join(names[self.random.usize(0..names.len())]);
        let files = texts(at);
        let file = (!files.is_empty()).then(|| files[self.random.usize(0..files.len())].clone());
        let file = file.map(|(inner, text)| (at.join(inner), text));
        match (self.random.usize(0..10), file) {
            (0..=2, Some((path, text))) => {
                let token = self.token();
                fs::write(path, token).unwrap();
                self.over.push(text);
            }
            // As editors save: a file beside it takes its place.
            (3, Some((path, text))) => {
                let token = self.token();
                let beside = path.with_extension("tmp");
                fs::write(&beside, token).unwrap();
                fs::rename(beside, path).unwrap();
                self.over.push(text);
            }
            (4 | 5, _) if !new.exists() => fs::write(new, self.token()).unwrap(),
            (6, Some((path, _))) if !new.exists() => fs::rename(path, new).unwrap(),
            (7, _) if folder != at && !new.exists() && !new.starts_with(&folder) => {
                fs::rename(folder, new).unwrap();
            }
            (8, _) if !new.exists() => fs::create_dir(new).unwrap(),
            (9, Some((path, text))) => {
                fs::remove_file(path).unwrap();
                self.over.push(text);
            }
            _ => {}
        }
    }
}

#[test]
#[ignore = "needs a workspace of its own"]
fn one_person_works_on_two_computers() {
    let address = env("OWS_TOUR_ALONE").trim_end_matches('/').to_owned();
    let person = Person::new(&address, None);
    let clear = || {
        for entry in person.drive.list().unwrap() {
            if !entry.trashed && entry.parent.as_deref() == Some(MINE) {
                person.drive.trash(&entry.id).unwrap();
            }
        }
    };
    clear();
    let (one, two) = (
        Computer::new("alone-one", &person, "My files"),
        Computer::new("alone-two", &person, "My files"),
    );
    let mut first = Some(one.begin(MINE));
    let second = two.begin(MINE);
    wait("the folder on both", || {
        one.at("").exists() && two.at("").exists()
    });

    // A program that takes its time: nothing of it goes to Drive before it is whole.
    let mut slow = fs::File::create(one.at("Slow.txt")).unwrap();
    for part in 0..12 {
        writeln!(slow, "part {part}").unwrap();
        std::thread::sleep(Duration::from_millis(400));
    }
    drop(slow);
    let whole = fs::read_to_string(one.at("Slow.txt")).unwrap();
    wait("what was written slowly", || {
        two.read("Slow.txt").as_ref() == Some(&whole)
    });
    let slow = person
        .drive
        .list()
        .unwrap()
        .into_iter()
        .find(|entry| entry.name == "Slow.txt" && !entry.trashed)
        .unwrap();
    let versions = person.call("drive.file.versions", json!({ "id": slow.id }));
    assert_eq!(
        versions["versions"].as_array().map(Vec::len),
        Some(1),
        "{versions}"
    );

    let seed = std::env::var("STORM")
        .ok()
        .and_then(|seed| seed.parse().ok())
        .unwrap_or(1);
    let mut hands = Hands {
        random: fastrand::Rng::with_seed(seed),
        written: 0,
        over: vec![whole.clone()],
    };
    let rounds = std::env::var("ROUNDS")
        .ok()
        .and_then(|rounds| rounds.parse().ok())
        .unwrap_or(120);
    for round in 0..rounds {
        let at = if hands.random.bool() { &one } else { &two };
        hands.work(&at.at(""));
        std::thread::sleep(Duration::from_millis(hands.random.u64(0..500)));
        // The client is closed in the middle of it, and opened again after a while.
        match round % 40 {
            20 => drop(first.take()),
            30 => first = Some(one.open()),
            _ => {}
        }
    }
    let first = first.unwrap_or_else(|| one.open());
    let same = |one: &[(String, String)], other: &[(String, String)]| {
        let sorted = |texts: &[(String, String)]| {
            let mut texts: Vec<_> = texts.iter().map(|(_, text)| text.clone()).collect();
            texts.sort();
            texts
        };
        sorted(one) == sorted(other)
    };
    wait("both computers alike", || {
        let even = |running: &Running| running.state() == State::Even;
        even(&first) && even(&second) && same(&texts(&one.at("")), &texts(&two.at(""))) && {
            // And still so once all that is on its way has come.
            std::thread::sleep(Duration::from_secs(3));
            even(&first) && even(&second) && same(&texts(&one.at("")), &texts(&two.at("")))
        }
    });
    println!(
        "{:#?}\n{:?} {:?}",
        texts(&one.at("")),
        first.whys(),
        second.whys()
    );

    let mut kept: Vec<String> = [&one.place, &two.place]
        .iter()
        .flat_map(|at| texts(at))
        .map(|(_, text)| text)
        .collect();
    for entry in person.drive.list().unwrap() {
        if entry.sort == Sort::File {
            kept.push(String::from_utf8(person.bytes(&entry.id)).unwrap());
        }
    }
    let is = |text: &String, number: usize| text.starts_with(&format!("<{number}>"));
    let lost: Vec<usize> = (1..=hands.written)
        .filter(|number| !kept.iter().chain(&hands.over).any(|text| is(text, *number)))
        .collect();
    assert!(lost.is_empty(), "nowhere any more: {lost:?}");
    let there = person.drive.list().unwrap();
    let there: Vec<_> = there
        .iter()
        .filter(|entry| !entry.trashed && entry.sort == Sort::File)
        .collect();
    let here = texts(&one.at(""));
    println!(
        "{} files here, {} in Drive, {} written",
        here.len(),
        there.len(),
        hands.written
    );
    clear();
}
