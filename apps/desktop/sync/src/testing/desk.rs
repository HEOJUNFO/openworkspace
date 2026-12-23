//! A computer with a synced folder, without threads: what happens on it happens when a test says so.

use super::{
    Fuse,
    cloud::Cloud,
    memory::{Memory, Shared},
};
use crate::{
    engine::{Engine, Options, Words},
    known::Known,
    names::System,
    remote::{Id, MINE},
    report::{Answer, State, Status},
    tree::on_disk,
};
use std::{
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicI64, Ordering},
    },
};

pub const ROOT: &str = "/Open Workspace";

pub struct Desk {
    pub cloud: Arc<Cloud>,
    pub memory: Arc<Memory>,
    pub fuse: Arc<Fuse>,
    pub clock: Arc<AtomicI64>,
    engine: Option<Engine>,
    rounds: usize,
}

pub fn words() -> Words {
    Words {
        my_files: "My files".into(),
        conflict: " (Ada's conflicted copy {date})".into(),
        copy: " (Ada's copy {date})".into(),
    }
}

impl Desk {
    /// With "My files" kept in the folder.
    pub fn new(system: System, seed: u64) -> Self {
        let mut desk = Self::empty(system, seed);
        desk.engine().keep(MINE).expect("the store is there");
        desk
    }
    pub fn empty(system: System, seed: u64) -> Self {
        let fuse = Arc::new(Fuse::new());
        let mut desk = Self {
            cloud: Arc::new(Cloud::new(fuse.clone(), seed)),
            memory: Arc::new(Memory::new(system, fuse.clone())),
            fuse,
            // About noon almost everywhere, so that every zone has the same date.
            clock: Arc::new(AtomicI64::new(1_699_956_800_000)),
            engine: None,
            rounds: 0,
        };
        let options = desk.options(Known::in_memory());
        desk.engine =
            Some(Engine::found(options, Path::new(ROOT), false).expect("an empty folder"));
        desk
    }
    fn options(&self, known: Known) -> Options {
        let (clock, fuse) = (self.clock.clone(), self.fuse.clone());
        Options {
            files: Arc::new(Shared(self.memory.clone())),
            remote: self.cloud.clone(),
            known: known.ending_at(Arc::new(move || fuse.burn())),
            words: words(),
            clock: Arc::new(move || clock.load(Ordering::SeqCst)),
        }
    }
    pub fn engine(&mut self) -> &mut Engine {
        self.engine.as_mut().expect("it is started")
    }

    /// Ends the engine wherever it is, and starts it again.
    pub fn restart(&mut self) {
        self.fuse.renew();
        let known = self.engine.take().expect("it is started").into_known();
        let options = self.options(known.again());
        self.engine = Some(Engine::open(options).expect("a folder was chosen"));
    }

    /// Tells the engine what changed, as the system's watch and the live channel do.
    pub fn hear(&mut self, paths: &[&str]) {
        let paths: Vec<PathBuf> = paths.iter().map(|path| self.path(path)).collect();
        let news = self.cloud.news();
        self.engine().changed_here(Some(&paths));
        for id in news {
            self.engine().changed_there(Some(&id));
        }
    }
    pub fn path(&self, inner: &str) -> PathBuf {
        on_disk(Path::new(ROOT), inner)
    }

    /// One round: a step, and one job after it or, every other time, all of them.
    pub fn round(&mut self) -> bool {
        self.rounds += 1;
        let every = self.rounds % 2 == 0;
        let engine = self.engine();
        let step = engine.step();
        let mut more = step.again;
        while let Some(job) = engine.next_job() {
            more = true;
            let outcome = engine.carrier().run(job);
            engine.finish(outcome);
            if !every {
                break;
            }
        }
        if !more && let Some(wake) = step.wake_ms {
            self.clock.fetch_max(wake, Ordering::SeqCst);
        }
        more || step.wake_ms.is_some()
    }

    /// Goes on until nothing is left to do, and lets time pass where the engine waits for it.
    pub fn run(&mut self) -> Status {
        let until = self.clock.load(Ordering::SeqCst) + 3_600_000;
        for _ in 0..2_000 {
            let news = self.cloud.news();
            for id in news {
                self.engine().changed_there(Some(&id));
            }
            if self.fuse.is_blown() || !self.round() || self.clock.load(Ordering::SeqCst) > until {
                return self.status();
            }
        }
        panic!("it does not come to an end: {:#?}", self.status());
    }
    /// The same, saying yes to every question.
    pub fn run_through(&mut self) -> Status {
        loop {
            let status = self.run();
            if !matches!(status.state, State::Asking(_)) {
                return status;
            }
            self.engine()
                .answer(Answer::Go)
                .expect("the store is there");
        }
    }
    pub fn status(&mut self) -> Status {
        self.engine().status()
    }

    // The person at the computer.

    pub fn save(&mut self, path: &str, bytes: &str) {
        let at = self.path(path);
        self.memory
            .save(&at, bytes.as_bytes())
            .expect("it can be written");
        self.hear(&[path]);
    }
    pub fn make_folder(&mut self, path: &str) {
        self.memory
            .folder(&self.path(path))
            .expect("it can be made");
        self.hear(&[path]);
    }
    pub fn rename(&mut self, from: &str, to: &str) {
        let (old, new) = (self.path(from), self.path(to));
        self.memory.rename(&old, &new).expect("it can be renamed");
        self.hear(&[from, to]);
    }
    pub fn delete(&mut self, path: &str) {
        self.memory
            .delete(&self.path(path))
            .expect("it can be removed");
        self.hear(&[path]);
    }

    /// Everything in the synced folder, but for what the engine itself needs. A folder's name ends in `/`.
    pub fn here(&self) -> Vec<String> {
        let all = self.memory.all(Path::new(ROOT)).into_iter();
        let ours = all.filter(|(path, _)| !path.starts_with(crate::names::HOLD));
        ours.map(|(path, bytes)| match bytes {
            Some(bytes) => format!("{path}={}", String::from_utf8_lossy(&bytes)),
            None => format!("{path}/"),
        })
        .collect()
    }
    pub fn text(&self, path: &str) -> Option<String> {
        let bytes = self.memory.bytes(&self.path(path))?;
        Some(String::from_utf8_lossy(&bytes).into_owned())
    }
    /// The entry of Drive at a path below "My files", if nobody moved it to Trash.
    pub fn there(&self, path: &str) -> Option<Id> {
        let items = self.cloud.items();
        let mut at = MINE.to_owned();
        for name in path.split('/') {
            let mut found = items.iter().filter(|(_, item)| {
                item.parent == at && item.name == name && !item.trashed && !item.hidden
            });
            at = found.next()?.0.clone();
        }
        Some(at)
    }
}
