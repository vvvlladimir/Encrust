//! Loops moved since the last read, cut again with only the cuts a joint near them reads: a
//! joint reads only what lies near its seam, so a change far from a cut leaves its seam be.

mod plan;
mod reach;

use std::sync::Arc;

use core_edit::{CutLine, ObjectId};
use core_geometry::{Bvh, Mesh};
use core_volume::Cancel;
use rayon::prelude::*;

use super::super::in_turn::nearest_piece;
use super::{CutSeams, KeptCut, Made, Seam};
use crate::error::ApplyError;
use crate::line_cut::line_cut;
use plan::{Step, Tree, remade, steps};

/// The seams of `loops`, the last read's `before` kept but for the cuts a moved loop changes,
/// each made again on the piece its nearest such cut leaves; none where that would not do: a
/// loop new or gone unpaired, or a cut that no longer cuts its piece.
pub(super) fn moved_alone(
    printed: &Arc<Mesh>,
    loops: &[Vec<CutLine>],
    before: &CutSeams,
    cancel: Cancel<'_>,
    id: ObjectId,
) -> Option<Result<CutSeams, ApplyError>> {
    let same_model = (before.printed.as_ref()).is_some_and(|was| Arc::ptr_eq(was, printed));
    let steps = same_model.then(|| steps(loops, before)).flatten()?;
    let count = before.cuts.len();
    let mut rings: Vec<&[CutLine]> = before.cuts.iter().map(|cut| &cut.rings[..]).collect();
    let mut moved = vec![false; count];
    for (at, step) in steps.iter().enumerate() {
        if let Step::Moved(was) = step {
            (rings[*was], moved[*was]) = (&loops[at], true);
        }
    }
    let tree = Tree::of(before);
    let remade = remade(&tree, &rings, &moved, before);
    let made = match made_again(before, &tree, (&rings, &remade), cancel, id)? {
        Ok(made) => made,
        Err(error) => return Some(Err(error)),
    };
    let cuts = kept_cuts(loops, &steps, before, &made);
    let seams: Vec<Option<Seam>> = (cuts.iter())
        .map(|cut| cut.as_ref().map(|cut| cut.made.seam.clone()))
        .collect();
    let missed = (loops.iter().zip(&cuts))
        .filter(|(_, cut)| cut.is_none())
        .map(|(rings, _)| rings.clone())
        .collect();
    Some(Ok(CutSeams {
        seams,
        printed: Some(Arc::clone(printed)),
        cuts: cuts.into_iter().flatten().collect(),
        missed,
    }))
}

/// Each of `loops` as the cut it was before, `made` again where it is; none where it is new.
fn kept_cuts(
    loops: &[Vec<CutLine>],
    steps: &[Step],
    before: &CutSeams,
    made: &[Option<Made>],
) -> Vec<Option<KeptCut>> {
    let kept = |at: usize, step: &Step| -> Option<KeptCut> {
        let (Step::Kept(was) | Step::Moved(was)) = step else {
            return None;
        };
        let old = &before.cuts[*was];
        Some(KeptCut {
            at,
            rings: loops[at].clone(),
            made: made[*was].clone().unwrap_or_else(|| old.made.clone()),
            ..old.clone()
        })
    };
    (steps.iter().enumerate())
        .map(|(at, step)| kept(at, step))
        .collect()
}

/// The cuts `remade` asks made again, in waves: a cut once the nearest cut above it made again
/// is, on the side of it its line lies nearest, else on the piece it was made on.
fn made_again(
    before: &CutSeams,
    tree: &Tree,
    (rings, remade): (&[&[CutLine]], &[bool]),
    cancel: Cancel<'_>,
    id: ObjectId,
) -> Option<Result<Vec<Option<Made>>, ApplyError>> {
    let mut made: Vec<Option<Made>> = vec![None; before.cuts.len()];
    let mut waiting: Vec<usize> = (0..remade.len()).filter(|at| remade[*at]).collect();
    let above = |at: usize| tree.paths[at].iter().find(|up| remade[**up]).copied();
    // Each wave makes at least the waiting cut nearest the root, so it ends within their count.
    for _ in 0..=remade.len() {
        if waiting.is_empty() {
            break;
        }
        if cancel.asked() {
            return Some(Err(ApplyError::Cancelled));
        }
        let ready: Vec<(usize, Option<&Made>)> = (waiting.iter())
            .filter_map(|at| match above(*at) {
                None => Some((*at, None)),
                Some(up) => Some((*at, Some(made[up].as_ref()?))),
            })
            .collect();
        let cut: Result<Vec<Option<(usize, Made)>>, ApplyError> = (ready.par_iter())
            .map(|(at, up)| cut_again(before, (*at, *up), rings[*at], cancel, id))
            .collect();
        let cut: Vec<(usize, Made)> = match cut {
            Ok(cut) => cut.into_iter().collect::<Option<_>>()?,
            Err(error) => return Some(Err(error)),
        };
        for (at, one) in cut {
            made[at] = Some(one);
        }
        waiting.retain(|at| made[*at].is_none());
    }
    waiting.is_empty().then_some(Ok(made))
}

/// Cut `at` made again by its first ring, on the piece it was made on or the side of `up`
/// nearest; none where the ring no longer cuts it.
fn cut_again(
    before: &CutSeams,
    (at, up): (usize, Option<&Made>),
    rings: &[CutLine],
    cancel: Cancel<'_>,
    id: ObjectId,
) -> Result<Option<(usize, Made)>, ApplyError> {
    let Some(line) = rings.first() else {
        return Ok(None);
    };
    let piece = match up {
        None => Arc::clone(&before.cuts[at].made.piece),
        Some(up) => side_of(up, line),
    };
    match line_cut(&piece, line, cancel.unwatched(), id) {
        Ok(cut) => Ok(Some((at, Made::of(&piece, cut)))),
        Err(ApplyError::Cancelled) => Err(ApplyError::Cancelled),
        Err(_) => Ok(None),
    }
}

/// The side of the cut `up` made that `line` lies nearest, as cutting in turn picks a piece.
fn side_of(up: &Made, line: &CutLine) -> Arc<Mesh> {
    let sides = [&up.below, &up.above];
    let bvhs: Vec<Bvh> = sides.par_iter().map(|side| Bvh::build(side)).collect();
    let bvhs: Vec<&Bvh> = bvhs.iter().collect();
    Arc::clone(sides[nearest_piece(&bvhs, line)])
}
