//! A model whose own surface was mended, keeping the supports the new surface still holds.

use std::sync::Arc;

use core_supports::{Placed, Profiles, Resurfaced};
use core_volume::{DrainHole, HoleKind};
use printer_profiles::SupportProfile;

use super::{SceneObject, Shaped};

impl SceneObject {
    /// Replaces the model's geometry by itself mended, as [`Self::reshape`] does but for the
    /// supports whose surface is still there, built to `table`, and the holes in their raft
    /// (ADR 0525). One left bare comes down by the raft it stood over.
    pub fn mend(&mut self, shaped: Shaped, table: &[SupportProfile]) -> Resurfaced {
        let raft_lift_mm = self.supports.raft_lift_mm();
        if self.supports.is_empty() {
            self.reshape(shaped);
            self.transform.translation.z -= raft_lift_mm;
            return Resurfaced::default();
        }
        // The surface the supports stand on, not the bare model a pending build falls back to.
        self.keep_support_surface();
        let (mesh, bvh) = self.support_surface();
        let (mesh, bvh) = (Arc::clone(mesh), Arc::clone(bvh));
        let mut supports = std::mem::take(&mut self.supports);
        let raft_holes: Vec<DrainHole> = (self.hollow.drains().iter())
            .filter(|hole| hole.kind == HoleKind::Support)
            .copied()
            .collect();
        let marked = self.made_on.is_of(&supports);
        self.reshape(shaped);
        self.forget_stale_support_surface();
        let done = supports.resurfaced(
            &Placed::new(&mesh, &bvh, self.transform),
            &Placed::new(&self.mesh, &self.bvh, self.transform),
            Profiles::new(table),
        );
        for blocking in [false, true] {
            supports.clear_paint(blocking);
        }
        if supports.is_empty() {
            supports.set_raft_lift_mm(0.0);
            self.transform.translation.z -= raft_lift_mm;
        } else {
            for hole in raft_holes {
                self.hollow.add_hole(hole);
            }
            if marked {
                self.made_on.stays_with(&supports);
            }
        }
        self.supports = supports;
        done
    }
}

#[cfg(test)]
mod tests;
