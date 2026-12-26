use rayon::prelude::*;

use super::ModelSupports;
use crate::edit::newly_blocked;
use crate::{Placed, Profiles};
use core_geometry::{Scalar, Vec3};

/// How far, mm on the plate, a mended surface may lie from where a tip met the old one and still
/// hold it: a stitched seam bends a face by less, and a tip reaches deeper into the model.
const HOLDS_MM: Scalar = 0.05;

/// What a mended surface did to the supports standing on it, counted in tips.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Resurfaced {
    /// Taken away, the surface they touched being gone.
    pub removed: usize,
    /// Frozen ones handed back to growth: the new surface is in their way, or took their footing.
    pub regrown: usize,
}

impl std::ops::AddAssign for Resurfaced {
    fn add_assign(&mut self, more: Self) {
        self.removed += more.removed;
        self.regrown += more.regrown;
    }
}

impl ModelSupports {
    /// Carries the supports from the surface `was` to the mended `now`, placed alike: those whose
    /// surface is still there stay, and what was grown grows again against `now` (ADR 0525).
    pub fn resurfaced(
        &mut self,
        was: &Placed,
        now: &Placed,
        profiles: Option<Profiles>,
    ) -> Resurfaced {
        let matrix = now.transform.to_matrix();
        let held = |at: Vec3| {
            was.bvh.closest(at).is_some_and(|met| {
                let met = matrix.transform_point3(met.point);
                now.reaches_ball(met, HOLDS_MM, &mut Vec::new())
            })
        };
        let removed = self.clear_contacts(|contact| !held(contact));
        let mut done = Resurfaced {
            removed,
            regrown: 0,
        };
        if let Some(profiles) = profiles {
            let points = self.points.len();
            let lost: Vec<usize> = (self.frozen.par_iter().enumerate())
                .filter(|(_, tree)| {
                    let landing = tree.landing();
                    let on_model = landing.on_model && !landing.on_support;
                    let profile = profiles.of(tree.group());
                    on_model && !held(landing.base)
                        || newly_blocked(&tree.moved(matrix), (was, now), profile)
                })
                .map(|(frozen, _)| frozen)
                .collect();
            for frozen in lost.into_iter().rev() {
                self.thaw(frozen, now.transform);
            }
            self.thaw_unseated(now.transform, profiles);
            done.regrown = self.points.len() - points;
        }
        self.surface_changed();
        done
    }
}

#[cfg(test)]
mod tests;
