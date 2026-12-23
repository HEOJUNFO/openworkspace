//! The engine at work: one thread that decides and is the only one to change anything, and a few that carry bytes.
//! It sleeps until the system, Drive or the person says something, or until the time the engine named.

use crate::{
    carry::{Carrier, Job, Outcome},
    disk::Disk,
    drive::Drive,
    engine::{Engine, Options, Words},
    files::Files,
    folder::Unfit,
    known::{Happened, Known},
    remote::{Id, Remote},
    report::{Answer, State, Status, Trouble},
    watch::{Watch, watch},
};
use ows_client::{Api, live::Event};
use std::{
    any::Any,
    fs,
    panic::{self, AssertUnwindSafe},
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex, MutexGuard, PoisonError,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, RecvTimeoutError, Sender},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

/// How many files are on their way at once.
const AT_ONCE: usize = 4;
/// Everything is looked at once in this time, whatever was heard.
const EVERYTHING: Duration = Duration::from_secs(60 * 60);
/// The same where the system does not say what changes.
const UNWATCHED: Duration = Duration::from_secs(60);
/// What happens together is looked at together.
const TOGETHER: Duration = Duration::from_millis(300);
/// How often progress is shown.
const PROGRESS: Duration = Duration::from_millis(500);
/// How many things that happened are kept at hand.
const LATELY: usize = 50;

enum Order {
    Here(Option<Vec<PathBuf>>),
    There(Option<Id>),
    Done(Box<Outcome>),
    Keep(Id),
    Leave(Id),
    Pause(bool),
    Answer(Answer),
    TryAgain,
    MovedTo(PathBuf, Sender<bool>),
    Stop(Sender<Vec<Trouble>>),
    End,
    /// A thread that carries bytes met a fault of the program.
    Broken(Box<dyn Any + Send>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    pub id: Id,
    pub name: String,
}

/// What the interface shows.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shown {
    pub folder: PathBuf,
    /// The folders of Drive that are kept here.
    pub places: Vec<Place>,
    pub status: Status,
    /// How many files are on this computer alone.
    pub unsent: usize,
    /// The newest first.
    pub happened: Vec<Happened>,
}

/// The synced folder of one person. Ends when it is dropped, and waits until what it was at is written.
pub struct Sync {
    tell: Sender<Order>,
    halted: Arc<AtomicBool>,
    shown: Arc<Mutex<Shown>>,
    thread: Option<JoinHandle<()>>,
}

/// What a synced folder works with.
#[derive(Clone)]
pub struct Setting {
    pub files: Arc<dyn Files>,
    pub remote: Arc<dyn Remote>,
    /// The application's own folder for this account.
    pub data: PathBuf,
    pub words: Words,
}

fn clock() -> i64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since.map_or(0, |since| since.as_millis() as i64)
}
fn lock<T>(shared: &Mutex<T>) -> MutexGuard<'_, T> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Setting {
    /// The computer's disk and the workspace `api` is connected to.
    pub fn new(api: Api, data: PathBuf, words: Words) -> Self {
        Self {
            files: Arc::new(Disk::default()),
            remote: Arc::new(Drive::new(api)),
            data,
            words,
        }
    }
    fn options(self) -> Result<Options, Unfit> {
        fs::create_dir_all(&self.data).map_err(Unfit::Here)?;
        Ok(Options {
            files: self.files,
            remote: self.remote,
            known: Known::open(&self.data.join("sync.sqlite")).map_err(Unfit::Store)?,
            words: self.words,
            clock: Arc::new(clock),
        })
    }
    /// Goes on with the folder that was synced before. None where there is none.
    pub fn open(self, changed: impl Fn() + Send + 'static) -> Result<Option<Sync>, Unfit> {
        if !self.data.join("sync.sqlite").exists() {
            return Ok(None);
        }
        let engine = Engine::open(self.options()?).map_err(Unfit::Store)?;
        Ok(engine.map(|engine| Sync::start(engine, changed)))
    }
    /// Begins to sync a folder, with these folders of Drive in it. `merge` takes one that has files in it already.
    pub fn begin(
        self,
        folder: &Path,
        places: &[Id],
        merge: bool,
        changed: impl Fn() + Send + 'static,
    ) -> Result<Sync, Unfit> {
        let mut engine = Engine::found(self.options()?, folder, merge)?;
        for place in places {
            engine.keep(place).map_err(Unfit::Store)?;
        }
        Ok(Sync::start(engine, changed))
    }
}

