//! A model cut along loops in waves, each loop on the piece it lies on.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

use core_edit::{CutLine, ObjectId};
use core_geometry::{Bvh, FastMap, Mesh, Scalar};
use core_volume::{Cancel, LineCut, Step};
use rayon::prelude::*;

use crate::error::ApplyError;
use crate::line_cut::line_cut;

/// Passes over the loops: a loop that cuts nothing is tried once more after the rest, on the
/// pieces they left.
const TRIES: usize = 2;

/// The two sides of one cut, and what was made of it.
#[derive(Clone)]
pub(super) struct Sides<T> {
    /// The rest.
    pub below: Arc<Mesh>,
    /// The part taken off.
    pub above: Arc<Mesh>,
    pub made: T,
}

/// A loop's sides as an earlier cut made them, each with the piece it was cut from: taken
/// where that piece is cut again, so the cut is not made twice.
pub(super) type Kept<'a, T> = &'a (dyn Fn(&[CutLine]) -> Vec<(Arc<Mesh>, Sides<T>)> + Sync);

/// The pieces cut so far and what was made of each cut.
pub(super) struct Cutting<T> {
    /// Shared with what `join` keeps of a piece, so that keeping one copies nothing.
    pub pieces: Vec<Arc<Mesh>>,
    /// Built for a piece on the first ask, dropped when it is cut.
    bvhs: Vec<Option<Bvh>>,
    /// What was made of each loop that cut something off, with its place in the loops.
    pub made: Vec<(usize, T)>,
    /// Where each of `made` left its rest and its part among `pieces`.
    pub sides: Vec<[usize; 2]>,
    /// The loops that cut nothing, by their place in the loops.
    pub failed: Vec<usize>,
}

/// `printed` cut along `loops` in waves, the first waiting on each piece at once, `join` making
/// each cut's sides; see `docs/design/segmentation.md`, "Cutting".
pub(super) fn cut_in_turn<T: Send + Sync>(
    printed: Arc<Mesh>,
    loops: &[Vec<CutLine>],
    (join, kept): (
        &(impl Fn(usize, &Arc<Mesh>, LineCut) -> Sides<T> + Sync),
        Kept<'_, T>,
    ),
    cancel: Cancel<'_>,
    id: ObjectId,
) -> Result<Cutting<T>, ApplyError> {
    let mut cutting = Cutting {
        pieces: vec![printed],
        bvhs: vec![None],
        made: Vec::new(),
        sides: Vec::new(),
        failed: Vec::new(),
    };
    let mut waiting: Vec<usize> = (0..loops.len()).collect();
    for _try in 0..TRIES {
        let mut missed = Vec::new();
        while !waiting.is_empty() {
            if cancel.asked() {
                return Err(ApplyError::Cancelled);
            }
            let wave = cutting.wave(&waiting, loops, kept);
            let mut selected = wave.iter().map(|(at, ..)| *at).peekable();
            waiting.retain(|at| selected.next_if_eq(at).is_none());
            for (at, piece, result) in cutting.cut_wave(wave, loops, join, cancel, id) {
                cutting.settle((at, piece), result, &mut missed)?;
            }
        }
        waiting = missed;
    }
    cancel.reached(Step::Parting, cutting.made.len(), loops.len());
    cutting.failed = waiting;
    Ok(cutting)
}

/// `piece` cut along a loop's line, the first of `rings`: a ring after it, of a project saved
/// when one was tried further in, would leave the line drawn.
fn first_cut(
    piece: &Mesh,
    rings: &[CutLine],
    cancel: Cancel<'_>,
    id: ObjectId,
) -> Result<LineCut, ApplyError> {
    let line = rings.first().ok_or(ApplyError::LineMissed(id))?;
    line_cut(piece, line, cancel, id)
}

/// A loop to cut in a wave, the piece it lies on, and its sides where kept.
type Waved<T> = (usize, usize, Option<Sides<T>>);

impl<T> Cutting<T> {
    /// The first of `waiting` on each piece, with the piece: the one a kept cut of it was made
    /// on, else the one its points lie nearest.
    fn wave(
        &mut self,
        waiting: &[usize],
        loops: &[Vec<CutLine>],
        kept: Kept<'_, T>,
    ) -> Vec<Waved<T>> {
        let index: FastMap<*const Mesh, usize> = (self.pieces.iter().enumerate())
            .map(|(at, piece)| (Arc::as_ptr(piece), at))
            .collect();
        let mut wave: Vec<Waved<T>> = Vec::new();
        let mut selected = vec![false; self.pieces.len()];
        for &at in waiting {
            let reused = (kept(&loops[at]).into_iter())
                .find_map(|(from, sides)| Some((*index.get(&Arc::as_ptr(&from))?, sides)));
            let (piece, sides) = match reused {
                Some((piece, sides)) => (piece, Some(sides)),
                None => (self.nearest(&loops[at]), None),
            };
            if !std::mem::replace(&mut selected[piece], true) {
                wave.push((at, piece, sides));
            }
        }
        wave
    }

    /// Each loop of `wave` cut on its piece side by side, or its kept sides taken.
    fn cut_wave(
        &self,
        wave: Vec<Waved<T>>,
        loops: &[Vec<CutLine>],
        join: &(impl Fn(usize, &Arc<Mesh>, LineCut) -> Sides<T> + Sync),
        cancel: Cancel<'_>,
        id: ObjectId,
    ) -> Vec<(usize, usize, Result<Sides<T>, ApplyError>)>
    where
        T: Send + Sync,
    {
        cancel.reached(Step::Parting, self.made.len(), loops.len());
        let inner = cancel.unwatched();
        let so_far = AtomicUsize::new(self.made.len());
        (wave.into_par_iter())
            .map(|(at, piece, sides)| {
                let mesh = &self.pieces[piece];
                let result = match sides {
                    Some(sides) => Ok(sides),
                    None => first_cut(mesh, &loops[at], inner, id).map(|cut| join(at, mesh, cut)),
                };
                if result.is_ok() {
                    let done = so_far.fetch_add(1, Relaxed) + 1;
                    cancel.reached(Step::Parting, done, loops.len());
                }
                (at, piece, result)
            })
            .collect()
    }

    /// The piece `rings`' first line lies nearest, the BVHs built on the first ask.
    fn nearest(&mut self, rings: &[CutLine]) -> usize {
        let Some(ring) = rings.first().filter(|_| self.pieces.len() > 1) else {
            return 0;
        };
        for (bvh, piece) in self.bvhs.iter_mut().zip(&self.pieces) {
            bvh.get_or_insert_with(|| Bvh::build(piece));
        }
        let bvhs: Vec<&Bvh> = self.bvhs.iter().flatten().collect();
        nearest_piece(&bvhs, ring)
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
                self.sides.push([piece, self.pieces.len() - 1]);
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
pub(super) fn nearest_piece(bvhs: &[&Bvh], line: &CutLine) -> usize {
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
