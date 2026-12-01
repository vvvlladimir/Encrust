//! A model cut into parts along loops, found by painting it into parts or given, each loop on
//! the piece it lies on, cuts on separate pieces side by side (`docs/design/segmentation.md`).

use std::ops::ControlFlow;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

use core_edit::{CutLine, Joints, LineShape, ObjectId, PartCuts, PartsPrecision};
use core_geometry::{BoundingVolume, Bvh, CLEAN_MM, DEFAULT_WELD_TOLERANCE, Mesh, Scalar, weld};
use core_joint::Dowel;
use core_segment::{SegmentError, Segmentation, Segments};
use core_volume::{Cancel, LineCut, Step};
use rayon::prelude::*;

use crate::apply::{Applied, Report};
use crate::cut::{CutModel, dowels_beside};
use crate::document::Document;
use crate::error::ApplyError;
use crate::line_cut::{joined_cut, line_cut, line_model};
use crate::piece::{Piece, Role};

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
    let done = cut_in_turn(printed, &loops, asked, cancel, id)?;
    let parts = done.pieces.len();
    if parts < 2 {
        return Err(ApplyError::NoParts(id));
    }
    let pieces = laid_out(done.pieces, done.loose);
    let mended = pieces.iter().filter(|piece| piece.mended).count();
    let report = Report::Parts {
        parts,
        placed: done.placed,
        unjoined: done.unjoined,
        short: done.short,
        failed: done.failed,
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
            let mut rings = vec![ring(found.points)];
            rings.extend(found.inward.into_iter().map(ring));
            PartsLoop {
                rings,
                parts: found.parts,
            }
        })
        .collect()
}

/// The pieces cut so far and what joins them.
#[derive(Default)]
struct Cutting {
    pieces: Vec<Mesh>,
    /// Built for a piece on the first ask, dropped when it is cut.
    bvhs: Vec<Option<Bvh>>,
    loose: Vec<Dowel>,
    placed: usize,
    unjoined: usize,
    short: usize,
    /// The loops that have cut something off.
    cut: usize,
    /// The loops that cut nothing, by their place in the loops.
    failed: Vec<usize>,
}

/// `printed` cut along each of `loops` in waves: each wave cuts the first loop waiting on each
/// piece, side by side, trying its rings in turn. A loop none of whose rings leaves something on
/// both sides waits for one second try at the end, as a ring's first loop does; one that fails
/// then is reported.
fn cut_in_turn(
    printed: Mesh,
    loops: &[Vec<CutLine>],
    asked: &PartsAsked<'_>,
    cancel: Cancel<'_>,
    id: ObjectId,
) -> Result<Cutting, ApplyError> {
    let mut cutting = Cutting {
        pieces: vec![printed],
        bvhs: vec![None],
        ..Cutting::default()
    };
    let mut waiting: Vec<usize> = (0..loops.len()).collect();
    for _try in 0..2 {
        let mut missed = Vec::new();
        while !waiting.is_empty() {
            if cancel.asked() {
                return Err(ApplyError::Cancelled);
            }
            let wave = cutting.wave(&waiting, loops);
            waiting.retain(|at| !wave.iter().any(|(taken, _)| taken == at));
            cancel.reached(Step::Parting, cutting.cut, loops.len());
            let inner = cancel.unwatched();
            let so_far = AtomicUsize::new(cutting.cut);
            let cut: Vec<_> = wave
                .par_iter()
                .map(|&(at, piece)| {
                    let own = asked.own_joints.get(at).and_then(Option::as_ref);
                    let rings = (&loops[at][..], own.unwrap_or(&asked.joints));
                    let result = first_cut(&cutting.pieces[piece], rings, inner, id);
                    if result.is_ok() {
                        let done = so_far.fetch_add(1, Relaxed) + 1;
                        cancel.reached(Step::Parting, done, loops.len());
                    }
                    (at, piece, result)
                })
                .collect();
            for (at, piece, result) in cut {
                cutting.settle((at, piece), result, &mut missed)?;
            }
        }
        waiting = missed;
    }
    cancel.reached(Step::Parting, cutting.cut, loops.len());
    cutting.failed = waiting;
    Ok(cutting)
}

