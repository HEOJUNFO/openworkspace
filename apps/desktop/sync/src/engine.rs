//! The engine: it looks at both sides, plans, and carries the plan out. It has no thread and no clock of its own, and
//! nothing in it depends on when it is called: a call that comes too often finds nothing to do, and one that comes
//! after a break at any step finds out from both sides what is left to do.
//!
//! `step` does what takes a moment and lines up the jobs that take longer. Whoever drives the engine runs those with a
//! `Carrier` (`run.rs`) and hands each outcome back to `finish`.

use crate::{
    act::Next,
    carry::{Carrier, Job, Outcome, lock},
    files::{Files, Kind, Seen},
    folder::write_mark,
    known::{Agreed, Fault, Folder, Going, Happened, Known, TOP, What},
    link::DocumentLink,
    names::HOLD,
    plan::{Facts, Patience, Plan, plan},
    remote::{Entry, Id, MINE, Remote, Sort},
    report::{Answer, Question, State, Status, Trouble, Weight},
    tree::{Found, Inner, Node, Nodes, Tree, identify, on_disk},
    view::View,
};
use ows_client::CallError;
use std::{
    cell::RefCell,
    collections::{BTreeSet, HashMap, HashSet, VecDeque},
    io,
    path::{Path, PathBuf},
    sync::Arc,
};

/// Milliseconds since 1970.
pub type Clock = Arc<dyn Fn() -> i64 + Send + Sync>;

/// How often a synced folder that is not there is looked for.
const FOLDER_AGAIN_MS: i64 = 10_000;
/// More entries than this that changed in Drive are read as a whole.
const SINGLE_READS: usize = 20;

/// The words that become names of files and folders, in the person's language.
#[derive(Clone, Debug)]
pub struct Words {
    /// The person's own Drive, as a folder.
    pub my_files: String,
    /// What a copy after a conflict adds to its name: ` (Ada's conflicted copy {date})`.
    pub conflict: String,
    /// The same for a changed file that can only be read in Drive: ` (Ada's copy {date})`.
    pub copy: String,
}

pub struct Engine {
    pub(crate) files: Arc<dyn Files>,
    pub(crate) remote: Arc<dyn Remote>,
    pub(crate) carrier: Carrier,
    pub(crate) root: PathBuf,
    pub(crate) mark: String,
    pub(crate) known: Known,
    pub(crate) words: Words,
    pub(crate) clock: Clock,
    pub(crate) places: Vec<Id>,
    pub(crate) my_files: String,
    paused: bool,

    pub(crate) tree: Tree,
    /// Where the folders both agreed on were at the last look.
    pub(crate) folders: HashMap<Id, Inner>,
    /// What to look at again here: everything at first.
    dirty: Option<BTreeSet<Inner>>,
    /// Drive's entries, as they were last read.
    pub(crate) all: HashMap<Id, Entry>,
    /// Which of them to read again: everything at first, and whenever something may have been missed.
    stale: Option<BTreeSet<Id>>,
    pub(crate) hashes: HashMap<Known2, String>,
    pub(crate) patience: Patience,
    pub(crate) later: HashMap<String, Later>,
    busy: HashSet<String>,
    queue: VecDeque<Job>,
    /// Uploads that began, by the id or the path of what they carry.
    pub(crate) going: HashMap<String, Going>,
    pub(crate) agreed_to_go: HashSet<Id>,
    pub(crate) not_shifted: HashSet<Id>,
    /// The largest file the workspace takes, once it refused one.
    pub(crate) largest: Option<u64>,
    /// When to look at what a break may have left. None once nothing is left.
    pub(crate) mend_at: Option<i64>,
    /// What a break left and could not be mended yet. Nothing else happens to these.
    pub(crate) unmended: HashSet<Id>,

    state: State,
    question: Option<Question>,
    asked: Vec<Id>,
    troubles: Vec<Trouble>,
    waiting: usize,
}

/// What a hash is of: a file the system tells from others by what it is, or else by its path.
pub(crate) type Known2 = (Option<Inner>, Seen);
pub(crate) fn hashed(path: &str, seen: &Seen) -> Known2 {
    (seen.identity.is_none().then(|| path.to_owned()), *seen)
}

