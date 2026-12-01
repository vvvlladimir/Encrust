//! A model cut along loops in waves, each loop on the piece it lies on.

use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

use core_edit::{CutLine, ObjectId};
use core_geometry::{Bvh, CLEAN_MM, Mesh, Scalar};
use core_volume::{Cancel, LineCut, Step};
use rayon::prelude::*;

use crate::error::ApplyError;
use crate::line_cut::line_cut;

/// The two sides of one cut, and what was made of it.
pub(super) struct Sides<T> {
    /// The rest.
    pub below: Mesh,
    /// The part taken off.
    pub above: Mesh,
    pub made: T,
}

/// The pieces cut so far and what was made of each cut.
pub(super) struct Cutting<T> {
    pub pieces: Vec<Mesh>,
    /// Built for a piece on the first ask, dropped when it is cut.
    bvhs: Vec<Option<Bvh>>,
    /// What was made of each loop that cut something off, with its place in the loops.
    pub made: Vec<(usize, T)>,
    /// The loops that cut nothing, by their place in the loops.
    pub failed: Vec<usize>,
}

/// `printed` cut along each of `loops` in waves: each wave cuts the first loop waiting on each
/// piece, side by side, trying its rings in turn, and `join` makes its sides of the cut. A loop
/// none of whose rings leaves something on both sides waits for one second try at the end, as a
/// ring's first loop does; one that fails then is told.
pub(super) fn cut_in_turn<T: Send + Sync>(
    printed: Mesh,
    loops: &[Vec<CutLine>],
    join: &(impl Fn(usize, &Mesh, LineCut) -> Sides<T> + Sync),
    cancel: Cancel<'_>,
    id: ObjectId,
) -> Result<Cutting<T>, ApplyError> {
    let mut cutting = Cutting {
        pieces: vec![printed],
        bvhs: vec![None],
        made: Vec::new(),
        failed: Vec::new(),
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
            cancel.reached(Step::Parting, cutting.made.len(), loops.len());
            let inner = cancel.unwatched();
            let so_far = AtomicUsize::new(cutting.made.len());
            let cut: Vec<_> = wave
                .par_iter()
                .map(|&(at, piece)| {
                    let mesh = &cutting.pieces[piece];
                    let result = first_cut(mesh, &loops[at], inner, id);
                    let result = result.map(|cut| join(at, mesh, cut));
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
    cancel.reached(Step::Parting, cutting.made.len(), loops.len());
    cutting.failed = waiting;
    Ok(cutting)
}

/// `piece` cut along the first of `rings` that cuts it cleanly, or else the cleanest; the last
/// ring's error where none cuts it.
fn first_cut(
    piece: &Mesh,
    rings: &[CutLine],
    cancel: Cancel<'_>,
    id: ObjectId,
) -> Result<LineCut, ApplyError> {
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
    best.ok_or(failed)
}

impl<T> Cutting<T> {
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

    /// Takes what cutting `piece` along loop `at` came to: its rest in its place and its part
    /// after the others, or the loop in `missed`; any other error stops the cut.
    fn settle(
        &mut self,
        (at, piece): (usize, usize),
        result: Result<Sides<T>, ApplyError>,
        missed: &mut Vec<usize>,
    ) -> Result<(), ApplyError> {
        match result {
            Ok(sides) => {
                self.pieces[piece] = sides.below;
                self.bvhs[piece] = None;
                self.pieces.push(sides.above);
                self.bvhs.push(None);
                self.made.push((at, sides.made));
            }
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