/// `piece` cut along the first of `rings` that cuts it cleanly, or else the cleanest, joined by
/// `joints`; the last ring's error where none cuts it.
fn first_cut(
    piece: &Mesh,
    (rings, joints): (&[CutLine], &Joints),
    cancel: Cancel<'_>,
    id: ObjectId,
) -> Result<core_joint::CutJoined, ApplyError> {
    let mut failed = ApplyError::LineMissed(id);
    let mut best: Option<LineCut> = None;
    for ring in rings {
        match line_cut(piece, ring, cancel, id) {
            Ok(cut) => {
                let is_clean = cut.proud_mm <= CLEAN_MM;
                if best
                    .as_ref()
                    .is_none_or(|best| cut.proud_mm < best.proud_mm)
                {
                    best = Some(cut);
                }
                if is_clean {
                    break;
                }
            }
            Err(
                error @ (ApplyError::LineMissed(_)
                | ApplyError::BadLine { .. }
                | ApplyError::NotSolid(_)),
            ) => failed = error,
            Err(other) => return Err(other),
        }
    }
    let cut = best.ok_or(failed)?;
    Ok(joined_cut(piece, cut, Some(joints)).0)
}

impl Cutting {
    /// The first of `waiting` on each piece, with the piece: the one its points lie nearest.
    fn wave(&mut self, waiting: &[usize], loops: &[Vec<CutLine>]) -> Vec<(usize, usize)> {
        for (bvh, piece) in self.bvhs.iter_mut().zip(&self.pieces) {
            bvh.get_or_insert_with(|| Bvh::build(piece));
        }
        let bvhs: Vec<&Bvh> = self.bvhs.iter().flatten().collect();
        let mut wave: Vec<(usize, usize)> = Vec::new();
        for &at in waiting {
            let piece = loops[at]
                .first()
                .map_or(0, |ring| nearest_piece(&bvhs, ring));
            if !wave.iter().any(|(_, taken)| *taken == piece) {
                wave.push((at, piece));
            }
        }
        wave
    }

    /// Puts the rest of `piece` in its place and its part after the others.
    fn took(&mut self, piece: usize, done: core_joint::CutJoined) {
        let joined = done.joined;
        self.cut += 1;
        self.pieces[piece] = joined.below;
        self.bvhs[piece] = None;
        self.pieces.push(joined.above);
        self.bvhs.push(None);
        self.loose.extend(joined.loose);
        let fit = &joined.fit;
        self.placed += fit.placed;
        self.short += usize::from(fit.placed < fit.asked || !fit.changes.is_empty());
        self.unjoined += usize::from(done.unjoined.is_some());
    }

    /// Takes what cutting `piece` along loop `at` came to: its sides, or the loop in `missed`;
    /// any other error stops the cut.
    fn settle(
        &mut self,
        (at, piece): (usize, usize),
        result: Result<core_joint::CutJoined, ApplyError>,
        missed: &mut Vec<usize>,
    ) -> Result<(), ApplyError> {
        match result {
            Ok(done) => self.took(piece, done),
            // A hole on one loop's way is no reason to leave the other parts uncut.
            Err(
                ApplyError::LineMissed(_) | ApplyError::BadLine { .. } | ApplyError::NotSolid(_),
            ) => missed.push(at),
            Err(other) => return Err(other),
        }
        Ok(())
    }
}

/// The piece whose surface `line`'s points lie nearest on the whole, the first where two tie.
fn nearest_piece(bvhs: &[&Bvh], line: &CutLine) -> usize {
    let off = |bvh: &Bvh| -> Scalar {
        (line.points.iter())
            .map(|point| {
                bvh.closest(*point)
                    .map_or(Scalar::MAX, |closest| closest.distance)
            })
            .sum()
    };
    (0..bvhs.len())
        .map(|piece| (piece, off(bvhs[piece])))
        .min_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)))
        .map_or(0, |(piece, _)| piece)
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