/// Something that did not go. It is tried again at a time, or once something about it changed.
pub(crate) struct Later {
    pub until: i64,
    pub tries: u32,
    pub trouble: Trouble,
    pub here: Option<Seen>,
    pub there: Option<Entry>,
}

/// When to call `step` again, without anything happening before.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Step {
    /// At once: this step made another one possible.
    pub again: bool,
    pub wake_ms: Option<i64>,
}

pub struct Options {
    pub files: Arc<dyn Files>,
    pub remote: Arc<dyn Remote>,
    pub known: Known,
    pub words: Words,
    pub clock: Clock,
}

impl Engine {
    /// Goes on with the folder that was synced before. None where there is none.
    pub fn open(options: Options) -> Result<Option<Self>, Fault> {
        let Options {
            files,
            remote,
            known,
            words,
            clock,
        } = options;
        let Some(folder) = known.setting::<Folder>("folder")? else {
            return Ok(None);
        };
        let root = PathBuf::from(folder.path);
        Ok(Some(Self {
            carrier: Carrier::new(files.clone(), remote.clone(), root.clone()),
            files,
            remote,
            tree: Tree::new(root.clone()),
            root,
            mark: folder.mark,
            places: known.setting("places")?.unwrap_or_default(),
            my_files: known
                .setting("my files")?
                .unwrap_or_else(|| words.my_files.clone()),
            paused: known.setting("paused")?.unwrap_or_default(),
            agreed_to_go: known.setting("agreed to go")?.unwrap_or_default(),
            going: known.goings()?,
            folders: HashMap::new(),
            known,
            words,
            clock,
            dirty: None,
            all: HashMap::new(),
            stale: None,
            hashes: HashMap::new(),
            patience: Patience::default(),
            later: HashMap::new(),
            busy: HashSet::new(),
            queue: VecDeque::new(),
            not_shifted: HashSet::new(),
            largest: None,
            mend_at: Some(0),
            unmended: HashSet::new(),
            state: State::default(),
            question: None,
            asked: vec![],
            troubles: vec![],
            waiting: 0,
        }))
    }

    pub fn carrier(&self) -> Carrier {
        self.carrier.clone()
    }
    pub fn root(&self) -> &Path {
        &self.root
    }
    pub fn places(&self) -> &[Id] {
        &self.places
    }
    /// What an entry is called in Drive, as far as that is known.
    pub fn name_of(&self, id: &str) -> String {
        if id == MINE {
            return self.my_files.clone();
        }
        let there = self.all.get(id).map(|entry| &entry.name);
        let here = || self.known.entries().get(id).map(|entry| &entry.name);
        there.or_else(here).cloned().unwrap_or_default()
    }
    pub fn known(&self) -> &Known {
        &self.known
    }
    /// Forgets everything but the store, as the end of the client and its next start do.
    pub fn again(self) -> Result<Option<Self>, Fault> {
        let halted = self.carrier.halted;
        let engine = Self::open(Options {
            files: self.files,
            remote: self.remote,
            known: self.known.again()?,
            words: self.words,
            clock: self.clock,
        })?;
        Ok(engine.map(|mut engine| {
            engine.carrier.halted = halted;
            engine
        }))
    }
    pub(crate) fn now(&self) -> i64 {
        (self.clock)()
    }

    // What the person chooses.

    pub fn keep(&mut self, id: &str) -> Result<(), Fault> {
        if !self.places.iter().any(|place| place == id) {
            let mut places = self.places.clone();
            places.push(id.to_owned());
            self.known.set("places", &places)?;
            self.places = places;
        }
        // What went away with it before is wanted again.
        self.agreed_to_go.clear();
        self.known.set("agreed to go", &self.agreed_to_go)
    }

    /// Stops keeping a folder here. What is in Drive goes to this computer's trash; what is not stays until it is.
    pub fn leave(&mut self, id: &str) -> Result<(), Fault> {
        let places: Vec<Id> = self.places.iter().filter(|p| *p != id).cloned().collect();
        self.known.set("places", &places)?;
        self.places = places;
        let mut goes = vec![id.to_owned()];
        let mut at = 0;
        while at < goes.len() {
            let inside = self.known.entries().values();
            let inside: Vec<Id> = inside
                .filter(|entry| entry.parent == goes[at])
                .map(|entry| entry.id.clone())
                .collect();
            goes.extend(inside);
            at += 1;
        }
        self.agree_to_go(goes)
    }
    fn agree_to_go(&mut self, ids: Vec<Id>) -> Result<(), Fault> {
        self.agreed_to_go.extend(ids);
        self.known.set("agreed to go", &self.agreed_to_go)
    }

