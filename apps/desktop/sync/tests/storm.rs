//! Ada at her computer and Grace in Drive do whatever comes to them, at any moment, while answers get lost and the
//! engine is ended and started again. In the end both sides are the same, and nothing that anybody wrote is gone,
//! but for what somebody replaced or removed who had it before them.

use ows_sync::{
    files::Files,
    known,
    names::{self, HOLD, System},
    remote::{Id, Kept, MINE, Sort},
    report::{Answer, Question, State, Why},
    testing::{
        cloud::Cloud,
        desk::{Desk, ROOT},
        memory::{Memory, Shared},
    },
};
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

const NAMES: [&str; 9] = [
    "a.txt", "A.txt", "b.txt", "c", "d:e.txt", "x.tmp", "Team", "team", "Deep",
];

struct Storm {
    random: fastrand::Rng,
    written: usize,
    /// What somebody replaced or removed who had it before them.
    over: HashSet<String>,
    log: Vec<String>,
}

impl Storm {
    fn token(&mut self) -> String {
        self.written += 1;
        let more = self.random.usize(0..12);
        format!("<{}{}>", self.written, "x".repeat(more))
    }
    fn name(&mut self) -> &'static str {
        NAMES[self.random.usize(0..NAMES.len())]
    }
    fn drop_all(&mut self, bytes: impl IntoIterator<Item = Vec<u8>>) {
        for bytes in bytes {
            self.over.insert(String::from_utf8(bytes).unwrap());
        }
    }

    /// Something Ada does in the folder. Answers the paths it was about.
    fn ada(&mut self, memory: &Memory) -> Vec<PathBuf> {
        let all = memory.all(Path::new(ROOT));
        let all = all
            .into_iter()
            .filter(|(path, _)| !path.starts_with(HOLD) && path.contains('/'));
        let (files, folders): (Vec<_>, Vec<_>) = all.partition(|(_, bytes)| bytes.is_some());
        let path = |inner: &str| Path::new(ROOT).join(inner);
        let mut folders: Vec<String> = folders.into_iter().map(|(path, _)| path).collect();
        folders.push("My files".into());
        if memory
            .all(Path::new(ROOT))
            .iter()
            .all(|(path, _)| path != "My files")
        {
            return vec![];
        }
        let folder = folders[self.random.usize(0..folders.len())].clone();
        let new = path(&folder).join(self.name());
        let file = (!files.is_empty()).then(|| files[self.random.usize(0..files.len())].clone());
        let act = self.random.usize(0..12);
        let (done, paths) = match (act, file) {
            (0..=3, Some((file, bytes))) => {
                let (token, at) = (self.token(), path(&file));
                let done = if act == 0 {
                    memory.save_anew(&at, token.as_bytes())
                } else {
                    memory.save(&at, token.as_bytes())
                };
                if done.is_ok() {
                    self.log.push(format!(
                        "Ada writes {token} into {file}, which had {:?}",
                        bytes.as_deref().map(String::from_utf8_lossy)
                    ));
                    self.drop_all(bytes);
                } else {
                    self.over.insert(token);
                }
                (done, vec![at])
            }
            (4 | 5, _) if memory.bytes(&new).is_none() => {
                let token = self.token();
                let done = memory.save(&new, token.as_bytes());
                if done.is_ok() {
                    self.log
                        .push(format!("Ada writes {token} into the new {}", new.display()));
                } else {
                    self.over.insert(token);
                }
                (done, vec![new])
            }
            (6 | 7, Some((file, _))) => (memory.rename(&path(&file), &new), vec![path(&file), new]),
            (8, _) if folder.contains('/') => (
                memory.rename(&path(&folder), &new),
                vec![path(&folder), new],
            ),
            (9, _) => (memory.folder(&new), vec![new]),
            (10, Some((file, bytes))) => {
                self.drop_all(bytes);
                (memory.delete(&path(&file)), vec![path(&file)])
            }
            (11, _) if folder.contains('/') && self.random.bool() => {
                let inside = memory
                    .all(&path(&folder))
                    .into_iter()
                    .filter_map(|(_, bytes)| bytes);
                self.drop_all(inside.collect::<Vec<_>>());
                (memory.delete(&path(&folder)), vec![path(&folder)])
            }
            _ => return vec![],
        };
        if done.is_ok() && act > 5 {
            self.log.push(format!("Ada does {act} with {paths:?}"));
        }
        paths
    }

    /// Something Grace does in Drive.
    fn grace(&mut self, cloud: &Cloud) {
        let items = cloud.items();
        let there: Vec<Id> = items
            .keys()
            .filter(|id| !cloud.is_gone(id))
            .cloned()
            .collect();
        let is = |id: &&Id, folder: bool| (items[*id].sort == Sort::Folder) == folder;
        let mut folders: Vec<Id> = there.iter().filter(|id| is(id, true)).cloned().collect();
        folders.push(MINE.into());
        let files: Vec<&Id> = there.iter().filter(|id| is(id, false)).collect();
        let folder = folders[self.random.usize(0..folders.len())].clone();
        let name = self.name();
        let some = (!there.is_empty()).then(|| there[self.random.usize(0..there.len())].clone());
        let file = (!files.is_empty()).then(|| files[self.random.usize(0..files.len())].clone());
        let act = self.random.usize(0..14);
        match (act, some, file) {
            (0..=2, _, Some(id)) if items[&id].sort == Sort::File => {
                let token = self.token();
                let bytes = cloud.bytes(&id);
                self.log.push(format!(
                    "Grace writes {token} into {id} {}, which had {:?}",
                    items[&id].name,
                    bytes.as_deref().map(String::from_utf8_lossy)
                ));
                self.drop_all(bytes);
                cloud.save(&id, token.as_bytes());
            }
            (3 | 4, ..) => {
                let token = self.token();
                let id = cloud.file(&folder, name, token.as_bytes());
                self.log.push(format!(
                    "Grace writes {token} into the new {id} {name} in {folder:?}"
                ));
            }
            (5, ..) => {
                let id = cloud.folder(&folder, name);
                self.log
                    .push(format!("Grace makes the folder {id} {name} in {folder:?}"));
            }
            (6 | 7, Some(id), _) => {
                self.log
                    .push(format!("Grace renames {id} {} to {name}", items[&id].name));
                cloud.change(&id, |item| item.name = name.into());
            }
            (8, Some(id), _) => {
                let mut at = folder.clone();
                while at != MINE && at != id {
                    at = items[&at].parent.clone();
                }
                if at != id {
                    self.log.push(format!(
                        "Grace moves {id} {} into {folder:?}",
                        items[&id].name
                    ));
                    cloud.change(&id, |item| item.parent = folder);
                }
            }
            (9, Some(id), _) => {
                self.log
                    .push(format!("Grace removes {id} {}", items[&id].name));
                cloud.change(&id, |item| item.trashed = true);
            }
            (10, ..) => {
                if let Some((id, _)) = items.iter().find(|(_, item)| item.trashed) {
                    self.log.push(format!("Grace takes {id} back"));
                    cloud.change(id, |item| item.trashed = false);
                }
            }
            (11, Some(id), _) => {
                let locked = !items[&id].rights.locked;
                self.log
                    .push(format!("Grace locks {id} {}: {locked}", items[&id].name));
                cloud.change(&id, |item| item.rights.locked = locked);
            }
            (12, _, Some(id)) => {
                let edit = !items[&id].rights.edit;
                self.log
                    .push(format!("Ada may write {id} {}: {edit}", items[&id].name));
                cloud.change(&id, |item| item.rights.edit = edit);
            }
            (13, _, Some(id)) if items[&id].sort == Sort::File => {
                let kept = items[&id].kept_there.is_none().then_some(Kept::Protected);
                self.log
                    .push(format!("{id} {} is protected: {kept:?}", items[&id].name));
                cloud.change(&id, |item| item.kept_there = kept);
            }
            _ => {}
        }
    }
}

