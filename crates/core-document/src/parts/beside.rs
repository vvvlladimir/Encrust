//! Each cut's joint planned beside the others of the same model, in one order the Joints step
//! and the cut both keep; see `docs/design/joints.md`, "Beside other cuts".

use std::sync::Arc;

use core_edit::Joints;
use core_geometry::{FastMap, Mesh};
use core_joint::{Claim, Nearby};

/// One cut as the joints beside it see it.
#[derive(Debug, Clone)]
pub(super) struct BesideCut {
    /// Its loop's place among the loops.
    pub at: usize,
    /// The surface it ran along.
    pub face: Arc<Mesh>,
    /// The cut, by the order made, whose side it was made on.
    pub parent: Option<usize>,
}

/// The cuts of one model in the order made, as their joints are planned beside one another.
#[derive(Debug, Clone, Default)]
pub struct Beside {
    cuts: Vec<BesideCut>,
    children: Vec<Vec<usize>>,
}

impl Beside {
    /// `cuts`, in the order made.
    pub(super) fn new(cuts: Vec<BesideCut>) -> Self {
        let mut children = vec![Vec::new(); cuts.len()];
        for (order, cut) in cuts.iter().enumerate() {
            if let Some(parent) = cut.parent.filter(|parent| *parent < order) {
                children[parent].push(order);
            }
        }
        Self { cuts, children }
    }

    fn descendants(&self, order: usize) -> Vec<usize> {
        let mut later = self.children[order].clone();
        let mut next = 0;
        // Every cut has one parent, so at most one entry per cut is visited.
        while let Some(&cut) = later.get(next) {
            later.extend(&self.children[cut]);
            next += 1;
        }
        later.sort_unstable();
        later
    }

    /// Calls `plan(order, loop's place, nearby)` for each cut asking a joint, by hand first then
    /// as made, beside the claims it answered for those before; see `docs/design/joints.md`.
    pub fn plan_in_turn<'j>(
        &self,
        joints_of: impl Fn(usize) -> &'j Joints,
        mut plan: impl FnMut(usize, usize, &Nearby) -> Vec<Claim>,
    ) {
        let asked: Vec<usize> = (0..self.cuts.len())
            .filter(|order| joints_of(self.cuts[*order].at).kind.is_some())
            .collect();
        let by_hand = |order: &usize| !joints_of(self.cuts[*order].at).at.is_empty();
        let (first, then): (Vec<usize>, Vec<usize>) = asked.into_iter().partition(by_hand);
        let mut claims: Vec<(usize, Claim)> = Vec::new();
        for order in first.into_iter().chain(then) {
            let cut = &self.cuts[order];
            let walls: Vec<&Mesh> = self
                .descendants(order)
                .into_iter()
                .map(|later| &*self.cuts[later].face)
                .collect();
            let nearby = Nearby::new(&cut.face, &walls, &claims);
            let planned = plan(order, cut.at, &nearby);
            claims.extend(planned.into_iter().map(|claim| (cut.at, claim)));
        }
    }
}

/// For each cut that left `sides`, its rest's index and its part's among the pieces, the cut
/// whose side it was made on, by the order made.
pub(super) fn parents(sides: &[[usize; 2]]) -> Vec<Option<usize>> {
    let mut made_by: FastMap<usize, usize> = FastMap::default();
    let mut parents = Vec::with_capacity(sides.len());
    for (order, [piece, part]) in sides.iter().enumerate() {
        parents.push(made_by.get(piece).copied());
        made_by.insert(*piece, order);
        made_by.insert(*part, order);
    }
    parents
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cut_on_a_side_of_another_is_its_child_and_one_beside_it_is_not() {
        // Cut 0 parts piece 0 into 0 and 1; cut 1 parts 1 into 1 and 2; cut 2 parts 0 into 0 and 3.
        assert_eq!(parents(&[[0, 1], [1, 2], [0, 3]]), [None, Some(0), Some(0)]);
        assert_eq!(parents(&[[0, 1], [1, 2], [2, 3]]), [None, Some(0), Some(1)]);
    }

    #[test]
    fn a_cut_stops_at_the_seams_cut_later_within_it_alone() {
        let cut = |parent| BesideCut {
            at: 0,
            face: Arc::default(),
            parent,
        };
        let beside = Beside::new(vec![cut(None), cut(Some(0)), cut(Some(1)), cut(None)]);
        let later: Vec<_> = (0..4).map(|order| beside.descendants(order)).collect();
        assert_eq!(later, [vec![1, 2], vec![2], vec![], vec![]]);
    }
}
