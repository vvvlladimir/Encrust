use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

use core_document::{CutModel, joinable_cut, joinable_line};
use core_edit::ObjectId;
use core_geometry::{CutLine, Mesh, Plane};
use core_joint::{Fit, Joinable, JointError, Joints, Nearby};
use core_volume::Cancel;

use crate::job::{Worker, pooled};

/// What a cut not made yet cuts by, plate millimetres.
#[derive(Debug, Clone, PartialEq)]
pub enum CutBy {
    Plane(Plane),
    Line(CutLine),
}

/// A cut to be asked what its face takes of a joint.
pub struct FitRequest {
    pub id: ObjectId,
    pub model: CutModel,
    pub by: CutBy,
    pub joints: Joints,
    /// The same cut as an earlier read made it, where only the joint has changed.
    pub held: Option<Arc<Joinable>>,
    /// Its seam, as that read drew it.
    pub face: Option<Arc<Mesh>>,
}

/// What a cut's face takes of the joint asked.
#[derive(Debug, Clone)]
pub enum FitRead {
    Fits(FitShown),
    /// Why no joint can be built on it.
    Unjoined(JointError),
    /// There is no such cut, for a reason told elsewhere, or the read stopped.
    Nothing,
}

impl FitRead {
    /// Whether the cut would be left without the joint set.
    pub fn is_plain(&self) -> bool {
        match self {
            Self::Fits(shown) => shown.fit.asked > 0 && shown.fit.placed == 0,
            Self::Unjoined(_) => true,
            Self::Nothing => false,
        }
    }
}

/// What goes in and what does not, plate millimetres.
#[derive(Debug, Clone)]
pub struct FitShown {
    pub fit: Fit,
    pub stands: Option<Arc<Mesh>>,
    pub refused: Option<Arc<Mesh>>,
    /// The cut it was read on, to read another joint on.
    pub held: Arc<Joinable>,
    /// The seam itself, to be put down on by hand.
    pub face: Arc<Mesh>,
}

/// A read on its own thread: a knife's cut is a boolean of a second on a large model.
pub type FitJob = Worker<FitRead>;

/// Starts reading what the cut takes. Dropping the job gives it up.
pub fn spawn_fit(request: FitRequest) -> FitJob {
    Worker::spawn(
        move |stop, _| pooled(|| read(&request, stop), |_| FitRead::Nothing),
        || FitRead::Nothing,
    )
}

fn read(request: &FitRequest, stop: &AtomicBool) -> FitRead {
    let held = match &request.held {
        Some(held) => Ok(Arc::clone(held)),
        None => match made(request, stop) {
            Some(made) => made.map(Arc::new),
            None => return FitRead::Nothing,
        },
    };
    match held {
        Ok(held) => read_on(
            held,
            request.face.clone(),
            &request.joints,
            &Nearby::default(),
        ),
        Err(error) => FitRead::Unjoined(error),
    }
}

/// What the cut `held` takes of `joints` beside the `nearby` cuts; `face` is its seam where an
/// earlier read drew it.
pub(super) fn read_on(
    held: Arc<Joinable>,
    face: Option<Arc<Mesh>>,
    joints: &Joints,
    nearby: &Nearby,
) -> FitRead {
    match held.fit(joints, nearby) {
        Ok((fit, shown)) => {
            let some = |mesh: Mesh| (!mesh.faces.is_empty()).then(|| Arc::new(mesh));
            FitRead::Fits(FitShown {
                fit,
                stands: some(shown.stands),
                refused: some(shown.refused),
                face: face.unwrap_or_else(|| Arc::new(held.face())),
                held,
            })
        }
        Err(error) => FitRead::Unjoined(error),
    }
}

/// The cut made, or why it takes no joint; `None` where there is no such cut.
fn made(request: &FitRequest, stop: &AtomicBool) -> Option<Result<Joinable, JointError>> {
    let asked = || stop.load(Relaxed);
    match &request.by {
        CutBy::Plane(plane) => joinable_cut(&request.model, *plane, request.id)
            .ok()
            .map(Ok),
        CutBy::Line(line) => {
            joinable_line(&request.model, line, Cancel::when(&asked), request.id).ok()
        }
    }
}
