use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

use core_document::{ApplyError, CutModel, LineAsked, cut_along_line, line_pieces};
use core_edit::{Keep, ObjectId};
use core_geometry::{CutLine, Mesh, Transform, transform_mesh};
use core_joint::Joints;
use core_volume::{Cancel, LinePreview, VolumeError, preview_along};

use crate::highlight::{LIFT_MM, patch};
use crate::i18n::tr;
use crate::job::{CutJob, CutOutcome, Worker, pooled};

/// One model to cut along a line drawn on it, and how.
pub struct LineCutRequest {
    pub id: ObjectId,
    pub model: CutModel,
    /// Plate millimetres.
    pub line: CutLine,
    pub keep: Keep,
    pub joints: Joints,
    pub lay_flat: bool,
}

/// Starts the cut along the line. The thread is detached: it ends on its own.
pub fn spawn_cut_along(request: LineCutRequest) -> CutJob {
    Worker::spawn(
        move |stop, _| pooled(|| cut_along(&request, stop), CutOutcome::Failed),
        || CutOutcome::Failed(tr!("job-thread-stopped-cut")),
    )
}

fn cut_along(request: &LineCutRequest, stop: &AtomicBool) -> CutOutcome {
    let asked = || stop.load(Relaxed);
    let line = LineAsked {
        line: &request.line,
        keep: request.keep,
        joints: request.joints,
        lay_flat: request.lay_flat,
    };
    match cut_along_line(&request.model, &line, Cancel::when(&asked), request.id) {
        Ok((done, up)) => CutOutcome::Cut {
            placed: done.joined.placed,
            bare: done.joined.bare,
            open_loops: 0,
            unjoined: done.unjoined.map(|error| error.to_string()),
            pieces: line_pieces(done.joined, up, &line),
        },
        Err(ApplyError::LineMissed(_)) => CutOutcome::LineMissed,
        Err(ApplyError::BadLine { why, .. }) => CutOutcome::BadLine(why),
        Err(ApplyError::NotSolid(_)) => CutOutcome::NotSolid,
        Err(ApplyError::Undrilled(_)) => CutOutcome::Undrilled,
        Err(error) => CutOutcome::Failed(error.to_string()),
    }
}

/// What a cut along the line drawn would leave each side, as drawn over the model.
#[derive(Debug, Clone, Default)]
pub struct LineShown {
    /// The faces the part would take and those the rest would, in the model's own space,
    /// each stood off its surface.
    pub part: Option<Arc<Mesh>>,
    pub rest: Option<Arc<Mesh>>,
    /// The film a loop spans, plate millimetres; none for a knife or a cut through.
    pub film: Option<Arc<Mesh>>,
    /// The line as the cut runs, plate millimetres.
    pub line: Vec<core_geometry::Vec3>,
}

/// How a preview ended: what it shows, or why the line cannot cut.
#[derive(Debug, Clone)]
pub enum LineRead {
    Shown(LineShown),
    BadLine(core_geometry::CutLineError),
    Failed(String),
}

/// A preview on its own thread: a loop is walked over the model and every face read against
/// the cutter, a second on a model of a million faces.
pub type LineReadJob = Worker<LineRead>;

/// Starts reading what a cut of `mesh`, placed by `transform`, along `line` would leave each
/// side. Dropping the job gives it up.
pub fn spawn_line_read(mesh: Arc<Mesh>, transform: Transform, line: CutLine) -> LineReadJob {
    Worker::spawn(
        move |stop, _| {
            let asked = || stop.load(Relaxed);
            let placed = transform_mesh(&mesh, transform);
            match preview_along(&placed, &line, Cancel::when(&asked)) {
                Ok(preview) => LineRead::Shown(shown(&mesh, preview)),
                Err(VolumeError::CutLine(why)) => LineRead::BadLine(why),
                Err(error) => LineRead::Failed(error.to_string()),
            }
        },
        || LineRead::Failed(tr!("job-thread-stopped-cut")),
    )
}

/// The preview of a cut of `mesh` as patches over it: the part's faces and the others.
fn shown(mesh: &Mesh, preview: LinePreview) -> LineShown {
    let mut in_part = vec![false; mesh.faces.len()];
    for face in &preview.part_faces {
        in_part[*face] = true;
    }
    let rest = (0..mesh.faces.len()).filter(|face| !in_part[*face]);
    LineShown {
        part: patch(mesh, preview.part_faces.iter().copied(), LIFT_MM),
        rest: patch(mesh, rest, LIFT_MM),
        film: (!preview.film.faces.is_empty()).then(|| Arc::new(preview.film)),
        line: preview.line,
    }
}
