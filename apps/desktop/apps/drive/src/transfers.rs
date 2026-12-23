//! Files on their way between the computer and the workspace, and the panel that shows them. It knows no Drive: a job
//! is a name, a size and the work itself, so that whatever moves files, such as a folder that is kept in step, can
//! hand its jobs in here and be seen, paused and stopped the same way.

use gpui::{Context, EventEmitter, Task};
use ows_ui::{Answer, work};
use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering::Relaxed},
    },
    time::Duration,
};

/// How many files are on their way at once. The others wait their turn.
const AT_ONCE: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Way {
    Up,
    Down,
}

#[derive(Clone, Debug, PartialEq)]
pub enum State {
    Waiting,
    Going,
    Done,
    Failed(ows_ui::CallError),
    Stopped,
}
impl State {
    pub fn is_over(&self) -> bool {
        !matches!(self, Self::Waiting | Self::Going)
    }
}

/// What a finished job left: a file of the workspace, or one on the computer.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Made {
    pub file: Option<String>,
    pub path: Option<PathBuf>,
}

/// The way of a job to say how far it is, and to hear whether it goes on. While it is paused the call does not return.
#[derive(Clone, Default)]
pub struct Progress(Arc<Told>);
#[derive(Default)]
struct Told {
    had: AtomicU64,
    total: AtomicU64,
    paused: AtomicBool,
    stopped: AtomicBool,
}
impl Progress {
    /// Whether to go on.
    pub fn at(&self, had: u64, total: u64) -> bool {
        self.0.had.store(had, Relaxed);
        self.0.total.store(total, Relaxed);
        while self.0.paused.load(Relaxed) && !self.0.stopped.load(Relaxed) {
            std::thread::sleep(Duration::from_millis(100));
        }
        !self.0.stopped.load(Relaxed)
    }
}

/// The work of a job, on a thread of its own. It answers none where it was stopped.
pub type Work = Arc<dyn Fn(ows_client::Api, Progress) -> Answer<Option<Made>> + Send + Sync>;

#[derive(Clone)]
pub struct Job {
    pub way: Way,
    pub name: String,
    pub bytes: u64,
    pub work: Work,
}

pub struct Transfer {
    pub id: usize,
    pub job: Job,
    pub state: State,
    pub made: Made,
    progress: Progress,
}
impl Transfer {
    pub fn had(&self) -> u64 {
        self.progress.0.had.load(Relaxed)
    }
    pub fn total(&self) -> u64 {
        self.progress.0.total.load(Relaxed).max(self.job.bytes)
    }
    pub fn is_paused(&self) -> bool {
        !self.state.is_over() && self.progress.0.paused.load(Relaxed)
    }
    /// How much of it is done, out of one.
    pub fn part(&self) -> f32 {
        if self.state == State::Done {
            1.
        } else if self.total() == 0 {
            0.
        } else {
            (self.had() as f64 / self.total() as f64).min(1.) as f32
        }
    }
}

/// Said when a job is over: how many files went, and which way.
pub struct Over {
    pub id: usize,
}

#[derive(Default)]
pub struct Transfers {
    pub list: Vec<Transfer>,
    pub shown: bool,
    pub folded: bool,
    next: usize,
    ticking: Option<Task<()>>,
}
impl EventEmitter<Over> for Transfers {}

impl Transfers {
    /// Takes jobs in and shows them. Answers their ids, for `Over`.
    pub fn begin(&mut self, jobs: Vec<Job>, cx: &mut Context<Self>) -> Vec<usize> {
        let first = self.next;
        self.next += jobs.len();
        self.list
            .extend(jobs.into_iter().enumerate().map(|(at, job)| Transfer {
                id: first + at,
                job,
                state: State::Waiting,
                made: Made::default(),
                progress: Progress::default(),
            }));
        self.shown = true;
        self.folded = false;
        self.start(cx);
        (first..self.next).collect()
    }

