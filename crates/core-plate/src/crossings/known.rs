//! What a search found for each pair of bodies, so the next one asks only the pairs a move
//! changed (ADR 0502).

use std::sync::Arc;

use core_geometry::{Aabb, FastMap, Vec3};

use super::Body;

/// What one pair of bodies meets at: places round faces lying on each other or a body inside
/// the other, and the seam their faces cut, plate mm; both empty for a pair that does not meet.
pub(super) type Met = (Vec<Aabb>, Vec<[Vec3; 2]>);

/// What each pair of bodies with a key was last found to do, held for the next search.
#[derive(Debug, Clone, Default)]
pub struct Known {
    pairs: FastMap<[u64; 2], Arc<Met>>,
}

impl Known {
    /// What `pair` of `bodies` was found to do, or `None` where it was not asked or a body has
    /// no key.
    pub(super) fn get(&self, bodies: &[Body<'_>], pair: [usize; 2]) -> Option<Arc<Met>> {
        self.pairs.get(&keys(bodies, pair)?).cloned()
    }

    /// What `met_by` says of each of `pairs` whose bodies have keys, and nothing else.
    pub(super) fn of(
        bodies: &[Body<'_>],
        pairs: impl Iterator<Item = [usize; 2]>,
        met_by: impl Fn([usize; 2]) -> Arc<Met>,
    ) -> Self {
        let pairs = pairs
            .filter_map(|pair| Some((keys(bodies, pair)?, met_by(pair))))
            .collect();
        Self { pairs }
    }
}

/// The keys of `pair`'s bodies, lower first, as a pair is the same either way round.
fn keys(bodies: &[Body<'_>], [one, other]: [usize; 2]) -> Option<[u64; 2]> {
    let (one, other) = (bodies[one].key?, bodies[other].key?);
    Some([one.min(other), one.max(other)])
}
