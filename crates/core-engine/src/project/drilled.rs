//! A model with its cuts taken out, kept in the project so opening it cuts nothing (ADR 0506).

use std::ops::Range;
use std::sync::Arc;

use core_geometry::Mesh;
use core_volume::{Drilled, ModelHollow};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::kept_poses::{hash_mesh, hex_of};

/// What a saved drilled model was cut from, and where its cavity is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedDrilled {
    /// The hash of the mesh it was cut out of and of the cuts, as hex: one that differs from
    /// the model's now was saved for another shape or other holes, and is not taken.
    pub made_of: String,
    /// Which of its faces bound the cavity, as `Drilled::cavity`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cavity: Option<Range<usize>>,
}

/// What says the mesh `hollow` drilled out of `printed`, the mesh it prints from, may be taken
/// back; `None` with nothing drilled exactly. The mesh is `hollow.drilled(printed)`'s.
pub fn saved_drilled(hollow: &ModelHollow, printed: &Arc<Mesh>) -> Option<SavedDrilled> {
    let cuts = hollow.cut_bodies()?;
    let drilled = hollow.drilled(printed)?;
    Some(SavedDrilled {
        made_of: made_of(printed, cuts),
        cavity: drilled.cavity.clone(),
    })
}

/// Gives `hollow` the `mesh` saved as `saved` as its cuts taken out of `printed`, where it was
/// cut from that mesh and those cuts.
pub(super) fn adopt(
    hollow: &mut ModelHollow,
    printed: &Arc<Mesh>,
    (saved, mesh): (&SavedDrilled, &Arc<Mesh>),
) {
    let Some(cuts) = hollow.cut_bodies().map(Arc::clone) else {
        return;
    };
    let fits = |cavity: &Range<usize>| cavity.start <= cavity.end && cavity.end <= mesh.faces.len();
    if saved.made_of != made_of(printed, &cuts) || !saved.cavity.as_ref().is_none_or(fits) {
        return;
    }
    let drilled = Drilled {
        mesh: Arc::clone(mesh),
        cavity: saved.cavity.clone(),
    };
    hollow.keep_drilled(printed, &cuts, Some(drilled));
}

fn made_of(printed: &Mesh, cuts: &Mesh) -> String {
    let mut hash = Sha256::new();
    hash_mesh(&mut hash, Some(printed));
    hash_mesh(&mut hash, Some(cuts));
    hex_of(hash)
}

#[cfg(test)]
mod tests;
