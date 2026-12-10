//! Which cuts a read moved since the last must make again: the moved ones, those a joint near a
//! moved one reads, and the cuts between those that would be missing near them.

use core_edit::CutLine;

use super::super::{CutSeams, rings_key};
use super::reach::near;

/// What becomes of a loop: its cut, by its place in the last read's cuts, kept or moved; or
/// still cutting nothing.
pub(super) enum Step {
    Kept(usize),
    Moved(usize),
    Missed,
}

/// Each loop's step, the moved cuts paired with the loops gone in their order; none where a
/// loop is new or gone unpaired.
pub(super) fn steps(loops: &[Vec<CutLine>], before: &CutSeams) -> Option<Vec<Step>> {
    let by_rings = before.by_rings();
    let mut used = vec![false; before.cuts.len()];
    let mut steps: Vec<Option<Step>> = Vec::with_capacity(loops.len());
    for rings in loops {
        let found = by_rings.get(&rings_key(rings)).into_iter().flatten();
        let kept = (found.copied()).find(|at| !used[*at] && before.cuts[*at].rings == *rings);
        steps.push(match kept {
            Some(at) => {
                used[at] = true;
                Some(Step::Kept(at))
            }
            None if before.missed.contains(rings) => Some(Step::Missed),
            None => None,
        });
    }
    let gone: Vec<usize> = (0..used.len()).filter(|at| !used[*at]).collect();
    let moved: Vec<usize> = (0..steps.len()).filter(|at| steps[*at].is_none()).collect();
    if moved.len() != gone.len() {
        return None;
    }
    for (at, was) in moved.iter().zip(&gone) {
        steps[*at] = Some(Step::Moved(*was));
    }
    let steps: Vec<Step> = steps.into_iter().collect::<Option<_>>()?;
    let same_order = steps.iter().enumerate().all(|(at, step)| match step {
        Step::Kept(was) | Step::Moved(was) => before.cuts[*was].at == at,
        Step::Missed => true,
    });
    let retry_missed =
        !before.missed.is_empty() && steps.iter().any(|step| matches!(step, Step::Moved(_)));
    (same_order && !retry_missed).then_some(steps)
}

/// The last read's cuts as a tree.
pub(super) struct Tree {
    parents: Vec<Option<usize>>,
}

impl Tree {
    pub(super) fn of(before: &CutSeams) -> Self {
        let by_order: core_geometry::FastMap<usize, usize> = (before.cuts.iter().enumerate())
            .map(|(at, cut)| (cut.order, at))
            .collect();
        let parent = |at: usize| by_order.get(&before.cuts[at].parent?).copied();
        Self {
            parents: (0..before.cuts.len()).map(parent).collect(),
        }
    }

    pub(super) fn ancestors(&self, at: usize) -> impl Iterator<Item = usize> + '_ {
        std::iter::successors(self.parents[at], |&parent| self.parents[parent])
            .take(self.parents.len())
    }
}

/// Which of the last read's cuts are made again, `rings` each cut's loop now, `moved` those
/// whose loop moved.
pub(super) fn remade(
    tree: &Tree,
    rings: &[&[CutLine]],
    moved: &[bool],
    before: &CutSeams,
) -> Vec<bool> {
    let lines = |at: usize| -> Vec<CutLine> {
        let mut lines = before.cuts[at].rings.clone();
        lines.extend_from_slice(rings[at]);
        lines
    };
    let moved_lines: Vec<Option<Vec<CutLine>>> = (0..moved.len())
        .map(|at| moved[at].then(|| lines(at)))
        .collect();
    let mut remade: Vec<bool> = (0..moved.len())
        .map(|at| {
            let mut changed_above = tree.ancestors(at).filter_map(|up| moved_lines[up].as_ref());
            moved[at] || changed_above.any(|line| near(rings[at], line))
        })
        .collect();
    // Each pass that adds a cut adds one of a bounded few, so it ends within their count.
    for _ in 0..moved.len() {
        let mut added = false;
        let made_again: Vec<usize> = (0..remade.len()).filter(|at| remade[*at]).collect();
        for at in made_again {
            let path: Vec<usize> = tree.ancestors(at).collect();
            let Some(top) = path.iter().rposition(|up| remade[*up]) else {
                continue;
            };
            for up in &path[..top] {
                if !remade[*up] && near(rings[at], rings[*up]) {
                    remade[*up] = true;
                    added = true;
                }
            }
        }
        if !added {
            break;
        }
    }
    remade
}
