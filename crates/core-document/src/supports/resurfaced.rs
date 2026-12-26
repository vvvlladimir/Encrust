use core_edit::ObjectId;
use core_engine::project::{ObjectSupportState, SupportsMadeOn, supports_key};
use core_geometry::{Bvh, Mesh, Region};
use core_supports::{ModelSupports, Placed, Profiles, Resurfaced};
use core_volume::{DrainHole, HoleKind};

use super::groups::table_of;
use crate::document::Document;

/// Gives object `id` the mended `mesh` as [`Document::reshape`] does, but keeps the supports whose
/// surface it still has (ADR 0525). One left bare comes down by the raft it stood over.
pub(crate) fn mend_surface(document: &mut Document, id: ObjectId, mesh: Mesh) -> Resurfaced {
    let Some((state, meshes)) = document.object(id) else {
        return Resurfaced::default();
    };
    let had = &state.supports;
    if had.points.is_empty() && had.frozen.is_empty() {
        document.reshape(id, mesh);
        return Resurfaced::default();
    }
    let plate = document.support_state();
    let table = table_of(state, &plate.groups, plate.raft);
    // The painted patches name faces of the mesh that goes.
    let mut supports = ModelSupports::restore(
        had.points.clone(),
        Region::default(),
        Region::default(),
        had.frozen.clone(),
    );
    let surface = meshes.printed();
    let (was, now) = (Bvh::build(surface), Bvh::build(&mesh));
    let mut transform = state.transform;
    let done = supports.resurfaced(
        &Placed::new(surface, &was, transform),
        &Placed::new(&mesh, &now, transform),
        Profiles::new(&table),
    );
    let key = supports_key(supports.points(), supports.frozen());
    let resin =
        SupportsMadeOn::resin_of(had.made_on.as_ref(), supports_key(&had.points, &had.frozen));
    let made_on = (resin.zip(key)).map(|(resin, supports)| SupportsMadeOn {
        resin: resin.to_owned(),
        supports,
    });
    let raft_lift_mm = had.raft_lift_mm;
    let raft_holes: Vec<DrainHole> = (state.hollow.drains.iter())
        .filter(|hole| hole.kind == HoleKind::Support)
        .copied()
        .collect();
    document.reshape(id, mesh);
    if supports.is_empty() {
        transform.translation.z -= raft_lift_mm;
        document.set_transform(id, transform);
    } else {
        document.stand_supports(
            id,
            ObjectSupportState {
                points: supports.points().to_vec(),
                frozen: supports.frozen().to_vec(),
                raft_lift_mm,
                made_on,
                ..ObjectSupportState::default()
            },
        );
        document.drill_raft(id, raft_holes);
    }
    done
}
