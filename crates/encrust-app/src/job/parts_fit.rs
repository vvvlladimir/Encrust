//! A model's cuts into parts made off the drawing thread, nothing joined, then each seam asked
//! in turn what it takes of its joint beside the others: two jobs, so a joint changed asks the
//! seams again alone.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

use core_document::{CutModel, CutSeams, joinable_parts};
use core_edit::ObjectId;
use core_geometry::FastMap;
use core_geometry::{CutLine, Mesh};
use core_joint::{Claim, Joints};
use core_volume::Cancel;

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

/// Every seam of a cut into parts to ask what it takes of its joint, beside the others.
pub struct SeamsAsked {
    pub seams: Arc<CutSeams>,
    /// By the loops' place.
    pub joints: Vec<Joints>,
    /// What was read of the same cuts before, to take again where asked the same.
    pub known: Arc<Known>,
}

/// What each seam, by its loop's place, took when asked before.
pub type Known = FastMap<usize, Vec<KnownRead>>;

/// What a seam took of `joints` beside other cuts' `claims`.
#[derive(Debug, Clone)]
pub struct KnownRead {
    pub joints: Joints,
    pub claims: Vec<(usize, Claim)>,
    pub read: FitRead,
}

/// The seams being asked in turn, a fraction of a second each; what each takes, by its place.
pub type SeamsReadJob = Worker<Vec<(usize, KnownRead)>>;

/// Starts asking the seams. Dropping the job gives it up, and nothing it read is kept.
pub fn spawn_seams_read(asked: SeamsAsked) -> SeamsReadJob {
    Worker::spawn(
        move |stop, _| pooled(|| read(&asked, stop), |_| Vec::new()),
        Vec::new,
    )
}

fn read(asked: &SeamsAsked, stop: &AtomicBool) -> Vec<(usize, KnownRead)> {
    let mut done = Vec::new();
    asked.seams.beside().plan_in_turn(
        |at| &asked.joints[at],
        |_, at, nearby| {
            let seam = asked.seams.seams.get(at).and_then(Option::as_ref);
            let Some(Ok(seam)) = seam.filter(|_| !stop.load(Relaxed)) else {
                return Vec::new();
            };
            let known = asked.known.get(&at).map_or(&[][..], Vec::as_slice);
            let joints = &asked.joints[at];
            let claims = nearby.claims();
            let same = known
                .iter()
                .find(|was| was.joints == *joints && was.claims == claims);
            let read = match same {
                Some(was) => was.read.clone(),
                None => read_on(Arc::clone(seam), drawn(known), joints, nearby),
            };
            let taken = match &read {
                FitRead::Fits(shown) => shown.fit.claims.clone(),
                FitRead::Unjoined(_) | FitRead::Nothing => Vec::new(),
            };
            let joints = joints.clone();
            let claims = claims.to_vec();
            done.push((
                at,
                KnownRead {
                    joints,
                    claims,
                    read,
                },
            ));
            taken
        },
    );
    if stop.load(Relaxed) { Vec::new() } else { done }
}

/// The seam as an earlier read of it drew it.
fn drawn(known: &[KnownRead]) -> Option<Arc<Mesh>> {
    known.iter().find_map(|was| match &was.read {
        FitRead::Fits(shown) => Some(Arc::clone(&shown.face)),
        FitRead::Unjoined(_) | FitRead::Nothing => None,
    })
}