    pub fn pause(&mut self, paused: bool) -> Result<(), Fault> {
        self.known.set("paused", &paused)?;
        self.paused = paused;
        Ok(())
    }

    pub fn answer(&mut self, answer: Answer) -> Result<(), Fault> {
        let asked = std::mem::take(&mut self.asked);
        match (self.question.take(), answer) {
            (Some(Question::PlaceGoneHere { id, .. }), answer) => {
                self.known.forget(&asked)?;
                if answer == Answer::Go {
                    let places: Vec<Id> =
                        self.places.iter().filter(|p| **p != id).cloned().collect();
                    self.known.set("places", &places)?;
                    self.places = places;
                }
            }
            (Some(Question::FolderGone), Answer::Back) => {
                let made = match self.files.make_folder(&self.root) {
                    Err(error) if error.kind() != io::ErrorKind::AlreadyExists => Err(error),
                    _ => write_mark(self.files.as_ref(), &self.root),
                };
                let Ok(mark) = made else { return Ok(()) };
                // Nothing of it is here any more, and that is no wish to remove it from Drive.
                self.known.forget(&[TOP.to_owned()])?;
                self.set_folder(mark)?;
            }
            (Some(Question::FolderGone) | None, _) => {}
            (Some(_), Answer::Go) => self.agree_to_go(asked)?,
            (Some(_), Answer::Back) => self.known.forget(&asked)?,
        }
        self.look_at_everything();
        Ok(())
    }
    /// Tries everything again that did not go, now.
    pub fn try_again(&mut self) {
        self.later.clear();
        self.mend_at = self.mend_at.map(|_| 0);
        self.not_shifted.clear();
        self.largest = None;
        self.look_at_everything();
    }

    // What happens.

    pub fn look_at_everything(&mut self) {
        self.dirty = None;
        self.stale = None;
    }
    /// Something happened at these paths of the disk. None where the system lost count.
    pub fn changed_here(&mut self, paths: Option<&[PathBuf]>) {
        let Some(paths) = paths else {
            self.dirty = None;
            return;
        };
        for path in paths {
            let Ok(inner) = path.strip_prefix(&self.root) else {
                continue;
            };
            let names: Option<Vec<&str>> = inner
                .components()
                .map(|name| name.as_os_str().to_str())
                .collect();
            match names {
                Some(names) if names.first() == Some(&HOLD) => {}
                Some(names) => self.touched(&names.join("/")),
                None => self.dirty = None,
            }
        }
    }
    pub(crate) fn touched(&mut self, path: &str) {
        if let Some(dirty) = &mut self.dirty {
            dirty.insert(path.to_owned());
        }
    }
    /// An entry changed in Drive. None where it may be any, or more than one.
    pub fn changed_there(&mut self, id: Option<&str>) {
        match (id, &mut self.stale) {
            (Some(id), Some(stale)) => drop(stale.insert(id.to_owned())),
            (None, _) => self.stale = None,
            _ => {}
        }
    }

    /// Whether `step` would do anything that `finish` does not.
    pub fn has_news(&self) -> bool {
        let none = |news: &Option<BTreeSet<String>>| news.as_ref().is_some_and(BTreeSet::is_empty);
        !(none(&self.dirty) && none(&self.stale))
    }

    // One step.

    pub fn step(&mut self) -> Step {
        match self.stepped() {
            Ok(step) => step,
            Err(stop) => {
                self.queue.clear();
                self.state = stop.0;
                stop.1
            }
        }
    }