/// Goes on until nothing is left, saying yes to what goes away and no to a kept folder that went.
fn run(desk: &mut Desk) -> State {
    loop {
        let state = desk.run().state;
        let State::Asking(question) = &state else {
            return state;
        };
        let answer = match question {
            Question::PlaceGoneHere { .. } | Question::FolderGone => Answer::Back,
            _ => Answer::Go,
        };
        desk.engine().answer(answer).unwrap();
    }
}

/// Both sides have the same, and what is on one alone is told.
fn compare(desk: &mut Desk) -> Result<(), String> {
    let status = desk.status();
    if status.state != State::Even {
        return Err(format!("it ends as {:?}", status.state));
    }
    let items = desk.cloud.items();
    let told_here: HashSet<String> = status.troubles.iter().map(|t| t.path.clone()).collect();
    let told_there: HashSet<Id> = status
        .troubles
        .iter()
        .filter_map(|t| t.id.clone())
        .collect();
    let system = Shared(desk.memory.clone()).system();
    let entries = desk.engine().known().entries().clone();
    let mut paths = HashSet::new();
    for entry in entries.values() {
        let mut path = entry.here.clone();
        let mut at = &entry.parent;
        while let Some(folder) = entries.get(at) {
            path = format!("{}/{path}", folder.here);
            at = &folder.parent;
        }
        paths.insert(path.clone());
        if entry.id == MINE {
            continue;
        }
        let item = items
            .get(&entry.id)
            .ok_or(format!("{path} is not in Drive"))?;
        if told_there.contains(&entry.id) {
            continue;
        }
        if told_here
            .iter()
            .any(|told| told.starts_with(&format!("{path}/")))
        {
            // A folder that stays because of something in it.
            continue;
        }
        let seen = Shared(desk.memory.clone()).look(&desk.path(&path)).ok();
        let moved = seen.is_none_or(|seen| seen.identity != entry.seen.identity);
        if moved
            && status
                .troubles
                .iter()
                .any(|t| t.id.is_none() && t.why == Why::Locked)
        {
            // It went into a new folder that Drive does not take yet, and waits with it.
            continue;
        }
        if desk.cloud.is_gone(&entry.id) {
            return Err(format!("{path} is gone in Drive"));
        }
        if item.parent != entry.parent {
            return Err(format!("{path} is in another folder in Drive"));
        }
        let name = names::encode(&item.name, system);
        if name != entry.here && !entry.numbered && names::decode(&entry.here) != item.name {
            return Err(format!("{path} is called {name} in Drive"));
        }
        if entry.sort == known::Kind::File
            && desk.memory.bytes(&desk.path(&path)) != desk.cloud.bytes(&entry.id)
        {
            return Err(format!("{path} has other bytes in Drive"));
        }
    }
    for line in desk.here() {
        let path = line
            .split_once('=')
            .map_or(line.trim_end_matches('/'), |(path, _)| path);
        let mut at = path;
        let told = loop {
            if told_here.contains(at) {
                break true;
            }
            match at.rsplit_once('/') {
                Some((above, _)) => at = above,
                None => break false,
            }
        };
        if !paths.contains(path) && !told && !path.split('/').any(names::passed_over) {
            return Err(format!("{path} is here alone"));
        }
    }
    for (id, item) in &items {
        if !desk.cloud.is_gone(id) && !entries.contains_key(id) && !told_there.contains(id) {
            // In a folder that is not here itself.
            let mut at = &item.parent;
            while let Some(folder) = items.get(at).filter(|_| !told_there.contains(at)) {
                at = &folder.parent;
            }
            if at != MINE {
                continue;
            }
            return Err(format!("{id} {} is in Drive alone", item.name));
        }
    }
    // What has begun to come and waits for something goes on where it is.
    let comings = desk.engine().known().comings().unwrap();
    let waits: Vec<_> = comings
        .iter()
        .filter(|coming| told_there.contains(&coming.id))
        .collect();
    let left = desk
        .memory
        .all(&desk.path(HOLD))
        .into_iter()
        .map(|(name, _)| name);
    let left: Vec<_> = left
        .filter(|name| !waits.iter().any(|coming| coming.name == *name))
        .collect();
    if left != ["folder"] {
        return Err(format!("left behind: {left:?}"));
    }
    Ok(())
}

