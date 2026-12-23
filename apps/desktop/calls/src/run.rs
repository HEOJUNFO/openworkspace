//! The one thread a call's media is negotiated on. Negotiation is a long chain of steps that wait for the server and
//! for the media library, with timers beside them, and no two of them may change the same thing at once. So they are
//! futures of one thread, which share what they know without locks and take turns only where they wait.
//!
//! A test plays the clock: it runs what is ready, looks, and moves the time forward itself.

use std::{
    cell::{Cell, RefCell},
    collections::{BTreeMap, HashMap},
    future::Future,
    pin::Pin,
    rc::Rc,
    sync::{Arc, Condvar, Mutex},
    task::{Context, Poll, Wake, Waker},
    time::{Duration, Instant},
};

type Task = Pin<Box<dyn Future<Output = ()>>>;

/// The tasks something happened for. Other threads add to it: the socket's and the media library's.
#[derive(Default)]
struct Ready {
    tasks: Mutex<Vec<u64>>,
    more: Condvar,
}

struct Wakes {
    task: u64,
    ready: Arc<Ready>,
}
impl Wake for Wakes {
    fn wake(self: Arc<Self>) {
        let mut tasks = self.ready.tasks.lock().unwrap();
        if !tasks.contains(&self.task) {
            tasks.push(self.task);
        }
        self.ready.more.notify_one();
    }
}

enum Clock {
    Real(Instant),
    /// The time a test says it is.
    Played(Cell<Duration>),
}

type Due = Box<dyn FnOnce()>;

struct Inner {
    ready: Arc<Ready>,
    tasks: RefCell<HashMap<u64, Task>>,
    /// By when they are due, and in the order they were set.
    timers: RefCell<BTreeMap<(Duration, u64), Due>>,
    clock: Clock,
    next: Cell<u64>,
}

/// The thread's tasks and timers. Its copies are the same thread.
#[derive(Clone)]
pub struct Turns(Rc<Inner>);

/// A timer that was set. It goes off once unless it is stopped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Timer(Duration, u64);

impl Default for Turns {
    fn default() -> Self {
        Self::with(Clock::Real(Instant::now()))
    }
}

impl Turns {
    fn with(clock: Clock) -> Self {
        Self(Rc::new(Inner {
            ready: Arc::default(),
            tasks: RefCell::default(),
            timers: RefCell::default(),
            clock,
            next: Cell::new(1),
        }))
    }

    /// Turns whose time stands still until it is moved with `pass`.
    pub fn played() -> Self {
        Self::with(Clock::Played(Cell::default()))
    }

    fn number(&self) -> u64 {
        self.0.next.replace(self.0.next.get() + 1)
    }

    /// How long this has run.
    pub fn now(&self) -> Duration {
        match &self.0.clock {
            Clock::Real(begun) => begun.elapsed(),
            Clock::Played(at) => at.get(),
        }
    }

    /// Does this beside everything else.
    pub fn spawn(&self, work: impl Future<Output = ()> + 'static) {
        let task = self.number();
        self.0.tasks.borrow_mut().insert(task, Box::pin(work));
        Arc::new(Wakes {
            task,
            ready: self.0.ready.clone(),
        })
        .wake();
    }

    pub fn after(&self, wait: Duration, then: impl FnOnce() + 'static) -> Timer {
        let timer = Timer(self.now() + wait, self.number());
        self.0
            .timers
            .borrow_mut()
            .insert((timer.0, timer.1), Box::new(then));
        timer
    }

    pub fn stop(&self, timer: Timer) {
        self.0.timers.borrow_mut().remove(&(timer.0, timer.1));
    }

    pub async fn sleep(&self, wait: Duration) {
        let (over, waits) = futures_channel::oneshot::channel();
        self.after(wait, move || {
            let _ = over.send(());
        });
        let _ = waits.await;
    }

    /// Runs what is ready until nothing is, without waiting.
    pub fn settle(&self) {
        loop {
            let ready = std::mem::take(&mut *self.0.ready.tasks.lock().unwrap());
            if ready.is_empty() {
                return;
            }
            for task in ready {
                // It is taken out while it runs, so that it may start others.
                let Some(mut work) = self.0.tasks.borrow_mut().remove(&task) else {
                    continue;
                };
                let waker = Waker::from(Arc::new(Wakes {
                    task,
                    ready: self.0.ready.clone(),
                }));
                if work
                    .as_mut()
                    .poll(&mut Context::from_waker(&waker))
                    .is_pending()
                {
                    self.0.tasks.borrow_mut().insert(task, work);
                }
            }
        }
    }

    /// Lets the next timer that is due go off.
    fn ring(&self) -> bool {
        let now = self.now();
        let due = {
            let mut timers = self.0.timers.borrow_mut();
            match timers.first_key_value() {
                Some((&key, _)) if key.0 <= now => timers.remove(&key),
                _ => None,
            }
        };
        match due {
            Some(then) => {
                then();
                true
            }
            None => false,
        }
    }