    fn stepped(&mut self) -> Result<Step, Stop> {
        if self.paused {
            return Err(Stop::at(State::Paused));
        }
        if !self.folder_is_there() {
            self.question = Some(Question::FolderGone);
            self.asked.clear();
            self.dirty = None;
            let state = State::Asking(Question::FolderGone);
            return Err(Stop(state, self.wake_in(FOLDER_AGAIN_MS)));
        }
        if self.mend_at.is_some_and(|at| at <= self.now()) {
            self.mend_at = None;
            self.mend()?;
        }
        self.read_drive()?;
        self.read_here();
        self.plan_and_act()
    }

    fn wake_in(&self, wait: i64) -> Step {
        Step {
            again: false,
            wake_ms: Some(self.now() + wait),
        }
    }

    fn read_drive(&mut self) -> Result<(), Stop> {
        if self
            .stale
            .as_ref()
            .is_some_and(|stale| stale.len() > SINGLE_READS)
        {
            self.stale = None;
        }
        if let Some(stale) = &self.stale {
            for id in stale.clone() {
                let entry = self.remote.one(&id).map_err(|error| self.broken(error))?;
                let whole = match entry {
                    Some(entry) => {
                        // A folder brings entries that no event names, and one in an unknown folder brings that one.
                        let known = self.all.get(&id);
                        let stranger = entry
                            .parent
                            .as_ref()
                            .is_some_and(|parent| parent != MINE && !self.all.contains_key(parent));
                        let folder = entry.sort == Sort::Folder
                            && known.is_none_or(|known| {
                                (known.trashed, &known.parent, known.rights)
                                    != (entry.trashed, &entry.parent, entry.rights)
                            });
                        self.all.insert(id.clone(), entry);
                        stranger || folder
                    }
                    None => self
                        .all
                        .remove(&id)
                        .is_some_and(|gone| gone.sort == Sort::Folder),
                };
                if whole {
                    self.stale = None;
                    break;
                }
                if let Some(stale) = &mut self.stale {
                    stale.remove(&id);
                }
            }
        }
        if self.stale.is_none() {
            let entries = self.remote.list().map_err(|error| self.broken(error))?;
            self.all = entries
                .into_iter()
                .map(|entry| (entry.id.clone(), entry))
                .collect();
            self.stale = Some(BTreeSet::new());
        }
        Ok(())
    }

    /// Why Drive cannot be asked now. Whatever was on its way there may have arrived or not, so all of it is read
    /// again before anything else is done.
    pub(crate) fn broken(&mut self, error: CallError) -> Stop {
        self.stale = None;
        let state = match error {
            CallError::SignedOut => return Stop::at(State::SignedOut),
            CallError::Offline => State::Offline,
            error => State::Stuck(error.to_string()),
        };
        Stop(state, self.wake_in(30_000))
    }

    fn read_here(&mut self) {
        match self.dirty.take() {
            Some(changed) => self.tree.look_again(self.files.as_ref(), &changed),
            None => self.tree.walk(self.files.as_ref()),
        }
        self.dirty = Some(BTreeSet::new());
    }

