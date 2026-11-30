use core_document::{ApplyError, CutAsked, CutModel, Piece, cut, pieces};
use core_edit::ObjectId;
use core_joint::{Fit, JointError};

use crate::i18n::tr;
use crate::job::{Worker, pooled};

/// One model to cut, and how.
pub struct CutRequest {
    pub id: ObjectId,
    pub model: CutModel,
    pub asked: CutAsked,
}

/// How a cut ended.
#[derive(Debug)]
pub enum CutOutcome {
    Cut {
        /// The halves kept and the loose dowels, laid out as they stand on the plate.
        pieces: Vec<Piece>,
        /// What of the joint asked went in.
        fit: Fit,
        /// Cut loops that did not close, and were left uncapped.
        open_loops: usize,
        /// Why the halves were left plain when they were to be joined.
        unjoined: Option<JointError>,
    },
    /// The plane does not cross the model, which is left as it was.
    Missed,
    /// The line leaves nothing of the model on one side of it.
    LineMissed,
    /// The line cannot cut, as its points stand.
    BadLine(core_geometry::CutLineError),
    /// The model is not a closed solid, which a cut along a line needs.
    NotSolid,
    /// The model's holes cannot be taken out exactly, so halves cut from it would lose them.
    Undrilled,
    Failed(String),
}

/// A cut on its own thread: building pins into a real model is a boolean of a second or
/// more.
pub type CutJob = Worker<CutOutcome>;

/// Starts the cut. The thread is detached: it ends on its own.
pub fn spawn_cut(request: CutRequest) -> CutJob {
    Worker::spawn(
        // Neither the cut nor the joint can be given up on part way.
        move |_, _| pooled(|| cut_and_lay(&request), CutOutcome::Failed),
        || CutOutcome::Failed(tr!("job-thread-stopped-cut")),
    )
}

fn cut_and_lay(request: &CutRequest) -> CutOutcome {
    match cut(&request.model, &request.asked, request.id) {
        Ok(done) => CutOutcome::Cut {
            fit: done.joined.fit.clone(),
            open_loops: done.open_loops,
            unjoined: done.unjoined,
            pieces: pieces(done.joined, &request.asked),
        },
        Err(ApplyError::Missed(_)) => CutOutcome::Missed,
        Err(ApplyError::Undrilled(_)) => CutOutcome::Undrilled,
        Err(error) => CutOutcome::Failed(error.to_string()),
    }
}
