//! Blocking work off the main thread: calls to the workspace, and whatever reads files. A few threads take it in
//! turn, so that a slow answer holds up neither the interface nor the pool the framework draws with.

use futures_channel::oneshot;
use std::{
    sync::{Arc, LazyLock, Mutex, mpsc},
    thread,
};

type Job = Box<dyn FnOnce() + Send>;
const THREADS: usize = 8;

static JOBS: LazyLock<mpsc::Sender<Job>> = LazyLock::new(|| {
    let (send, take) = mpsc::channel::<Job>();
    let take = Arc::new(Mutex::new(take));
    for _ in 0..THREADS {
        let take = take.clone();
        thread::Builder::new()
            .name("work".into())
            .spawn(move || {
                loop {
                    let job = take.lock().unwrap().recv();
                    match job {
                        // A job that panics is that job's failure: its answer never comes, and the thread goes on.
                        Ok(job) => {
                            drop(std::panic::catch_unwind(std::panic::AssertUnwindSafe(job)))
                        }
                        Err(_) => return,
                    }
                }
            })
            .expect("a thread starts");
    }
    send
});

/// Does `work` on one of the threads. The answer is an error where the work panicked.
pub fn aside<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> oneshot::Receiver<T> {
    let (send, answer) = oneshot::channel();
    let _ = JOBS.send(Box::new(move || drop(send.send(work()))));
    answer
}

/// The same for what may take minutes, such as a file on its way: on a thread of its own.
pub fn apart<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> oneshot::Receiver<T> {
    let (send, answer) = oneshot::channel();
    thread::Builder::new()
        .name("apart".into())
        .spawn(move || drop(send.send(work())))
        .expect("a thread starts");
    answer
}
