//! What a job sends the window, and how the window learns that its thread is gone.

use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::i18n::tr;

/// Threads that ended on a panic or a trap in a browser, where nothing is dropped with them, and
/// that another job may have been waiting on.
static LOST: AtomicU32 = AtomicU32::new(0);

/// Threads lost before they took a task: whose it was is not known, so it may be any job's.
static LOST_UNSTARTED: AtomicU32 = AtomicU32::new(0);

/// The threads lost that no job but their own could wait on.
static LOST_APART: Mutex<BTreeSet<u32>> = Mutex::new(BTreeSet::new());

/// What the user is yet to be told of.
static UNTOLD: Untold = Untold {
    lost: AtomicBool::new(false),
    memory: AtomicBool::new(false),
};

/// The window's end of a job's channel. It reads as disconnected once a thread the job may be
/// waiting on has been lost since it began: none can say so itself.
#[derive(Debug)]
pub struct Reports<T> {
    receiver: Receiver<T>,
    waits_on: WaitsOn,
}

/// The threads whose loss ends a job.
#[derive(Debug)]
enum WaitsOn {
    /// Any, as one that shares the pool may.
    Any(Losses),
    /// Its own alone, or one that may have been its own.
    Own(Apart),
}

impl WaitsOn {
    fn is_lost(&self) -> bool {
        match self {
            Self::Any(lost) => lost.is_more(),
            Self::Own(own) => own.unstarted.is_more() || lost_apart().contains(&own.id),
        }
    }
}

/// A count of threads lost, and where it stood when the job began.
#[derive(Debug, Clone, Copy)]
struct Losses {
    count: &'static AtomicU32,
    before: u32,
}

impl Losses {
    fn since_now(count: &'static AtomicU32) -> Self {
        let before = count.load(Ordering::Relaxed);
        Self { count, before }
    }

    fn is_more(&self) -> bool {
        self.count.load(Ordering::Relaxed) != self.before
    }
}

/// Names the thread of a job that shares nothing with another, such as an errand to a printer:
/// its loss ends that job and no other.
#[derive(Debug, Clone, Copy)]
pub struct Apart {
    id: u32,
    unstarted: Losses,
}

#[cfg(any(target_arch = "wasm32", test))]
impl Apart {
    /// What its thread goes by when it is lost.
    pub fn id(self) -> u32 {
        self.id
    }

    /// Whether the job was ended before a thread took it. One that takes it since must not run
    /// it: a print would start after the user was told that it had not.
    pub fn is_given_up(self) -> bool {
        self.unstarted.is_more()
    }
}

/// A channel for one job, made as the job starts.
pub fn reports<T>() -> (Sender<T>, Reports<T>) {
    counting(&LOST)
}

/// A channel for one job run by [`spawn_apart`](super::spawn_apart), and the name of its thread.
pub fn reports_apart<T>() -> (Sender<T>, Reports<T>, Apart) {
    counting_apart(&LOST_UNSTARTED)
}

/// [`reports_apart`], the threads that never took a task counted in `unstarted`.
fn counting_apart<T>(unstarted: &'static AtomicU32) -> (Sender<T>, Reports<T>, Apart) {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let apart = Apart {
        id: NEXT.fetch_add(1, Ordering::Relaxed),
        unstarted: Losses::since_now(unstarted),
    };
    let (sender, receiver) = mpsc::channel();
    let waits_on = WaitsOn::Own(apart);
    (sender, Reports { receiver, waits_on }, apart)
}

/// A channel whose threads are counted lost in `lost`.
pub(super) fn counting<T>(lost: &'static AtomicU32) -> (Sender<T>, Reports<T>) {
    let (sender, receiver) = mpsc::channel();
    let waits_on = WaitsOn::Any(Losses::since_now(lost));
    (sender, Reports { receiver, waits_on })
}

impl<T> Reports<T> {
    /// The next message, those sent before a thread was lost included.
    pub fn try_recv(&self) -> Result<T, TryRecvError> {
        match self.receiver.try_recv() {
            Err(TryRecvError::Empty) if self.waits_on.is_lost() => Err(TryRecvError::Disconnected),
            read => read,
        }
    }
}

/// Only the window's thread takes this, so it is never waited on.
fn lost_apart() -> MutexGuard<'static, BTreeSet<u32>> {
    LOST_APART.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Takes in a thread that ended without unwinding: every job that may wait on it ends as failed.
