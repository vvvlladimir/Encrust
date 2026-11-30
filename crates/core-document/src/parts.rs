//! A model cut into parts along loops, found by painting it into parts or given, each loop on
//! the piece it lies on, cuts on separate pieces side by side (`docs/design/segmentation.md`).

use core_edit::{CutLine, Joints, LineShape, ObjectId, PartCuts};
use core_geometry::{
    BoundingVolume, Bvh, DEFAULT_WELD_TOLERANCE, MendMethod, MendSettings, Mesh, Scalar, mend, weld,
};
use core_joint::Dowel;
use core_volume::Cancel;
use rayon::prelude::*;

use crate::apply::{Applied, Report};
use crate::cut::dowels_beside;
use crate::document::Document;
use crate::error::ApplyError;
use crate::line_cut::{cut_piece, line_model};
use crate::piece::{Piece, Role};

/// How a cut into parts asked for is set.
#[derive(Debug, Clone, Copy)]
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
    let (printed, _) = line_model(document, id)?.placed(id)?;
    let printed = weld(&printed, DEFAULT_WELD_TOLERANCE).mesh;
    let loops = match asked.cuts {
        PartCuts::Found { precision } => found_loops(&printed, *precision, id)?,
        PartCuts::Drawn { loops } => loops.iter().map(|line| vec![line.clone()]).collect(),
    };
    let done = cut_in_turn(printed, &loops, asked, cancel, id)?;
    let parts = done.pieces.len();
    if parts < 2 {
        return Err(ApplyError::NoParts(id));
    }
    let pieces = laid_out(done.pieces, done.loose);
    let mended = pieces.iter().filter(|piece| piece.mended).count();
    let added = document.replace(id, pieces);
    Ok(Applied {
        removed: vec![id],
        added,
        report: Report::Parts {
            parts,
            placed: done.placed,
            unjoined: done.unjoined,
            failed: done.failed,
            mended,
        },
    })
}

/// The loops between the parts `printed`, welded in plate mm, paints into at `precision`, in
/// the order to cut them, each with the rings further into its part to try after it;
/// [`ApplyError::NoParts`] where it has no faces.
pub fn found_loops(
    printed: &Mesh,
    precision: Scalar,
    id: ObjectId,
) -> Result<Vec<Vec<CutLine>>, ApplyError> {
    let tree = core_segment::merge_tree(printed).map_err(|_| ApplyError::NoParts(id))?;
    let segments = tree.parts(precision);
    let ring = |points: Vec<_>| CutLine {
        points,
        shape: LineShape::Loop { bulge: 0.0 },
    };
    Ok(core_segment::cut_loops(printed, &segments)
        .into_iter()
        .map(|found| {
            let mut rings = vec![ring(found.points)];
            rings.extend(found.inward.into_iter().map(ring));
            rings
        })
        .collect())
}

/// The pieces cut so far and what joins them.
#[derive(Default)]
struct Cutting {
    pieces: Vec<Mesh>,
    /// Built for a piece on the first ask, dropped when it is cut.
    bvhs: Vec<Option<Bvh>>,
    /// Whether a piece was mended for a cut that could not read it, which is done once.
    mended: Vec<bool>,
    loose: Vec<Dowel>,
    placed: usize,
    unjoined: usize,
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
        mended: vec![false],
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
            let cut: Vec<_> = wave
                .par_iter()
                .map(|&(at, piece)| {
                    let joints = asked.own_joints.get(at).copied().flatten();
                    let rings = (&loops[at][..], &joints.unwrap_or(asked.joints));
                    let result = first_cut(&cutting.pieces[piece], rings, cancel, id);
                    (at, piece, result)
                })
                .collect();
            for (at, piece, result) in cut {
                cutting.settle((at, piece), result, (&mut waiting, &mut missed))?;
            }
        }
        waiting = missed;
    }
    cutting.failed = waiting;
    Ok(cutting)
}

/// `piece` cut along the first of `rings` that cuts it, joined by `joints`; the last ring's
/// error where none does.
fn first_cut(
    piece: &Mesh,
    (rings, joints): (&[CutLine], &Joints),
    cancel: Cancel<'_>,
    id: ObjectId,
) -> Result<core_joint::CutJoined, ApplyError> {
    let mut failed = ApplyError::LineMissed(id);
    for ring in rings {
        match cut_piece(piece, (ring, Some(joints)), cancel, id) {
            Ok((done, _)) => return Ok(done),
            Err(error @ (ApplyError::LineMissed(_) | ApplyError::BadLine { .. })) => failed = error,
            Err(other) => return Err(other),
        }
    }
    Err(failed)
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

    /// Puts the rest of `piece` in its place and its part after the others, as the exact cut
    /// left them: what it made it reads again, where a mend could turn it unreadable.
    fn took(&mut self, piece: usize, done: core_joint::CutJoined) {
        let joined = done.joined;
        self.pieces[piece] = joined.below;
        self.bvhs[piece] = None;
        self.pieces.push(joined.above);
        self.bvhs.push(None);
        self.mended[piece] = false;
        self.mended.push(false);
        self.loose.extend(joined.loose);
        self.placed += joined.placed;
        self.unjoined += usize::from(done.unjoined.is_some());
    }

    /// Takes what cutting `piece` along loop `at` came to: its sides, or the loop back in
    /// `waiting` once its piece is mended, or in `missed`; any other error stops the cut.
    fn settle(
        &mut self,
        (at, piece): (usize, usize),
        result: Result<core_joint::CutJoined, ApplyError>,
        (waiting, missed): (&mut Vec<usize>, &mut Vec<usize>),
    ) -> Result<(), ApplyError> {
        match result {
            Ok(done) => self.took(piece, done),
            Err(ApplyError::LineMissed(_) | ApplyError::BadLine { .. }) => missed.push(at),
            // A piece an earlier cut left that the exact cut cannot read is mended once and
            // its loop tried again; past that it fails its loop alone.
            Err(ApplyError::NotSolid(_)) if self.pieces.len() > 1 => {
                if self.mend(piece) {
                    waiting.insert(0, at);
                } else {
                    missed.push(at);
                }
            }
            Err(other) => return Err(other),
        }
        Ok(())
    }

    /// Mends `piece` where it has not been since it was cut, as a piece of any cut is (ADR
    /// 0211); whether it was.
    fn mend(&mut self, piece: usize) -> bool {
        if std::mem::replace(&mut self.mended[piece], true) {
            return false;
        }
        mend(
            &mut self.pieces[piece],
            MendMethod::Repair,
            MendSettings::default(),
        );
        self.bvhs[piece] = None;
        true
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