fn storm(seed: u64) -> Result<(), String> {
    let system = [System::Mac, System::Windows, System::Linux][seed as usize % 3];
    let mut desk = Desk::new(system, seed);
    let mut random = fastrand::Rng::with_seed(seed);
    {
        let mut options = desk.memory.options.lock().unwrap();
        (options.exchanges, options.born) = (random.bool(), random.bool());
    }
    desk.cloud.options.lock().unwrap().no_first_hash = random.bool();
    let storm = Arc::new(Mutex::new(Storm {
        random: random.fork(),
        written: 0,
        over: HashSet::new(),
        log: vec![],
    }));
    for _ in 0..6 {
        storm.lock().unwrap().grace(&desk.cloud);
    }
    run(&mut desk);
    let calm = random.bool();
    for _ in 0..30 {
        match random.usize(0..12) {
            0..=3 => {
                let paths = storm.lock().unwrap().ada(&desk.memory);
                let news: Option<&[PathBuf]> = (random.usize(0..10) > 0).then_some(&paths);
                desk.engine().changed_here(news);
            }
            4..=6 => storm.lock().unwrap().grace(&desk.cloud),
            7 => {
                run(&mut desk);
            }
            8 => desk.cloud.options.lock().unwrap().lost = random.u32(0..30),
            9 if !calm => {
                // Others at the worst moments. What Grace saves between the last look at a file and the last part of
                // an upload is replaced: Drive has no way to refuse that part.
                let (storm, memory, cloud) =
                    (storm.clone(), desk.memory.clone(), desk.cloud.clone());
                let (rounds, mut random) = (random.usize(0..40), random.fork());
                *desk.fuse.meanwhile.lock().unwrap() = Some(Box::new(move |step| {
                    if random.usize(0..25) == 0 && step != "send_last" {
                        storm.lock().unwrap().grace(&cloud);
                    }
                    if random.usize(0..25) == 0 {
                        storm.lock().unwrap().ada(&memory);
                    }
                }));
                for _ in 0..rounds {
                    desk.round();
                }
                *desk.fuse.meanwhile.lock().unwrap() = None;
                desk.engine().changed_here(None);
            }
            10 => {
                desk.fuse.set(random.i64(0..60));
                desk.run();
                if random.bool() {
                    desk.memory.power_cut(&mut random);
                }
                storm
                    .lock()
                    .unwrap()
                    .log
                    .push("the engine starts again".into());
                desk.restart();
            }
            _ => {
                for _ in 0..random.usize(0..12) {
                    let news = desk.cloud.news();
                    for id in news {
                        desk.engine().changed_there(Some(&id));
                    }
                    desk.round();
                }
            }
        }
    }
    desk.cloud.options.lock().unwrap().lost = 0;
    run(&mut desk);
    // Whatever was missed on the way is found by looking at everything, as every start and every hour do.
    desk.engine().try_again();
    run(&mut desk);
    let storm = storm.lock().unwrap();
    let (here, there) = (desk.here(), desk.cloud.items());
    let told = |what: String| {
        let log = storm.log.join("\n");
        format!("seed {seed}: {what}\n{log}\n{here:#?}\n{there:#?}")
    };
    let mut kept: HashSet<String> = HashSet::new();
    for (_, bytes) in desk.memory.all(Path::new("/")) {
        kept.extend(bytes.map(|bytes| String::from_utf8(bytes).unwrap()));
    }
    for id in desk.cloud.items().keys() {
        kept.extend(
            desk.cloud
                .bytes(id)
                .map(|bytes| String::from_utf8(bytes).unwrap()),
        );
    }
    for number in 1..=storm.written {
        let is = |token: &&String| {
            let digits = token
                .trim_start_matches('<')
                .trim_end_matches('>')
                .trim_end_matches('x');
            digits == number.to_string()
        };
        if !kept.iter().any(|token| is(&token)) && !storm.over.iter().any(|token| is(&token)) {
            return Err(told(format!("<{number}> is lost")));
        }
    }
    let (status, here) = (desk.status(), desk.here());
    let known: Vec<_> = desk
        .engine()
        .known()
        .entries()
        .values()
        .map(|e| (e.id.clone(), e.parent.clone(), e.here.clone()))
        .collect();
    compare(&mut desk).map_err(|what| told(format!("{what}\n{status:#?}\n{here:#?}\n{known:?}")))
}

/// Storms that once ended badly, out of some hundred thousand.
const FOUND: [u64; 18] = [
    109413, 109901, 117043, 125817, 125951, 127958, 128627, 233224, 236004, 236978, 239121, 331916,
    417278, 421349, 577643, 608256, 612970, 750482,
];

#[test]
fn nothing_is_lost_and_both_sides_agree() {
    let number = |name: &str, otherwise: u64| {
        std::env::var(name)
            .ok()
            .and_then(|text| text.parse().ok())
            .unwrap_or(otherwise)
    };
    let (first, count) = (number("STORM", 0), number("STORMS", 300));
    let mut bad = vec![];
    let found = FOUND.into_iter().filter(|_| count > 1);
    for seed in found.chain(first..first + count) {
        // The last line before a panic says which one to run again.
        println!("STORM={seed} STORMS=1");
        if let Err(told) = storm(seed) {
            bad.push(told);
        }
    }
    if let Some(told) = bad.first() {
        for told in &bad {
            println!("BAD {}", told.lines().next().unwrap_or_default());
        }
        panic!("{} of {count} went wrong. {told}", bad.len());
    }
}