/// One `apart` says so in its own place, so the user is told here only of memory running out.
#[cfg(target_arch = "wasm32")]
pub fn thread_lost(took: bool, apart: Option<u32>, out_of_memory: bool) {
    if !took {
        LOST_UNSTARTED.fetch_add(1, Ordering::Relaxed);
    }
    match apart {
        Some(id) => end_apart(id),
        None => {
            LOST.fetch_add(1, Ordering::Relaxed);
        }
    }
    UNTOLD.note(apart.is_some(), out_of_memory);
}

#[cfg(any(target_arch = "wasm32", test))]
fn end_apart(id: u32) {
    lost_apart().insert(id);
}

/// What to tell the user of the threads lost since this was last asked.
pub fn take_lost_thread() -> Option<String> {
    UNTOLD.take()
}

/// Threads lost that the user has not been told of, and whether memory ever ran out under one:
/// several run out of it at once, and only the first to be heard of says so.
struct Untold {
    lost: AtomicBool,
    memory: AtomicBool,
}

impl Untold {
    #[cfg(any(target_arch = "wasm32", test))]
    fn note(&self, apart: bool, out_of_memory: bool) {
        self.lost
            .fetch_or(!apart || out_of_memory, Ordering::Relaxed);
        self.memory.fetch_or(out_of_memory, Ordering::Relaxed);
    }

    fn take(&self) -> Option<String> {
        let lost = self.lost.swap(false, Ordering::Relaxed);
        lost.then(|| match self.memory.load(Ordering::Relaxed) {
            true => tr!("web-memory-ran-out"),
            false => tr!("web-thread-failed"),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lost_thread_ends_every_job_running_and_none_started_after_it() {
        static LOST_HERE: AtomicU32 = AtomicU32::new(0);
        let (sender, running) = counting(&LOST_HERE);
        assert_eq!(running.try_recv(), Err(TryRecvError::Empty));
        sender.send(1).expect("the receiver is held");
        LOST_HERE.fetch_add(1, Ordering::Relaxed);
        let (_after, started_after) = counting::<i32>(&LOST_HERE);

        assert_eq!(running.try_recv(), Ok(1), "what was sent still arrives");
        assert_eq!(running.try_recv(), Err(TryRecvError::Disconnected));
        assert_eq!(started_after.try_recv(), Err(TryRecvError::Empty));
    }

    /// BUG: a picture that failed to load ended the watch of the printer it was of.
    #[test]
    fn a_thread_lost_apart_ends_its_own_job_alone() {
        let (_own, lost_with_it, apart) = reports_apart::<i32>();
        let (_other, beside_it, _) = reports_apart::<i32>();
        let (_shared, on_the_pool) = reports::<i32>();
        end_apart(apart.id());
        assert_eq!(lost_with_it.try_recv(), Err(TryRecvError::Disconnected));
        assert_eq!(beside_it.try_recv(), Err(TryRecvError::Empty));
        assert_eq!(on_the_pool.try_recv(), Err(TryRecvError::Empty));
    }

    /// BUG: a scan whose worker never came up was waited on for good.
    #[test]
    fn a_thread_lost_before_it_took_a_task_ends_the_jobs_apart_too() {
        static UNSTARTED: AtomicU32 = AtomicU32::new(0);
        let (_sender, running, ended) = counting_apart::<i32>(&UNSTARTED);
        assert_eq!(running.try_recv(), Err(TryRecvError::Empty));
        UNSTARTED.fetch_add(1, Ordering::Relaxed);
        let (_later, started_after, wanted) = counting_apart::<i32>(&UNSTARTED);
        assert_eq!(running.try_recv(), Err(TryRecvError::Disconnected));
        assert_eq!(started_after.try_recv(), Err(TryRecvError::Empty));
        assert!(ended.is_given_up(), "its task is not run once told failed");
        assert!(!wanted.is_given_up());
    }

    /// BUG: every thread lost was put down to memory.
    #[test]
    fn only_memory_that_ran_out_is_told_as_such() {
        let untold = Untold {
            lost: AtomicBool::new(false),
            memory: AtomicBool::new(false),
        };
        untold.note(true, false);
        assert_eq!(untold.take(), None, "its own job says so");
        untold.note(false, false);
        assert_eq!(untold.take(), Some(tr!("web-thread-failed")));
        untold.note(true, true);
        assert_eq!(untold.take(), Some(tr!("web-memory-ran-out")));
        assert_eq!(untold.take(), None, "told once");
        untold.note(false, false);
        assert_eq!(
            untold.take(),
            Some(tr!("web-memory-ran-out")),
            "a thread that ran out beside it, heard of a frame later"
        );
    }
}