    fn plan_and_act(&mut self) -> Result<Step, Stop> {
        let nodes = self.tree.nodes();
        let (address, files, root) = (self.remote.address(), self.files.clone(), self.root.clone());
        // What new files with the ending of a link stand for. Each is read once.
        let links: RefCell<HashMap<Inner, Option<Id>>> = RefCell::default();
        let link_at = |node: &Node| {
            let mut links = links.borrow_mut();
            let read = || {
                let mut bytes = vec![];
                let mut file = files.read(&on_disk(&root, &node.path)).ok()?;
                io::Read::read_to_end(&mut file, &mut bytes).ok()?;
                let link = DocumentLink::read(&bytes)?;
                (link.address == address).then_some(link.file)
            };
            links.entry(node.path.clone()).or_insert_with(read).clone()
        };
        let found = identify(self.known.entries(), &nodes, link_at);
        let folders = found.node_of.iter();
        self.folders = folders
            .map(|(id, at)| (id.clone(), &nodes.all[*at]))
            .filter(|(_, node)| node.seen.kind == Kind::Folder)
            .map(|(id, node)| (id, node.path.clone()))
            .collect();
        self.tidy_later(&nodes, &found);
        self.tidy_going(&nodes, &found)?;
        let now = self.now();
        let plan = {
            let hash = |node: &Node| self.hashes.get(&hashed(&node.path, &node.seen)).cloned();
            let busy = |key: &str| {
                self.busy.contains(key)
                    || self.unmended.contains(key)
                    || self.later.get(key).is_some_and(|later| later.until > now)
            };
            let becoming = self.going.values().filter(|going| going.is_new());
            let becoming = becoming.map(|going| going.sending.file.clone()).collect();
            let system = self.files.system();
            let view = View::new(&self.all, &self.places, &self.my_files, system);
            let facts = Facts {
                system,
                now,
                known: self.known.entries(),
                nodes: &nodes,
                found: &found,
                view: &view,
                unread: self.tree.unread(),
                hash: &hash,
                links: &|node| link_at(node).is_some(),
                becoming: &becoming,
                sent: &|id| self.going.contains_key(id),
                busy: &busy,
                agreed_to_go: &self.agreed_to_go,
                not_shifted: &self.not_shifted,
            };
            plan(&facts, &mut self.patience)
        };
        let Plan {
            acts,
            mut troubles,
            question,
            asked,
            wake_ms,
            waiting,
            held,
        } = plan;
        for path in self.tree.unread() {
            troubles.push(Trouble {
                path: path.clone(),
                id: None,
                why: crate::report::Why::Denied,
            });
        }
        troubles.extend(self.tree.unnamed().map(|path| Trouble {
            path,
            id: None,
            why: crate::report::Why::NoName,
        }));
        self.troubles = troubles;
        self.waiting = waiting;
        self.question = question;
        self.asked = asked;
        if let Some(question) = &self.question {
            return Err(Stop::at(State::Asking(question.clone())));
        }

        self.queue.clear();
        let mut again = false;
        for act in acts {
            let next = self.act(act, &nodes, &found)?;
            again |= matches!(next, Next::Again | Next::Anew);
            if next == Next::Anew {
                break;
            }
        }
        let resting = wake_ms.is_some();
        // Small files first: they are what people wait for.
        self.queue.make_contiguous().sort_by_key(Job::size);
        self.agreed_to_go
            .retain(|id| self.known.entries().contains_key(id));
        let retry = self.later.values().map(|later| later.until);
        let unread = (!self.tree.unread().is_empty()).then(|| now + 30_000);
        let wake_ms = retry
            .chain(wake_ms)
            .chain(self.mend_at)
            .chain(unread)
            .filter(|at| *at > now)
            .min();
        let moving = !self.queue.is_empty() || !self.busy.is_empty();
        self.state = if again || moving || resting {
            State::Working
        } else {
            self.tidy_coming()?;
            self.tell_of(held);
            State::Even
        };
        Ok(Step { again, wake_ms })
    }

    /// Nothing moves any more, and these did not go. Where their folder is told of, that says it.
    fn tell_of(&mut self, held: Vec<Inner>) {
        for path in held {
            let is_told = |told: &Trouble| Path::new(&path).starts_with(&told.path);
            if !self.troubles.iter().any(is_told) {
                self.troubles.push(Trouble {
                    path,
                    id: None,
                    why: crate::report::Why::PlaceGone,
                });
            }
        }
    }

    /// Removes the beginnings of files that nobody waits for any more.
    fn tidy_coming(&mut self) -> Result<(), Stop> {
        for coming in self.known.comings()? {
            if coming.placing.is_none() && !self.later.contains_key(&coming.id) {
                let _ = self.files.remove(&self.carrier.hold(&coming.name));
                self.known.came(&coming.id)?;
            }
        }
        Ok(())
    }

    /// Forgets what did not go where something about it changed.
    fn tidy_later(&mut self, nodes: &Nodes, found: &Found) {
        let paths: HashMap<&str, &Seen> = nodes
            .all
            .iter()
            .map(|node| (node.path.as_str(), &node.seen))
            .collect();
        let (all, known) = (&self.all, self.known.entries());
        self.later.retain(|key, later| {
            if self.unmended.contains(key) {
                return true;
            }
            let here = match found.node_of.get(key) {
                Some(at) => Some(&nodes.all[*at].seen),
                None => paths.get(key.as_str()).copied(),
            };
            let still = here.is_some() || all.contains_key(key) || known.contains_key(key);
            still && here == later.here.as_ref() && all.get(key) == later.there.as_ref()
        });
    }

