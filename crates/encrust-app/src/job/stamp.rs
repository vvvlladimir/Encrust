use std::sync::atomic::{AtomicBool, Ordering};

use core_document::{Lettering, Made, stamped};
use core_geometry::{Mesh, Transform};
use core_volume::{Cancel, ModelHollow, Progress};

use crate::i18n::tr;
use crate::job::boolean::refused;
use crate::job::{Worker, pooled};
use crate::scene::Taken;

/// One model to write on, already placed on the plate, with the hollow it carries.
pub struct StampRequest {
    pub taken: Taken,
    pub placed: Mesh,
    pub lettering: Lettering,
    /// The model's hollow as the run took it, and the placement that carries it onto the plate.
    pub hollow: (ModelHollow, Transform),
}

/// How a stamp ended.
#[derive(Debug, Clone)]
pub enum StampOutcome {
    /// The model written on, its hollow carried onto it and its own hollow numbers its own.
    Stamped(Box<Made>),
    /// The whole error chain flattened into one line, as the window has no terminal.
    Failed(String),
}

/// A stamp on its own thread, an exact cut of a real model being a second or more, with the
/// model it took and the hollow that model held.
#[derive(Debug)]
pub struct StampJob {
    worker: Worker<StampOutcome>,
    taken: Taken,
    took: ModelHollow,
}

impl StampJob {
    /// Starts the run. The thread is detached: it ends on its own.
    pub fn spawn(request: StampRequest) -> Self {
        let StampRequest {
            taken,
            placed,
            lettering,
            hollow: (hollow, carry),
        } = request;
        let (id, took) = (taken.id, hollow.clone());
        let worker = Worker::spawn(
            move |stop, progress| {
                pooled(
                    || run(&placed, lettering, (&hollow, carry), (stop, progress), id),
                    StampOutcome::Failed,
                )
            },
            || StampOutcome::Failed(tr!("job-thread-stopped-text")),
        );
        Self {
            worker,
            taken,
            took,
        }
    }

    /// Returns the outcome on the frame the run ends, and `None` while it is going.
    pub fn poll(&mut self) -> Option<StampOutcome> {
        self.worker.poll()
    }

    /// The model the run took, and the hollow it held then.
    pub fn taken(&self) -> (&Taken, &ModelHollow) {
        (&self.taken, &self.took)
    }
}

fn run(
    placed: &Mesh,
    lettering: Lettering,
    hollow: (&ModelHollow, Transform),
    (stop, progress): (&AtomicBool, &Progress),
    id: core_edit::ObjectId,
) -> StampOutcome {
    let asked = || stop.load(Ordering::Relaxed);
    let cancel = Cancel::when(&asked).reporting(progress);
    match stamped(placed, lettering, hollow, cancel, id) {
        Ok((piece, hollowed)) => StampOutcome::Stamped(Box::new(Made {
            piece,
            voxel_mm: None,
            hollowed,
            numbers_of: Some(0),
        })),
        Err(error) => StampOutcome::Failed(refused(error)),
    }
}
