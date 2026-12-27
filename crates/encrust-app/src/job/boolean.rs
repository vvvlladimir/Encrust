use std::sync::atomic::{AtomicBool, Ordering};

use core_document::{ApplyError, Made, combined_hollow};
use core_edit::ObjectId;
use core_geometry::{Mesh, Transform, Vec3};
use core_volume::{Boolean, Cancel, ModelHollow, Progress};

use crate::i18n::tr;
use crate::job::{Counted, Worker, pooled};
use crate::scene::Taken;

/// The models a combination takes, already placed on the plate, the first being what a
/// difference keeps, with the hollow each carries and its placement.
pub struct BooleanRequest {
    pub taken: Vec<Taken>,
    pub placed: Vec<Mesh>,
    pub hollows: Vec<(ModelHollow, Transform)>,
    /// How far what is made comes down off the raft, mm.
    pub off_raft_mm: f32,
    pub op: Boolean,
    pub method: Method,
}

/// How the models are combined.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Method {
    /// Exactly where every model is a solid, and through the field where one is not.
    Sampled,
    /// Exactly, refusing a model the exact cut cannot read, and taking only the side of the
    /// first model the others stand on it from when they are small beside it.
    ExactToward(Vec3),
}

/// How a combination ended.
#[derive(Debug, Clone)]
pub enum BooleanOutcome {
    Combined(Box<Made>),
    /// The whole error chain flattened into one line, as the window has no terminal.
    Failed(String),
}

/// A combination on its own thread, an exact cut of a real model being a second or more,
/// with the models it took and the hollows they held.
#[derive(Debug)]
pub struct BooleanJob {
    worker: Worker<BooleanOutcome>,
    taken: Vec<Taken>,
    took: Vec<ModelHollow>,
    off_raft_mm: f32,
}

impl BooleanJob {
    /// Starts the run. The thread is detached: it ends on its own.
    pub fn spawn(request: BooleanRequest) -> Self {
        let BooleanRequest {
            taken,
            placed,
            hollows,
            off_raft_mm,
            op,
            method,
        } = request;
        let first = taken.first().map_or(ObjectId(0), |object| object.id);
        let took = hollows.iter().map(|(hollow, _)| hollow.clone()).collect();
        let worker = Worker::spawn(
            move |stop, progress| {
                pooled(
                    || run((&placed, &hollows), (op, method, first), (stop, progress)),
                    BooleanOutcome::Failed,
                )
            },
            || BooleanOutcome::Failed(tr!("job-thread-stopped-boolean")),
        );
        Self {
            worker,
            taken,
            took,
            off_raft_mm,
        }
    }

    /// How far what is made comes down off the raft, mm.
    pub fn off_raft_mm(&self) -> f32 {
        self.off_raft_mm
    }

    /// Returns the outcome on the frame the run ends, and `None` while it is going.
    pub fn poll(&mut self) -> Option<BooleanOutcome> {
        self.worker.poll()
    }

    /// How far the run has got; an exact combination counts nothing.
    pub fn counted(&self) -> Option<Counted> {
        self.worker.counted()
    }

    /// The models the run took, in the order they were picked, and the hollows they held then.
    pub fn taken(&self) -> (&[Taken], &[ModelHollow]) {
        (&self.taken, &self.took)
    }
}

fn run(
    taken: (&[Mesh], &[(ModelHollow, Transform)]),
    (op, method, first): (Boolean, Method, ObjectId),
    (stop, progress): (&AtomicBool, &Progress),
) -> BooleanOutcome {
    let asked = || stop.load(Ordering::Relaxed);
    let toward = match method {
        Method::Sampled => None,
        Method::ExactToward(toward) => Some(toward),
    };
    let cancel = Cancel::when(&asked).reporting(progress);
    match combined_hollow(taken, op, toward, cancel, first) {
        Ok(made) => BooleanOutcome::Combined(Box::new(made)),
        Err(error) => BooleanOutcome::Failed(refused(error)),
    }
}

/// What the stage notice says of a combination refused with `error`.
pub(super) fn refused(error: ApplyError) -> String {
    match error {
        ApplyError::NothingLeft => tr!("boolean-nothing-left"),
        ApplyError::NotSolid(_) => tr!("boolean-not-solid"),
        error => tr!("boolean-failed", reason = error.to_string()),
    }
}