    /// Moves a played clock forward, with everything that becomes due on the way.
    pub fn pass(&self, time: Duration) {
        let Clock::Played(at) = &self.0.clock else {
            unreachable!("only a played clock is moved")
        };
        let until = at.get() + time;
        self.settle();
        loop {
            let next = self.0.timers.borrow().keys().next().map(|key| key.0);
            match next {
                Some(next) if next <= until => {
                    at.set(next.max(at.get()));
                    while self.ring() {
                        self.settle();
                    }
                }
                _ => break,
            }
        }
        at.set(until);
        self.settle();
    }

    /// Runs until this is done, and gives what it came to. Whatever else still waits is dropped with the turns.
    pub fn run<T: 'static>(&self, work: impl Future<Output = T> + 'static) -> T {
        let done = Rc::new(RefCell::new(None));
        let into = done.clone();
        self.spawn(async move {
            let came = work.await;
            *into.borrow_mut() = Some(came);
        });
        loop {
            self.settle();
            if let Some(came) = done.borrow_mut().take() {
                return came;
            }
            if self.ring() {
                continue;
            }
            let wait = self
                .0
                .timers
                .borrow()
                .keys()
                .next()
                .map(|key| key.0.saturating_sub(self.now()));
            let ready = self.0.ready.tasks.lock().unwrap();
            if !ready.is_empty() {
                continue;
            }
            match wait {
                Some(wait) => drop(self.0.ready.more.wait_timeout(ready, wait).unwrap()),
                None => drop(self.0.ready.more.wait(ready).unwrap()),
            }
        }
    }
}

/// One thing after another: a step that waits holds the ones behind it. A step that fails does not stop the next.
#[derive(Clone, Default)]
pub struct Queue(Rc<RefCell<Line>>);
#[derive(Default)]
struct Line {
    busy: bool,
    waiting: std::collections::VecDeque<futures_channel::oneshot::Sender<()>>,
}

impl Queue {
    /// Its place is taken when this is called, not when it is first waited for.
    pub fn step<T, W: Future<Output = T>>(&self, work: W) -> impl Future<Output = T> + use<T, W> {
        let turn = {
            let mut line = self.0.borrow_mut();
            if line.busy {
                let (go, turn) = futures_channel::oneshot::channel();
                line.waiting.push_back(go);
                Some(turn)
            } else {
                line.busy = true;
                None
            }
        };
        let place = Place(self.0.clone(), turn);
        async move {
            let mut place = place;
            if let Some(turn) = place.1.as_mut() {
                let _ = turn.await;
                place.1 = None;
            }
            work.await
        }
    }
}

/// A place in the queue, with the turn it waits for. It is given to the next one when it is done with or given up.
struct Place(
    Rc<RefCell<Line>>,
    Option<futures_channel::oneshot::Receiver<()>>,
);
impl Drop for Place {
    fn drop(&mut self) {
        // One that never had its turn holds nobody. A turn that was given and not taken up is passed on.
        let waits = |turn: &mut futures_channel::oneshot::Receiver<()>| {
            !matches!(turn.try_recv(), Ok(Some(())))
        };
        if self.1.as_mut().is_some_and(waits) {
            return;
        }
        let mut line = self.0.borrow_mut();
        while let Some(next) = line.waiting.pop_front() {
            if next.send(()).is_ok() {
                return;
            }
        }
        line.busy = false;
    }
}

/// Gives way to everything else that is ready.
pub async fn yielded() {
    let mut given = false;
    std::future::poll_fn(move |context| {
        if given {
            return Poll::Ready(());
        }
        given = true;
        context.waker().wake_by_ref();
        Poll::Pending
    })
    .await;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timers_go_off_in_their_order_and_steps_wait_for_each_other() {
        let turns = Turns::played();
        let told = Rc::new(RefCell::new(vec![]));
        let tell = |name: &'static str| {
            let told = told.clone();
            move || told.borrow_mut().push(name)
        };
        turns.after(Duration::from_secs(2), tell("late"));
        turns.after(Duration::from_secs(1), tell("soon"));
        let stopped = turns.after(Duration::from_secs(1), tell("never"));
        turns.stop(stopped);
        let queue = Queue::default();
        for (name, wait) in [("first", 3), ("second", 0)] {
            let (clock, tell) = (turns.clone(), tell(name));
            let step = queue.step(async move {
                clock.sleep(Duration::from_secs(wait)).await;
                tell();
            });
            turns.spawn(step);
        }
        // A place that is given up holds nobody.
        drop(queue.step(async {}));
        turns.spawn({
            let (step, tell) = (queue.step(async {}), tell("third"));
            async move {
                step.await;
                tell();
            }
        });
        turns.settle();
        assert!(told.borrow().is_empty());
        turns.pass(Duration::from_millis(2500));
        assert_eq!(*told.borrow(), ["soon", "late"]);
        turns.pass(Duration::from_millis(500));
        assert_eq!(*told.borrow(), ["soon", "late", "first", "second", "third"]);
    }

    #[test]
    fn another_thread_wakes_what_waits_for_it() {
        let turns = Turns::default();
        let (tell, told) = futures_channel::oneshot::channel();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(20));
            tell.send(7).unwrap();
        });
        let clock = turns.clone();
        let came = turns.run(async move {
            clock.sleep(Duration::from_millis(1)).await;
            told.await.unwrap()
        });
        assert_eq!(came, 7);
    }
}
