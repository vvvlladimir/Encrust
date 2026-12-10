//! A model cut into parts along loops, found by painting it into parts or given, each loop on
//! the piece it lies on, cuts on separate pieces side by side (`docs/design/segmentation.md`).

use std::ops::ControlFlow;
use std::sync::Arc;

use core_edit::{CutLine, Edit, Joints, LineShape, ObjectId, PartCuts, PartsPrecision};
use core_engine::project::PieceRole;
use core_geometry::{BoundingVolume, DEFAULT_WELD_TOLERANCE, Mesh, weld};
use core_joint::{Dowel, Fit};
use core_segment::{PartCount, SegmentError, Segmentation, Segments};
use core_volume::{Cancel, Step};

use crate::apply::{Applied, PartJoint, Report};
use crate::cut::{CutModel, dowels_beside};
use crate::document::Document;
use crate::error::ApplyError;
use crate::line_cut::line_model;
use crate::piece::{Piece, Role};

mod beside;
mod in_turn;
mod joined;
mod seams;

pub use beside::Beside;
use joined::{SeamJoined, joined_parts};
pub use seams::{CutSeams, Seam, joinable_parts};

/// The pieces a share done is counted in.
const COUNTED_IN: usize = 1000;

/// How a cut into parts asked for is set.
#[derive(Debug, Clone)]
pub struct PartsAsked<'a> {
    pub cuts: &'a PartCuts,
    pub joints: Joints,
    /// A loop's own joints, by its place in the loops cut, where set.
    pub own_joints: &'a [Option<Joints>],
}

impl<'a> PartsAsked<'a> {
    /// What a cut into parts asks; `None` for any other edit.
    pub fn of(edit: &'a Edit) -> Option<Self> {
        let Edit::Parts {
            cuts,
            joints,
            own_joints,
            ..
        } = edit
        else {
            return None;
        };
        Some(Self {
            cuts,
            joints: joints.clone(),
            own_joints,
        })
    }
}

/// Replaces `id` by the parts its loops cut it into, joined as `asked` says; one edit, so one
/// undo puts the model back whole.
pub(crate) fn apply_parts(
    document: &mut Document,
    id: ObjectId,
    asked: &PartsAsked<'_>,
    cancel: Cancel<'_>,
) -> Result<Applied, ApplyError> {
    let (pieces, report) = cut_into_parts(&line_model(document, id)?, asked, cancel, id)?;
    let added = document.replace(id, pieces);
    Ok(Applied {
        removed: vec![id],
        added,
        report,
    })
}

/// `model` cut into the parts its loops part it into, joined as `asked` says, standing where
/// they were cut, with what the cut came to; `id` names it in the error. Counts the loops cut
/// as [`Step::Parting`].
pub fn cut_into_parts(
    model: &CutModel,
    asked: &PartsAsked<'_>,
    cancel: Cancel<'_>,
    id: ObjectId,
) -> Result<(Vec<Piece>, Report), ApplyError> {
    let printed = parts_mesh(model, id)?;
    let loops = match asked.cuts {
        PartCuts::Found { precision } => found_loops(&printed, *precision, cancel.unwatched(), id)?,
        PartCuts::Drawn { loops } => loops.clone(),
    };
    let joints_of = |at: usize| {
        let own = asked.own_joints.get(at).and_then(Option::as_ref);
        own.unwrap_or(&asked.joints).clone()
    };
    let joined = joined_parts(Arc::new(printed), &loops, &joints_of, cancel, id)?;
    let lines = (loops.iter())
        .map(|rings| {
            rings
                .first()
                .map_or_else(Vec::new, |ring| ring.points.clone())
        })
        .collect();
    let parts = joined.meshes.len();
    if parts < 2 {
        return Err(ApplyError::NoParts(id));
    }
    let seams = &joined.seams;
    let bare = |seam: &&SeamJoined| {
        seam.unjoined.is_some() || (seam.fit.asked > 0 && seam.fit.placed == 0)
    };
    let short = |fit: &Fit| fit.placed < fit.asked || !fit.changes.is_empty();
    let (placed, unjoined, short) = (
        seams.iter().map(|seam| seam.fit.placed).sum(),
        seams.iter().filter(bare).count(),
        (seams.iter())
            .filter(|seam| !bare(seam) && short(&seam.fit))
            .count(),
    );
    let (mut loose, mut joints) = (Vec::new(), Vec::new());
    for seam in joined.seams {
        loose.extend(seam.loose);
        if seam.fit.asked > 0 || seam.unjoined.is_some() {
            joints.push(PartJoint {
                loop_index: seam.at,
                fit: seam.fit,
                unjoined: seam.unjoined,
            });
        }
    }
    joints.sort_unstable_by_key(|joint| joint.loop_index);
    let pieces = parts_laid_out(joined.meshes, loose);
    let mended = pieces.iter().filter(|piece| piece.mended).count();
    let report = Report::Parts {
        parts,
        placed,
        unjoined,
        short,
        failed: joined.failed,
        loops: lines,
        joints,
        mended,
    };
    Ok((pieces, report))
}

