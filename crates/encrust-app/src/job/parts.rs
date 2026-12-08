//! The Cut tool's Parts mode off the drawing thread: a model painted into parts, the loops
//! between them, and the cut along those loops (`docs/design/segmentation.md`).

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

use core_document::{
    ApplyError, CutModel, PartsAsked, PartsLoop, Piece, Report, cut_into_parts, loops_between,
    painted_at, parts_mesh, read_shape,
};
use core_edit::{ObjectId, PartCuts, PartsPrecision};
use core_geometry::{Adjacency, Bvh, Mesh, Vec3};
use core_joint::Joints;
use core_segment::{MovedCut, Segmentation, Segments, recut};
use core_volume::{Cancel, Progress, walked_along};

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
        move |_, _| {
            pooled(
                || loops_between(&mesh, &segments).unwrap_or_default(),
                |_| Vec::new(),
            )
        },
        Vec::new,
    )
}

/// A line to walk over a painted model: its points in plate mm, and whether it closes.
#[derive(Debug, Clone, PartialEq)]
pub struct Walk {
    pub points: Vec<Vec3>,
    pub closed: bool,
}

/// Lines walked over a painted model, on their own thread; none for one that could not be.
pub type WalkJob = Worker<Vec<Option<Vec<Vec3>>>>;

/// Starts walking `lines` over the surface of `paintable`.
pub fn spawn_walk(paintable: &Paintable, lines: Vec<Walk>) -> WalkJob {
    let (mesh, adjacency) = (
        Arc::clone(&paintable.mesh),
        Arc::clone(&paintable.adjacency),
    );
    let bvh = Arc::clone(&paintable.bvh);
    Worker::spawn(
        move |stop, _| {
            let walked = |line: &Walk| {
                let asked = || stop.load(Relaxed);
                let read = (&*mesh, &*adjacency, &*bvh);
                let walked = walked_along(read, &line.points, line.closed, Cancel::when(&asked));
                walked.ok().map(|walked| walked.points)
            };
            // One at a time: `Adjacency::joins` fills a lock with rayon, and a walk stolen
            // meanwhile would wait on the lock its own thread holds.
            pooled(|| lines.iter().map(walked).collect(), |_| Vec::new())
        },
        Vec::new,
    )
}

/// A painting redrawn along a moved cut, on its own thread: the faces that change part, none
/// where the cut no longer parts the model.
pub type RecutJob = Worker<Option<Vec<(usize, u32)>>>;

/// Starts redrawing `part_of_face`, painted on `paintable`, along `cut`.
pub fn spawn_recut(paintable: &Paintable, part_of_face: Vec<u32>, cut: MovedCut) -> RecutJob {
    let (mesh, adjacency) = (
        Arc::clone(&paintable.mesh),
        Arc::clone(&paintable.adjacency),
    );
    let bvh = Arc::clone(&paintable.bvh);
    let recut = move || recut((&mesh, &adjacency, &bvh), &part_of_face, &cut);
    Worker::spawn(move |_, _| pooled(recut, |_| None), || None)
}

/// What a cut into parts cuts along, and what joins each seam: its own joint where set, else
/// that of every seam.
#[derive(Debug, Clone)]
pub struct PartsCut {
    pub cuts: PartCuts,
    pub joints: Joints,
    pub own_joints: Vec<Option<Joints>>,
}

/// One model to cut into parts, and how.
pub struct PartsRequest {
    pub id: ObjectId,
    pub model: CutModel,
    pub cut: PartsCut,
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
        cuts: &request.cut.cuts,
        joints: request.cut.joints.clone(),
        own_joints: &request.cut.own_joints,
    };
    let cancel = Cancel::when(&asked).reporting(progress);
    match cut_into_parts(&request.model, &parts, cancel, request.id) {
        Ok((pieces, report)) => PartsOutcome::Cut { pieces, report },
        Err(ApplyError::NoParts(_)) => PartsOutcome::OnePart,
        Err(ApplyError::NotSolid(_)) => PartsOutcome::NotSolid,
        Err(error) => PartsOutcome::Failed(error.to_string()),
    }
}
