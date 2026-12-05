//! A model's cuts into parts made off the drawing thread, nothing joined, then each seam asked
//! what it takes of its joint: two jobs, so a joint changed asks the seams again alone.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

use core_document::{CutModel, CutSeams, joinable_parts};
use core_edit::ObjectId;
use core_geometry::{CutLine, Mesh};
use core_joint::{Joinable, Joints};
use core_volume::Cancel;
use rayon::prelude::*;

use super::fit::{FitRead, read_on};
use crate::job::{Worker, pooled};

/// The cuts of a model into parts to be made.
pub struct PartsCutRequest {
    pub id: ObjectId,
    pub model: CutModel,
    pub loops: Vec<Vec<CutLine>>,
    /// An earlier cut of the model: what a loop moved leaves as it was is not cut again.
    pub before: Option<Arc<CutSeams>>,
}

/// The cuts being made, seconds on a large model; none where given up on or failed.
pub type PartsCutJob = Worker<Option<CutSeams>>;

/// Starts making the cuts. Dropping the job gives it up.
pub fn spawn_parts_cut(request: PartsCutRequest) -> PartsCutJob {
    Worker::spawn(
        move |stop, _| pooled(|| cut(&request, stop), |_| None),
        || None,
    )
}

fn cut(request: &PartsCutRequest, stop: &AtomicBool) -> Option<CutSeams> {
    let asked = || stop.load(Relaxed);
    let none = CutSeams::default();
    let before = request.before.as_deref().unwrap_or(&none);
    joinable_parts(
        &request.model,
        &request.loops,
        before,
        Cancel::when(&asked),
        request.id,
    )
    .ok()
}

/// One seam to ask what it takes of `joints`, by its place among the cuts; `face` is the seam
/// as an earlier read drew it.
pub struct SeamAsked {
    pub at: usize,
    pub seam: Arc<Joinable>,
    pub joints: Joints,
    pub face: Option<Arc<Mesh>>,
}

/// The seams being asked, a fraction of a second each, side by side; what each takes, by its
/// place.
pub type SeamsReadJob = Worker<Vec<(usize, FitRead)>>;

/// Starts asking `seams`. Dropping the job gives it up: no seam not begun is asked.
pub fn spawn_seams_read(seams: Vec<SeamAsked>) -> SeamsReadJob {
    Worker::spawn(
        move |stop, _| pooled(|| read(&seams, stop), |_| Vec::new()),
        Vec::new,
    )
}

fn read(seams: &[SeamAsked], stop: &AtomicBool) -> Vec<(usize, FitRead)> {
    (seams.par_iter())
        .filter(|_| !stop.load(Relaxed))
        .map(|asked| {
            let read = read_on(Arc::clone(&asked.seam), asked.face.clone(), &asked.joints);
            (asked.at, read)
        })
        .collect()
}
