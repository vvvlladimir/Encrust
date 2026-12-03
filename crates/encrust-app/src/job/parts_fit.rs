use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

use core_document::{CutModel, joinable_parts};
use core_edit::ObjectId;
use core_geometry::CutLine;
use core_joint::{Joinable, JointError, Joints};
use core_volume::Cancel;
use rayon::prelude::*;

use super::fit::{FitRead, read_on};
use crate::job::{Worker, pooled};

/// Every cut into parts made, to be asked what it takes of a joint; none where a loop cuts
/// nothing, the error where its seam takes no joint.
pub type Seams = Vec<Option<Result<Arc<Joinable>, JointError>>>;

/// The cuts of a model into parts to be asked what each one's seam takes of its joint.
pub struct PartsFitRequest {
    pub id: ObjectId,
    pub model: CutModel,
    pub loops: Vec<Vec<CutLine>>,
    /// Each loop's, in their order.
    pub joints: Vec<Joints>,
    /// The same cuts as an earlier read made them, where only joints have changed.
    pub held: Option<PartsFitRead>,
}

/// What each cut takes of its joint, in the loops' order.
#[derive(Debug, Clone, Default)]
pub struct PartsFitRead {
    pub seams: Arc<Seams>,
    /// The joints each was read for, and what came of it.
    pub reads: Vec<(Joints, FitRead)>,
}

/// A read on its own thread: every cut is made once, seconds on a large model.
pub type PartsFitJob = Worker<PartsFitRead>;

/// Starts reading what the cuts take. Dropping the job gives it up.
pub fn spawn_parts_fit(request: PartsFitRequest) -> PartsFitJob {
    Worker::spawn(
        move |stop, _| pooled(|| read(&request, stop), |_| PartsFitRead::default()),
        PartsFitRead::default,
    )
}

fn read(request: &PartsFitRequest, stop: &AtomicBool) -> PartsFitRead {
    let (seams, before) = match &request.held {
        Some(held) => (Arc::clone(&held.seams), &held.reads[..]),
        None => (Arc::new(made(request, stop)), &[][..]),
    };
    let reads = (request.joints.par_iter().enumerate()).map(|(at, joints)| {
        let seam = seams.get(at).and_then(Option::as_ref);
        let read = match seam {
            _ if stop.load(Relaxed) || joints.kind.is_none() => FitRead::Nothing,
            None => FitRead::Nothing,
            Some(Err(error)) => FitRead::Unjoined(error.clone()),
            Some(Ok(held)) => read_again(held, before.get(at), joints),
        };
        (joints.clone(), read)
    });
    PartsFitRead {
        reads: reads.collect(),
        seams,
    }
}

/// What `held` takes of `joints`, as `before` read it where it was asked the same.
fn read_again(
    held: &Arc<Joinable>,
    before: Option<&(Joints, FitRead)>,
    joints: &Joints,
) -> FitRead {
    let face = match before {
        Some((same, read)) if same == joints => return read.clone(),
        Some((_, FitRead::Fits(shown))) => Some(Arc::clone(&shown.face)),
        _ => None,
    };
    read_on(Arc::clone(held), face, joints)
}

fn made(request: &PartsFitRequest, stop: &AtomicBool) -> Seams {
    let asked = || stop.load(Relaxed);
    let cancel = Cancel::when(&asked);
    let seams = joinable_parts(&request.model, &request.loops, cancel, request.id);
    let held = |seam: Option<Result<Joinable, JointError>>| Some(seam?.map(Arc::new));
    seams.map_or_else(
        |_| Seams::new(),
        |seams| seams.into_iter().map(held).collect(),
    )
}
