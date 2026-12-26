//! A model whose own surface was mended, keeping the supports the new surface still holds.

use std::sync::Arc;

use core_document::carry_supports;
use core_supports::{Placed, Resurfaced};
use printer_profiles::SupportProfile;

use super::{SceneObject, Shaped};

impl SceneObject {
    /// [`Self::reshape`] into the model mended, keeping the supports, built to `table`, whose
    /// surface is still there (ADR 0529). One left bare comes down by the raft it stood over.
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
        let supports = std::mem::take(&mut self.supports);
        let drains = self.hollow.drains().to_vec();
        let marked = self.made_on.is_of(&supports);
        self.reshape(shaped);
        self.forget_stale_support_surface();
        let surfaces = (
            &Placed::new(&mesh, &bvh, self.transform),
            &Placed::new(&self.mesh, &self.bvh, self.transform),
        );
        let carried = carry_supports(supports, surfaces, table, &drains);
        self.transform.translation.z -= carried.lower_by_mm;
        for hole in carried.raft_holes {
            self.hollow.add_hole(hole);
        }
        self.supports = carried.supports;
        if marked && !self.supports.is_empty() {
            self.made_on.stays_with(&self.supports);
        }
        carried.done
    }
}

#[cfg(test)]
mod tests;