    pub fn get(&self, id: usize) -> Option<&Transfer> {
        self.list.iter().find(|transfer| transfer.id == id)
    }
    pub fn going(&self) -> usize {
        self.list
            .iter()
            .filter(|transfer| !transfer.state.is_over())
            .count()
    }

    pub fn pause(&mut self, id: usize, paused: bool, cx: &mut Context<Self>) {
        if let Some(transfer) = self.get(id) {
            transfer.progress.0.paused.store(paused, Relaxed);
            // One that waits may begin where another pauses.
            self.start(cx);
        }
    }
    pub fn stop(&mut self, id: usize, cx: &mut Context<Self>) {
        let Some(transfer) = self.list.iter_mut().find(|transfer| transfer.id == id) else {
            return;
        };
        transfer.progress.0.stopped.store(true, Relaxed);
        // One on its way says itself when it has stopped.
        if transfer.state == State::Waiting {
            transfer.state = State::Stopped;
        }
        cx.notify();
    }
    pub fn stop_all(&mut self, cx: &mut Context<Self>) {
        let ids: Vec<_> = self.list.iter().map(|transfer| transfer.id).collect();
        for id in ids {
            self.stop(id, cx);
        }
    }
    pub fn again(&mut self, id: usize, cx: &mut Context<Self>) {
        if let Some(transfer) = self.list.iter_mut().find(|transfer| transfer.id == id) {
            transfer.state = State::Waiting;
            transfer.progress = Progress::default();
            self.start(cx);
        }
    }
    /// Closes the panel and forgets what is over.
    /// Whether every one of them was sent, so that there is nothing left to do with their lines.
    pub fn were_all_sent(&self) -> bool {
        let sent = |transfer: &Transfer| {
            transfer.job.way == Way::Up && matches!(transfer.state, State::Done)
        };
        self.list.iter().all(sent)
    }
    pub fn close(&mut self, cx: &mut Context<Self>) {
        self.shown = false;
        self.list.retain(|transfer| !transfer.state.is_over());
        cx.notify();
    }

    fn start(&mut self, cx: &mut Context<Self>) {
        let going = self
            .list
            .iter()
            .filter(|transfer| transfer.state == State::Going && !transfer.is_paused())
            .count();
        let ready: Vec<_> = self
            .list
            .iter_mut()
            .filter(|transfer| transfer.state == State::Waiting && !transfer.is_paused())
            .take(AT_ONCE.saturating_sub(going))
            .map(|transfer| {
                transfer.state = State::Going;
                (
                    transfer.id,
                    transfer.job.work.clone(),
                    transfer.progress.clone(),
                )
            })
            .collect();
        for (id, job, progress) in ready {
            let api = ows_ui::Workspace::of(cx).api.clone();
            let answer = work::apart(move || job(api, progress));
            cx.spawn(async move |this, cx| {
                let answer = answer.await;
                let _ = this.update(cx, |this, cx| {
                    this.ended(id, answer.unwrap_or(Ok(None)), cx)
                });
            })
            .detach();
        }
        if self.going() > 0 && self.ticking.is_none() {
            // How far each is, is told on other threads: looked at some times a second.
            self.ticking = Some(cx.spawn(async move |this, cx| {
                loop {
                    cx.background_executor()
                        .timer(Duration::from_millis(200))
                        .await;
                    let going = this.update(cx, |this, cx| {
                        cx.notify();
                        let going = this.going() > 0;
                        if !going {
                            this.ticking = None;
                        }
                        going
                    });
                    if !matches!(going, Ok(true)) {
                        return;
                    }
                }
            }));
        }
        cx.notify();
    }

    fn ended(&mut self, id: usize, answer: Answer<Option<Made>>, cx: &mut Context<Self>) {
        if let Some(transfer) = self.list.iter_mut().find(|transfer| transfer.id == id) {
            (transfer.state, transfer.made) = match answer {
                Ok(Some(made)) => (State::Done, made),
                Ok(None) => (State::Stopped, Made::default()),
                Err(error) => (State::Failed(error), Made::default()),
            };
            cx.emit(Over { id });
        }
        self.start(cx);
    }
}