impl Sync {
    /// `changed` is called whenever something else is to be shown, on the engine's thread.
    pub fn start(engine: Engine, changed: impl Fn() + Send + 'static) -> Self {
        let (tell, orders) = mpsc::channel();
        let shown = Arc::new(Mutex::new(Shown::default()));
        let halted = engine.carrier().halted;
        let run = Run {
            engine,
            orders,
            tell: tell.clone(),
            shown: shown.clone(),
            changed: Box::new(changed),
            watch: None,
            running: 0,
        };
        let thread = thread::Builder::new().name("sync".into());
        let thread = thread.spawn(move || run.live()).ok();
        Self {
            tell,
            halted,
            shown,
            thread,
        }
    }

    pub fn shown(&self) -> Shown {
        lock(&self.shown).clone()
    }
    /// Something happened in the workspace, as the live channel tells it.
    pub fn hear(&self, event: &Event) {
        let one = match event.kind.as_str() {
            "files.file.deleted" => None,
            kind if kind.starts_with("files.file.") || kind.starts_with("drive.file.") => {
                event.subject.as_deref()
            }
            "authorization.access.changed" | "authorization.protection.changed" => {
                event.data["resource"].as_str()
            }
            kind if kind.starts_with("drive.drive.") => None,
            _ => return,
        };
        self.changed_there(one);
    }
    /// An entry changed in Drive. None where something may have been missed.
    pub fn changed_there(&self, id: Option<&str>) {
        self.order(Order::There(id.map(Into::into)));
    }
    pub fn keep(&self, id: &str) {
        self.order(Order::Keep(id.into()));
    }
    pub fn leave(&self, id: &str) {
        self.order(Order::Leave(id.into()));
    }
    pub fn pause(&self, paused: bool) {
        self.halted.store(paused, Ordering::Relaxed);
        self.order(Order::Pause(paused));
    }
    pub fn answer(&self, answer: Answer) {
        self.order(Order::Answer(answer));
    }
    pub fn try_again(&self) {
        self.order(Order::TryAgain);
    }
    /// The person moved the folder there. The answer says whether it is the same one.
    pub fn moved_to(&self, folder: &Path) -> Receiver<bool> {
        let (tell, answer) = mpsc::channel();
        self.order(Order::MovedTo(folder.into(), tell));
        answer
    }
    /// Ends syncing for good and answers what is on this computer alone. The files stay.
    pub fn stop(self) -> Vec<Trouble> {
        self.halted.store(true, Ordering::Relaxed);
        let (tell, left) = mpsc::channel();
        self.order(Order::Stop(tell));
        left.recv().unwrap_or_default()
    }
    fn order(&self, order: Order) {
        // Where nobody hears it, the engine has ended.
        let _ = self.tell.send(order);
    }
}
impl Drop for Sync {
    fn drop(&mut self) {
        self.halted.store(true, Ordering::Relaxed);
        self.order(Order::End);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

struct Run {
    engine: Engine,
    orders: Receiver<Order>,
    tell: Sender<Order>,
    shown: Arc<Mutex<Shown>>,
    changed: Box<dyn Fn() + Send>,
    watch: Option<Watch>,
    running: usize,
}

/// The threads that carry bytes. They end when the jobs do.
struct Crew {
    jobs: Sender<Job>,
    threads: Vec<JoinHandle<()>>,
}
impl Crew {
    fn new(carrier: &Carrier, tell: &Sender<Order>) -> Self {
        let (jobs, taken) = mpsc::channel::<Job>();
        let taken = Arc::new(Mutex::new(taken));
        let one = |number| {
            let (carrier, taken, tell) = (carrier.clone(), taken.clone(), tell.clone());
            let thread = thread::Builder::new().name(format!("sync {number}"));
            thread.spawn(move || {
                loop {
                    let job = lock(&taken).recv();
                    let Ok(job) = job else { return };
                    let done = panic::catch_unwind(AssertUnwindSafe(|| carrier.run(job)));
                    let done = done.map_or_else(Order::Broken, |done| Order::Done(Box::new(done)));
                    if tell.send(done).is_err() {
                        return;
                    }
                }
            })
        };
        let threads = (0..AT_ONCE).filter_map(|number| one(number).ok());
        Self {
            threads: threads.collect(),
            jobs,
        }
    }
    fn end(self) {
        drop(self.jobs);
        for thread in self.threads {
            let _ = thread.join();
        }
    }
}

impl Run {
    fn live(mut self) {
        loop {
            let mut crew = Crew::new(&self.engine.carrier(), &self.tell);
            let ended = panic::catch_unwind(AssertUnwindSafe(|| self.run(&mut crew)));
            if ended.is_err() {
                // A fault of the program: it does not go on with something it does not understand.
                let mut shown = lock(&self.shown);
                (shown.status.state, shown.status.moving) = (State::Broken, vec![]);
                drop(shown);
                (self.changed)();
            }
            // What the others are at comes to its end first. After an order to end they stop at their next part.
            crew.end();
            let stopped = match ended {
                Ok(stopped) => {
                    for order in self.orders.try_iter() {
                        if let Order::Done(outcome) = order {
                            self.engine.finish(*outcome);
                        }
                    }
                    stopped
                }
                Err(_) => match self.wait_to_go_on() {
                    Ok(()) => {
                        // What both sides agreed on is on the disk.
                        let Ok(Some(engine)) = self.engine.again() else {
                            return;
                        };
                        (self.engine, self.running, self.watch) = (engine, 0, None);
                        continue;
                    }
                    Err(stopped) => stopped,
                },
            };
            if let Some(answer) = stopped {
                let _ = answer.send(self.engine.stop().unwrap_or_default());
            }
            return;
        }
    }

    /// Waits after a fault until the person says to try again. An error is the end, as in `hear`.
    fn wait_to_go_on(&self) -> Result<(), Option<Sender<Vec<Trouble>>>> {
        let mut again = false;
        while !again {
            // All that were given meanwhile are heard, so that no transfer of before is among those that follow.
            let orders = self.orders.recv().into_iter();
            for order in orders.chain(self.orders.try_iter()) {
                match order {
                    Order::TryAgain => again = true,
                    Order::Stop(answer) => return Err(Some(answer)),
                    Order::End => return Err(None),
                    _ => {}
                }
            }
        }
        Ok(())
    }

    /// Answers whom to tell what is left, where syncing ends for good.
    fn run(&mut self, crew: &mut Crew) -> Option<Sender<Vec<Trouble>>> {
        let mut crew_root = self.engine.root().to_owned();
        let mut whole = Instant::now();
        let mut plan = true;
        let mut wake = None;
        loop {
            if whole.elapsed() >= self.interval() {
                self.engine.look_at_everything();
                whole = Instant::now();
                plan = true;
            }
            if plan {
                let step = self.engine.step();
                self.listen();
                self.hand_out(crew);
                self.show();
                if step.again {
                    match self.hear_now() {
                        Ok(_) => continue,
                        Err(stop) => return stop,
                    }
                }
                wake = step.wake_ms;
            }
            let until_wake = wake.map(|wake| Duration::from_millis((wake - clock()).max(0) as u64));
            let mut wait = self.interval().saturating_sub(whole.elapsed());
            wait = wait.min(until_wake.unwrap_or(wait));
            if self.running > 0 {
                wait = wait.min(PROGRESS);
            }
            match self.orders.recv_timeout(wait) {
                Ok(order) => {
                    let quiet = matches!(order, Order::Done(_));
                    if let Err(stop) = self.hear(order) {
                        return stop;
                    }
                    if !quiet {
                        // A program that saves, or a folder that is copied, says many things in a row.
                        thread::sleep(TOGETHER);
                    }
                    if let Err(stop) = self.hear_now() {
                        return stop;
                    }
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return None,
            }
            if crew_root != self.engine.root() {
                // The person said where the folder is now.
                crew_root = self.engine.root().to_owned();
                std::mem::replace(crew, Crew::new(&self.engine.carrier(), &self.tell)).end();
            }
            self.hand_out(crew);
            let due = wake.is_some_and(|wake| wake <= clock());
            // While files are on their way everything is planned anew only when there is nothing left to hand out.
            plan = due || (!self.engine.queued() && (self.running == 0 || self.engine.has_news()));
            if !plan {
                self.show();
            }
        }
    }

    fn interval(&self) -> Duration {
        if self.watch.is_some() {
            EVERYTHING
        } else {
            UNWATCHED
        }
    }

    /// Watches the folder, and again after it was gone.
    fn listen(&mut self) {
        let gone = matches!(
            self.engine.status().state,
            State::Asking(crate::report::Question::FolderGone)
        );
        if gone {
            self.watch = None;
        } else if self.watch.is_none() {
            let tell = self.tell.clone();
            self.watch = watch(self.engine.root(), move |paths| {
                let _ = tell.send(Order::Here(paths));
            });
            if self.watch.is_some() {
                // What happened before it listened.
                self.engine.changed_here(None);
            }
        }
    }

    /// Everything that was said so far. An error is the end, with whom to tell what is left.
    fn hear_now(&mut self) -> Result<(), Option<Sender<Vec<Trouble>>>> {
        while let Ok(order) = self.orders.try_recv() {
            self.hear(order)?;
        }
        Ok(())
    }

    fn hear(&mut self, order: Order) -> Result<(), Option<Sender<Vec<Trouble>>>> {
        // Where the store cannot be written, the next step says so.
        let _ = match order {
            Order::Here(paths) => {
                self.engine.changed_here(paths.as_deref());
                Ok(())
            }
            Order::There(id) => {
                self.engine.changed_there(id.as_deref());
                Ok(())
            }
            Order::Done(outcome) => {
                self.running -= 1;
                self.engine.finish(*outcome);
                Ok(())
            }
            Order::Keep(id) => self.engine.keep(&id),
            Order::Leave(id) => self.engine.leave(&id),
            Order::Pause(paused) => {
                self.engine.look_at_everything();
                self.engine.pause(paused)
            }
            Order::Answer(answer) => self.engine.answer(answer),
            Order::TryAgain => {
                self.engine.try_again();
                Ok(())
            }
            Order::MovedTo(folder, answer) => {
                self.watch = None;
                self.engine.moved_to(&folder).map(|same| {
                    let _ = answer.send(same);
                })
            }
            Order::Stop(answer) => return Err(Some(answer)),
            Order::End => return Err(None),
            Order::Broken(fault) => panic::resume_unwind(fault),
        };
        Ok(())
    }

    fn hand_out(&mut self, crew: &Crew) {
        while self.running < AT_ONCE
            && let Some(job) = self.engine.next_job()
        {
            self.running += 1;
            let _ = crew.jobs.send(job);
        }
    }

    fn show(&self) {
        let places = self.engine.places().iter().map(|id| Place {
            id: id.clone(),
            name: self.engine.name_of(id),
        });
        let now = Shown {
            folder: self.engine.root().to_owned(),
            places: places.collect(),
            status: self.engine.status(),
            unsent: self.engine.unsent(),
            happened: self.engine.known().history(LATELY),
        };
        let mut shown = lock(&self.shown);
        if *shown != now {
            *shown = now;
            drop(shown);
            (self.changed)();
        }
    }
}
