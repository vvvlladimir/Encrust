//! A model cut into parts along loops, found by painting it into parts or given, each loop on
//! the piece it lies on, cuts on separate pieces side by side (`docs/design/segmentation.md`).

use std::ops::ControlFlow;

use core_edit::{CutLine, Joints, LineShape, ObjectId, PartCuts, PartsPrecision};
use core_geometry::{BoundingVolume, DEFAULT_WELD_TOLERANCE, Mesh, weld};
use core_joint::{CutJoined, Dowel, Fit, Joinable, JointError, joinable_along};
use core_segment::{SegmentError, Segmentation, Segments};
use core_volume::{Cancel, LineCut, PartedOff, Step};

use crate::apply::{Applied, Report};
use crate::cut::{CutModel, dowels_beside};
use crate::document::Document;
use crate::error::ApplyError;
use crate::line_cut::{joined_cut, line_model};
use crate::piece::{Piece, Role};

mod in_turn;

use in_turn::{Sides, cut_in_turn};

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
    let join = |at: usize, piece: &Mesh, cut: LineCut| {
        let own = asked.own_joints.get(at).and_then(Option::as_ref);
        let joints = own.unwrap_or(&asked.joints);
        let CutJoined {
            joined, unjoined, ..
        } = joined_cut(piece, cut, Some(joints)).0;
        Sides {
            below: joined.below,
            above: joined.above,
            made: (joined.loose, joined.fit, unjoined),
        }
    };
    let done = cut_in_turn(printed, &loops, &join, cancel, id)?;
    let parts = done.pieces.len();
    if parts < 2 {
        return Err(ApplyError::NoParts(id));
    }
    let made = || done.made.iter().map(|(_, made)| made);
    let short = |fit: &Fit| fit.placed < fit.asked || !fit.changes.is_empty();
    let loose = made().flat_map(|(loose, ..)| loose.clone()).collect();
    let pieces = laid_out(done.pieces, loose);
    let mended = pieces.iter().filter(|piece| piece.mended).count();
    let report = Report::Parts {
        parts,
        placed: made().map(|(_, fit, _)| fit.placed).sum(),
        unjoined: made().filter(|(.., unjoined)| unjoined.is_some()).count(),
        short: made().filter(|(_, fit, _)| short(fit)).count(),
        failed: done.failed,
        mended,
    };
    Ok((pieces, report))
}

/// Each of `loops` cut as [`cut_into_parts`] would cut it, nothing joined, to be asked what its
/// seam takes of a joint; the inner error where it would be left plain, none for a loop that
/// cuts nothing. `id` names the model in the error.
pub fn joinable_parts(
    model: &CutModel,
    loops: &[Vec<CutLine>],
    cancel: Cancel<'_>,
    id: ObjectId,
) -> Result<Vec<Option<Result<Joinable, JointError>>>, ApplyError> {
    let hold = |_: usize, piece: &Mesh, cut: LineCut| {
        let PartedOff { part, rest } = cut.parted;
        let sides = (rest.clone(), part.clone());
        let seam = (cut.toward_part, &cut.seam);
        Sides {
            made: joinable_along(piece.clone(), sides, seam),
            below: rest,
            above: part,
        }
    };
    let done = cut_in_turn(parts_mesh(model, id)?, loops, &hold, cancel, id)?;
    let mut held: Vec<_> = loops.iter().map(|_| None).collect();
    for (at, joinable) in done.made {
        held[at] = Some(joinable);
    }
    Ok(held)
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
    (read.parts(precision.step(), &watch)).map_err(|error| unpainted(error, id))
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
    }
}

/// The loops between the parts `printed`, welded in plate mm, paints into at `precision`, in
/// the order to cut them, each with the rings further into its part to try after it;
/// [`ApplyError::NoParts`] where it has no faces.
pub fn found_loops(
    printed: &Mesh,
    precision: PartsPrecision,
    cancel: Cancel<'_>,
    id: ObjectId,
) -> Result<Vec<Vec<CutLine>>, ApplyError> {
    let painted = read_shape(printed, cancel, id)?;
    let painted = painted_at(&painted, precision, cancel, id)?;
    let loops = loops_between(printed, &painted);
    Ok(loops.into_iter().map(|found| found.rings).collect())
}

/// A loop between two parts to cut along, with the rings to try after it.
#[derive(Debug, Clone, PartialEq)]
pub struct PartsLoop {
    /// The loop, then the same loop further into its part, plate mm.
    pub rings: Vec<CutLine>,
    /// The points of the loop to move it by, by index, rising; an arc's ends among them.
    pub handles: Vec<usize>,
    /// Whether the loop closes, rather than end on a part cut off before.
    pub closed: bool,
    /// The part it takes off, then the one it borders along most of its length.
    pub parts: [u32; 2],
}

/// The loops between the parts of `segments`, painted on `printed`, in the order to cut them.
pub fn loops_between(printed: &Mesh, segments: &Segments) -> Vec<PartsLoop> {
    let ring = |points: Vec<_>| CutLine {
        points,
        shape: LineShape::Loop,
    };
    core_segment::cut_loops(printed, segments)
        .into_iter()
        .map(|found| {
            let mut rings = vec![ring(found.line)];
            rings.extend(found.inward.into_iter().map(ring));
            PartsLoop {
                rings,
                handles: found.handles,
                closed: found.closed,
                parts: found.parts,
            }
        })
        .collect()
}

/// The parts where they were cut, counted from one, and the loose dowels in a row past them.
fn laid_out(meshes: Vec<Mesh>, loose: Vec<Dowel>) -> Vec<Piece> {
    let mut pieces: Vec<Piece> = (meshes.into_iter().enumerate())
        .map(|(index, mesh)| Piece::sound(Role::Part(index + 1), mesh))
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