/// What of `model` is painted into parts and cut: what prints, in plate mm, welded so its
/// faces meet across shared edges; `id` names it in the error.
pub fn parts_mesh(model: &CutModel, id: ObjectId) -> Result<Mesh, ApplyError> {
    let (printed, _) = model.placed(id)?;
    Ok(weld(&printed, DEFAULT_WELD_TOLERANCE).mesh)
}

/// `printed`, welded in plate mm, read to be painted into parts at any precision, counted as
/// [`Step::Surveying`]; [`ApplyError::NoParts`] where it has no faces.
pub fn read_shape(
    printed: &Mesh,
    cancel: Cancel<'_>,
    id: ObjectId,
) -> Result<Segmentation, ApplyError> {
    let watch = |share| told(cancel, Step::Surveying, share);
    core_segment::segment(printed, &watch).map_err(|error| unpainted(error, id))
}

/// What was read, painted at `precision`, counted as [`Step::Painting`].
pub fn painted_at(
    read: &Segmentation,
    precision: PartsPrecision,
    cancel: Cancel<'_>,
    id: ObjectId,
) -> Result<Segments, ApplyError> {
    let watch = |share| told(cancel, Step::Painting, share);
    let count = match precision {
        PartsPrecision::Low => PartCount::Fewest,
        PartsPrecision::Middle => PartCount::Middle,
        PartsPrecision::High => PartCount::Most,
    };
    (read.parts(count, &watch)).map_err(|error| unpainted(error, id))
}

/// Counts `share` of `step` done, and breaks where the run was given up.
fn told(cancel: Cancel<'_>, step: Step, share: f32) -> ControlFlow<()> {
    cancel.reached(step, (share * COUNTED_IN as f32) as usize, COUNTED_IN);
    if cancel.asked() {
        ControlFlow::Break(())
    } else {
        ControlFlow::Continue(())
    }
}

fn unpainted(error: SegmentError, id: ObjectId) -> ApplyError {
    match error {
        SegmentError::NoFaces => ApplyError::NoParts(id),
        SegmentError::GivenUp => ApplyError::Cancelled,
        other @ SegmentError::OtherMesh { .. } => ApplyError::Failed {
            object: id,
            reason: other.to_string(),
        },
    }
}

/// The loops between the parts `printed`, welded in plate mm, paints into at `precision`, in
/// the order to cut them, each as the one ring a drawn loop is kept as;
/// [`ApplyError::NoParts`] where it has no faces.
pub fn found_loops(
    printed: &Mesh,
    precision: PartsPrecision,
    cancel: Cancel<'_>,
    id: ObjectId,
) -> Result<Vec<Vec<CutLine>>, ApplyError> {
    let painted = read_shape(printed, cancel, id)?;
    let painted = painted_at(&painted, precision, cancel, id)?;
    let loops = loops_between(printed, &painted).map_err(|error| unpainted(error, id))?;
    Ok(loops.into_iter().map(|found| vec![found.line]).collect())
}

/// The loops object `id` of `document` is cut into parts along at `precision`, as
/// [`PartCuts::Found`] cuts it; [`ApplyError::NoObject`] where it is not there.
pub fn loops_of(
    document: &Document,
    id: ObjectId,
    precision: PartsPrecision,
    cancel: Cancel<'_>,
) -> Result<Vec<Vec<CutLine>>, ApplyError> {
    let printed = parts_mesh(&line_model(document, id)?, id)?;
    found_loops(&printed, precision, cancel, id)
}

/// A loop between two parts to cut along.
#[derive(Debug, Clone, PartialEq)]
pub struct PartsLoop {
    /// The loop, plate mm.
    pub line: CutLine,
    /// The points of the loop to move it by, by index, rising; an arc's ends among them.
    pub handles: Vec<usize>,
    /// Whether the loop closes, rather than end on a part cut off before.
    pub closed: bool,
    /// The part it takes off, then the one it borders along most of its length.
    pub parts: [u32; 2],
}

/// The loops between the parts of `segments`, painted on `printed`, in the order to cut them;
/// [`SegmentError::OtherMesh`] where they paint another mesh.
pub fn loops_between(printed: &Mesh, segments: &Segments) -> Result<Vec<PartsLoop>, SegmentError> {
    let found = core_segment::cut_loops(printed, segments)?;
    Ok((found.into_iter())
        .map(|found| PartsLoop {
            line: CutLine {
                points: found.line,
                shape: LineShape::Loop,
            },
            handles: found.handles,
            closed: found.closed,
            parts: found.parts,
        })
        .collect())
}

/// The parts where they were cut, counted from one, and the loose dowels in a row past them.
fn parts_laid_out(meshes: Vec<Mesh>, loose: Vec<Dowel>) -> Vec<Piece> {
    let mut pieces: Vec<Piece> = (meshes.into_iter().enumerate())
        .map(|(index, mesh)| Piece::sound(Role::Made(PieceRole::Part(index + 1)), mesh))
        .collect();
    let bounds = (pieces.iter())
        .filter_map(|piece| piece.mesh.aabb())
        .reduce(|all, one| all.merged(&one));
    if let Some(bounds) = bounds {
        pieces.extend(dowels_beside(&bounds, loose));
    }
    pieces
}

#[cfg(test)]
mod tests;
