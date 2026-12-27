//! Runs off the thread that draws, and how far one has got.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::TryRecvError;

use core_volume::Step;

use crate::i18n::tr;
use crate::job::reports::{Apart, Reports, reports};

/// Runs `work` off the thread that draws: on a thread of its own at the desk, and in a
/// browser on a worker, since the page's thread may never wait; see ADR 0181.
pub fn spawn(work: impl FnOnce() + Send + 'static) {
    #[cfg(not(target_arch = "wasm32"))]
    std::thread::spawn(work);
    #[cfg(target_arch = "wasm32")]
    crate::web::thread::spawn(None, work);
}

/// Runs `work` as [`spawn`] does, on a thread no other job waits on: `work` runs nothing on the
/// shared pool, and `apart` came with its channel.
pub fn spawn_apart(apart: Apart, work: impl FnOnce() + Send + 'static) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = apart;
        std::thread::spawn(work);
    }
    #[cfg(target_arch = "wasm32")]
    crate::web::thread::spawn(Some(apart), work);
}

/// A run on a thread of its own that ends with one value, polled for it once a frame.
///
/// Dropping it asks the run to stop: `work` is handed the flag, for the steps that can be
/// given up on part way, and the [`core_volume::Progress`] it may tell how far it has got; whatever it
/// ends with is thrown away.
#[derive(Debug)]
pub struct Worker<T> {
    outcome: Reports<T>,
    /// What the run is taken to have ended with when its thread stops without a word.
    lost: fn() -> T,
    stop: Arc<AtomicBool>,
    progress: Arc<core_volume::Progress>,
}

impl<T: Send + 'static> Worker<T> {
    /// Starts `work`. The thread is detached: it ends on its own.
    pub fn spawn(
        work: impl FnOnce(&AtomicBool, &core_volume::Progress) -> T + Send + 'static,
        lost: fn() -> T,
    ) -> Self {
        let (sender, outcome) = reports();
        let stop = Arc::new(AtomicBool::new(false));
        let progress = Arc::new(core_volume::Progress::default());
        let (asked, told) = (Arc::clone(&stop), Arc::clone(&progress));
        spawn(move || {
            let _ = sender.send(work(&asked, &told));
        });
        Self {
            outcome,
            lost,
            stop,
            progress,
        }
    }

    /// How far the run has got, or `None` while it has counted nothing.
    pub fn counted(&self) -> Option<Counted> {
        Counted::of(&self.progress)
    }

    /// Returns the outcome on the frame the run ends, and `None` while it is going.
    pub fn poll(&mut self) -> Option<T> {
        match self.outcome.try_recv() {
            Ok(outcome) => Some(outcome),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some((self.lost)()),
        }
    }
}

impl<T> Worker<T> {
    /// Asks the run to stop, its end still to be polled for.
    pub fn give_up(&self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

impl<T> Drop for Worker<T> {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

/// Where a run on a field has got: the share of it done and the step it is on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Counted {
    pub share: f32,
    pub step: Step,
    /// The pieces of the step done, of how many: zero of zero where it counts none.
    pub done: usize,
    pub total: usize,
}

impl Counted {
    /// What `progress` says, or `None` before the run has begun a step.
    pub fn of(progress: &core_volume::Progress) -> Option<Self> {
        let (step, done, total) = progress.read()?;
        let (_, share) = progress.share()?;
        Some(Self {
            share,
            step,
            done,
            total,
        })
    }

    /// The same, as the share of its step alone: a run of that one step.
    pub fn of_its_step(self) -> Self {
        Self {
            share: self.done as f32 / self.total.max(1) as f32,
            ..self
        }
    }

    /// The step in words a user knows.
    pub fn label(&self) -> String {
        match self.step {
            Step::Preparing => tr!("job-step-preparing"),
            Step::Seeding => tr!("job-step-seeding"),
            Step::Carrying => tr!("job-step-carrying"),
            Step::Refining => tr!("job-step-refining"),
            Step::Surfacing => tr!("job-step-surfacing"),
            Step::Shaping => tr!("job-step-shaping"),
            Step::Reading => tr!("job-step-reading"),
            Step::Combining => tr!("job-step-combining"),
            Step::Finishing => tr!("job-step-finishing"),
            Step::Mending => tr!("job-step-mending"),
            Step::Crossing => tr!("job-step-crossing"),
            Step::Searching => tr!("job-step-searching"),
            Step::Surveying => tr!("job-step-surveying"),
            Step::Painting => tr!("job-step-painting"),
            Step::Parting => tr!("job-step-parting", done = self.done, total = self.total),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_run_that_counts_nothing_shows_no_share() {
        assert_eq!(Counted::of(&core_volume::Progress::default()), None);
    }
}
