//! The Cut tool's Parts mode off the drawing thread: a model painted into parts, the loops
//! between them, and the cut along those loops (`docs/design/segmentation.md`).

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

use core_document::{
    ApplyError, CutModel, PartsAsked, PartsLoop, Piece, Report, cut_into_parts, loops_between,
    parts_mesh,
};
use core_edit::{ObjectId, PartCuts};
use core_geometry::{Adjacency, Bvh, Mesh};
use core_joint::Joints;
use core_segment::{MergeTree, SegmentError, Segments};
use core_volume::{Cancel, Progress};

use crate::i18n::tr;
use crate::job::{Worker, pooled};

/// What a model is painted on: what prints, welded in plate mm, read for picking and brushing,
/// and how its patches join into parts.
#[derive(Clone)]
pub struct Paintable {
    pub mesh: Arc<Mesh>,
    pub bvh: Arc<Bvh>,
    pub adjacency: Arc<Adjacency>,
    pub tree: Arc<MergeTree>,
}

impl std::fmt::Debug for Paintable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Paintable")
            .field("faces", &self.mesh.faces.len())
            .finish_non_exhaustive()
    }
}

/// How reading a model to paint it ended.
#[derive(Debug)]
pub enum PaintRead {
    Read(Paintable),
    Failed(String),
}

/// The merge tree of a model on its own thread: seconds on a figure of a million faces.
pub type PaintJob = Worker<PaintRead>;

/// Starts reading `model` to paint it into parts; `id` names it in the error.
pub fn spawn_paint(id: ObjectId, model: CutModel) -> PaintJob {
    Worker::spawn(
        move |_, _| pooled(|| paintable(id, &model), PaintRead::Failed),
        || PaintRead::Failed(tr!("job-thread-stopped-cut")),
    )
}

fn paintable(id: ObjectId, model: &CutModel) -> PaintRead {
    let read = parts_mesh(model, id)
        .map_err(|error| error.to_string())
        .and_then(|mesh| paintable_of(mesh).map_err(|error| error.to_string()));
    match read {
        Ok(paintable) => PaintRead::Read(paintable),
        Err(why) => PaintRead::Failed(why),
    }
}

/// `mesh`, welded in plate mm, read to be painted into parts.
pub fn paintable_of(mesh: Mesh) -> Result<Paintable, SegmentError> {
    let tree = core_segment::merge_tree(&mesh)?;
    Ok(Paintable {
        bvh: Arc::new(Bvh::build(&mesh)),
        adjacency: Arc::new(Adjacency::of(&mesh)),
        tree: Arc::new(tree),
        mesh: Arc::new(mesh),
    })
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
        joints: request.joints,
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
