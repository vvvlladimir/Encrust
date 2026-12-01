//! The Cut tool's Parts mode off the drawing thread: a model painted into parts, the loops
//! between them, and the cut along those loops (`docs/design/segmentation.md`).

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

use core_document::{
    ApplyError, CutModel, PartsAsked, PartsLoop, Piece, Report, cut_into_parts, loops_between,
    painted_at, parts_mesh, read_shape,
};
use core_edit::{ObjectId, PartCuts, PartsPrecision};
use core_geometry::{Adjacency, Bvh, Mesh};
use core_joint::Joints;
use core_segment::{Segmentation, Segments};
use core_volume::{Cancel, Progress};

use crate::i18n::tr;
use crate::job::{Worker, pooled};

/// What a model is painted on: what prints, welded in plate mm, read for picking and brushing,
/// and what painting it at any precision starts from.
#[derive(Clone)]
pub struct Paintable {
    /// The model it was read from.
    pub id: ObjectId,
    pub mesh: Arc<Mesh>,
    pub bvh: Arc<Bvh>,
    pub adjacency: Arc<Adjacency>,
    pub segmentation: Arc<Segmentation>,
}

impl std::fmt::Debug for Paintable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Paintable")
            .field("faces", &self.mesh.faces.len())
            .finish_non_exhaustive()
    }
}

/// How reading a model to paint it ended: read, and painted at the precision asked.
#[derive(Debug)]
pub enum PaintRead {
    Read(Paintable, Level),
    Failed(String),
}

/// A model read to be painted, on its own thread: seconds on a figure of a million faces.
pub type PaintJob = Worker<PaintRead>;

/// Starts reading `model` to paint it into parts at `precision`; `id` names it in the error.
pub fn spawn_paint(id: ObjectId, model: CutModel, precision: PartsPrecision) -> PaintJob {
    Worker::spawn(
        move |stop, progress| {
            let asked = || stop.load(Relaxed);
            let cancel = Cancel::when(&asked).reporting(progress);
            let read = || paintable(id, &model, precision, cancel);
            pooled(read, PaintRead::Failed)
        },
        || PaintRead::Failed(tr!("job-thread-stopped-cut")),
    )
}

fn paintable(
    id: ObjectId,
    model: &CutModel,
    precision: PartsPrecision,
    cancel: Cancel<'_>,
) -> PaintRead {
    let read = parts_mesh(model, id).and_then(|mesh| {
        let paintable = paintable_of(id, mesh, cancel)?;
        let level = level_of(id, &paintable.segmentation, precision, cancel)?;
        Ok((paintable, level))
    });
    match read {
        Ok((paintable, level)) => PaintRead::Read(paintable, level),
        Err(error) => PaintRead::Failed(error.to_string()),
    }
}

/// `mesh`, model `id` welded in plate mm, read to be painted into parts.
pub fn paintable_of(id: ObjectId, mesh: Mesh, cancel: Cancel<'_>) -> Result<Paintable, ApplyError> {
    let segmentation = read_shape(&mesh, cancel, id)?;
    Ok(Paintable {
        id,
        bvh: Arc::new(Bvh::build(&mesh)),
        adjacency: Arc::new(Adjacency::of(&mesh)),
        segmentation: Arc::new(segmentation),
        mesh: Arc::new(mesh),
    })
}

/// A model's faces painted at one precision.
#[derive(Debug, Clone)]
pub struct Level {
    pub precision: PartsPrecision,
    pub segments: Segments,
}

/// `segmentation`, model `id` read, painted at `precision`: a second or two on a figure of a
/// million faces.
pub fn level_of(
    id: ObjectId,
    segmentation: &Segmentation,
    precision: PartsPrecision,
    cancel: Cancel<'_>,
) -> Result<Level, ApplyError> {
    let segments = painted_at(segmentation, precision, cancel, id)?;
    Ok(Level {
        precision,
        segments,
    })
}

/// One precision of a model read already, painted on its own thread; none where given up on.
pub type LevelJob = Worker<Option<Level>>;

/// Starts painting what was read of `paintable` at `precision`.
pub fn spawn_level(paintable: &Paintable, precision: PartsPrecision) -> LevelJob {
    let (id, segmentation) = (paintable.id, Arc::clone(&paintable.segmentation));
    Worker::spawn(
        move |stop, progress| {
            let asked = || stop.load(Relaxed);
            let cancel = Cancel::when(&asked).reporting(progress);
            let painted = || level_of(id, &segmentation, precision, cancel).ok();
            pooled(painted, |_| None)
        },
        || None,
    )
}

/// The loops between the parts of a painting, on their own thread.
pub type LoopsJob = Worker<Vec<PartsLoop>>;

/// Starts finding the loops between the parts of `segments`, painted on `mesh`.
pub fn spawn_loops(mesh: Arc<Mesh>, segments: Segments) -> LoopsJob {
    Worker::spawn(
        move |_, _| pooled(|| loops_between(&mesh, &segments), |_| Vec::new()),
        Vec::new,
    )
}

/// One model to cut into parts, and how.
pub struct PartsRequest {
    pub id: ObjectId,
    pub model: CutModel,
    pub cuts: PartCuts,
    pub joints: Joints,
    pub own_joints: Vec<Option<Joints>>,
}

/// How a cut into parts ended.
#[derive(Debug)]
pub enum PartsOutcome {
    Cut {
        pieces: Vec<Piece>,
        report: Report,
    },
    /// No loop cut anything off.
    OnePart,
    NotSolid,
    Failed(String),
}

/// A cut into parts on its own thread, counting the loops cut.
pub type PartsJob = Worker<PartsOutcome>;

/// Starts the cut into parts. The thread is detached: it ends on its own.
pub fn spawn_parts(request: PartsRequest) -> PartsJob {
    Worker::spawn(
        move |stop, progress| pooled(|| parted(&request, stop, progress), PartsOutcome::Failed),
        || PartsOutcome::Failed(tr!("job-thread-stopped-cut")),
    )
}

fn parted(request: &PartsRequest, stop: &AtomicBool, progress: &Progress) -> PartsOutcome {
    let asked = || stop.load(Relaxed);
    let parts = PartsAsked {
        cuts: &request.cuts,
        joints: request.joints.clone(),
        own_joints: &request.own_joints,
    };
    let cancel = Cancel::when(&asked).reporting(progress);
    match cut_into_parts(&request.model, &parts, cancel, request.id) {
        Ok((pieces, report)) => PartsOutcome::Cut { pieces, report },
        Err(ApplyError::NoParts(_)) => PartsOutcome::OnePart,
        Err(ApplyError::NotSolid(_)) => PartsOutcome::NotSolid,
        Err(error) => PartsOutcome::Failed(error.to_string()),
    }
}
