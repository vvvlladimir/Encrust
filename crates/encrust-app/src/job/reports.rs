//! What a job sends the window, and how the window learns that its thread is gone.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};

/// Threads that ended on a panic or a trap in a browser, where nothing is dropped with them.
static LOST: AtomicU32 = AtomicU32::new(0);

/// Threads lost that the user has been told of.
static TOLD: AtomicU32 = AtomicU32::new(0);

/// The window's end of a job's channel. It reads as disconnected once any thread has been
/// lost since the job began: the job may be waiting on that thread, and none can say.
#[derive(Debug)]
pub struct Reports<T> {
    receiver: Receiver<T>,
    lost: &'static AtomicU32,
    lost_before: u32,
}

/// A channel for one job, made as the job starts.
pub fn reports<T>() -> (Sender<T>, Reports<T>) {
    counting(&LOST)
}

/// A channel whose threads are counted lost in `lost`.
pub(super) fn counting<T>(lost: &'static AtomicU32) -> (Sender<T>, Reports<T>) {
    let (sender, receiver) = mpsc::channel();
    let reports = Reports {
        receiver,
        lost,
        lost_before: lost.load(Ordering::Relaxed),
    };
    (sender, reports)
}

impl<T> Reports<T> {
    /// The next message, those sent before a thread was lost included.
    pub fn try_recv(&self) -> Result<T, TryRecvError> {
        match self.receiver.try_recv() {
            Err(TryRecvError::Empty) if self.lost.load(Ordering::Relaxed) != self.lost_before => {
                Err(TryRecvError::Disconnected)
            }
            read => read,
        }
    }
}

/// Counts a thread that ended without unwinding, so that every running job ends as failed.
#[cfg(target_arch = "wasm32")]
pub fn thread_lost() {
    LOST.fetch_add(1, Ordering::Relaxed);
}

/// Whether a thread has been lost since this was last asked.
pub fn take_lost_thread() -> bool {
    let lost = LOST.load(Ordering::Relaxed);
    TOLD.swap(lost, Ordering::Relaxed) != lost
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
}