    /// Gives up uploads whose file is no longer the one that was sent. What did arrive comes here as any other file.
    fn tidy_going(&mut self, nodes: &Nodes, found: &Found) -> Result<(), Stop> {
        let fresh: HashSet<&str> = nodes
            .all
            .iter()
            .enumerate()
            .filter(|(at, _)| !found.id_of.contains_key(at))
            .map(|(_, node)| node.path.as_str())
            .collect();
        let entries = self.known.entries();
        let over = |(key, going): (&String, &Going)| {
            let wanted = if going.is_new() {
                fresh.contains(key.as_str())
            } else {
                entries.contains_key(key)
            };
            (!wanted && !self.busy.contains(key)).then(|| key.clone())
        };
        let over: Vec<String> = self.going.iter().filter_map(over).collect();
        for key in over {
            self.gone_with(&key)?;
        }
        Ok(())
    }

    pub fn status(&self) -> Status {
        let moving = lock(&self.carrier.moving).values().cloned().collect();
        let mut troubles = self.troubles.clone();
        troubles.extend(self.later.values().map(|later| later.trouble.clone()));
        troubles.sort_by(|one, other| {
            (one.why.weight(), &one.path).cmp(&(other.why.weight(), &other.path))
        });
        troubles.dedup();
        let entries = self.known.entries().values();
        Status {
            state: self.state.clone(),
            moving,
            waiting: self.waiting,
            files: entries
                .filter(|entry| entry.sort != crate::known::Kind::Folder)
                .count(),
            troubles,
        }
    }

    /// Whether anything is on this computer alone.
    pub fn unsent(&self) -> usize {
        let troubles = self.status().troubles;
        let alone = troubles.iter();
        self.waiting
            + alone
                .filter(|trouble| trouble.id.is_none() && trouble.why.weight() == Weight::Attention)
                .count()
    }

    // Jobs.

    pub(crate) fn line_up(&mut self, job: Job) {
        self.queue.push_back(job);
    }
    /// The same job goes on before any other.
    pub(crate) fn go_on_with(&mut self, job: Job) {
        self.queue.push_front(job);
    }
    pub fn next_job(&mut self) -> Option<Job> {
        let job = self.queue.pop_front()?;
        // Written before the first byte, so that whatever is in the folder for arriving files has a reason.
        if let Job::Take { entry, name, .. } = &job {
            let coming = crate::known::Coming {
                id: entry.id.clone(),
                revision: entry.revision,
                name: name.clone(),
                placing: None,
            };
            if let Err(fault) = self.known.comes(&coming) {
                self.state = State::Stuck(fault.to_string());
                return None;
            }
        }
        self.busy.insert(job.key().to_owned());
        Some(job)
    }
    pub fn queued(&self) -> bool {
        !self.queue.is_empty()
    }

    /// Takes over what came of a job.
    pub fn finish(&mut self, outcome: Outcome) {
        let job = match &outcome {
            Outcome::Examined { path, .. } => path.clone(),
            Outcome::Took { job, .. }
            | Outcome::Equal { job, .. }
            | Outcome::Gave { job, .. }
            | Outcome::Began { job, .. }
            | Outcome::Overtaken { job, .. }
            | Outcome::Failed { job, .. } => job.key().to_owned(),
        };
        self.busy.remove(&job);
        if let Err(stop) = self.settle(outcome) {
            self.queue.clear();
            self.state = stop.0;
        }
    }

    pub(crate) fn note(&mut self, what: What, name: &str) -> Result<(), Fault> {
        let at_ms = self.now();
        self.known.happened(&Happened {
            at_ms,
            what,
            name: name.to_owned(),
        })
    }
    pub(crate) fn agree(&mut self, entry: Agreed) -> Result<(), Stop> {
        Ok(self.known.agree(entry)?)
    }
}

/// Why nothing goes on, and when to look again.
pub(crate) struct Stop(pub State, pub Step);
impl Stop {
    pub(crate) fn at(state: State) -> Self {
        Self(state, Step::default())
    }
}
impl From<Fault> for Stop {
    fn from(fault: Fault) -> Self {
        // The store is what everything else rests on. The next step tries again.
        Self::at(State::Stuck(fault.to_string()))
    }
}
