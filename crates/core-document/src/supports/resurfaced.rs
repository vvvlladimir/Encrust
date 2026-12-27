use core_edit::ObjectId;
use core_engine::project::{ObjectSupportState, SupportsMadeOn, supports_key};
use core_geometry::{Bvh, Mesh, Region, Scalar};
use core_supports::{ModelSupports, Placed, Profiles, Resurfaced};
use core_volume::{DrainHole, HoleKind};
use printer_profiles::SupportProfile;

use super::groups::table_of;
use crate::document::Document;
use crate::placement::lowered;

/// The supports of a model carried onto its mended surface, and what the model takes with them.
pub struct Carried {
    pub supports: ModelSupports,
    /// The holes in the raft, none where no support is left to stand on it.
    pub raft_holes: Vec<DrainHole>,
    /// How far the model comes down, left bare of the raft it stood over, mm.
    pub lower_by_mm: Scalar,
    pub done: Resurfaced,
}

/// Carries `supports`, built to `table`, from the surface `was` to the mended `now`, placed
/// alike, with those of the model's `drains` that go into the raft (ADR 0529).
pub fn carry_supports(
    mut supports: ModelSupports,
    (was, now): (&Placed, &Placed),
    table: &[SupportProfile],
    drains: &[DrainHole],
) -> Carried {
    let done = supports.resurfaced(was, now, Profiles::new(table));
    // The painted patches name faces of the mesh that goes.
    for blocking in [false, true] {
        supports.clear_paint(blocking);
    }
    let bare = supports.is_empty();
    let lower_by_mm = if bare { supports.raft_lift_mm() } else { 0.0 };
    if bare {
        supports.set_raft_lift_mm(0.0);
    }
    let in_raft = |hole: &&DrainHole| !bare && hole.kind == HoleKind::Support;
    Carried {
        raft_holes: drains.iter().filter(in_raft).copied().collect(),
        supports,
        lower_by_mm,
        done,
    }
}

/// Gives object `id` the mended `mesh` as [`Document::reshape`] does, but keeps the supports whose
/// surface it still has (ADR 0529). One left bare comes down by the raft it stood over.
pub(crate) fn mend_surface(document: &mut Document, id: ObjectId, mesh: Mesh) -> Resurfaced {
    let Some((state, _)) = document.object(id) else {
        return Resurfaced::default();
    };
    let had = &state.supports;
    if had.points.is_empty() && had.frozen.is_empty() {
        let lower_by_mm = had.raft_lift_mm;
        document.reshape(id, mesh);
        lower(document, id, lower_by_mm);
        return Resurfaced::default();
    }
    let Some(carried) = carried_onto(document, id, &mesh) else {
        return Resurfaced::default();
    };
    let made_on = made_on_still(had, &carried.supports);
    document.reshape(id, mesh);
    lower(document, id, carried.lower_by_mm);
    if !carried.supports.is_empty() {
        let state = ObjectSupportState {
            points: carried.supports.points().to_vec(),
            frozen: carried.supports.frozen().to_vec(),
            raft_lift_mm: carried.supports.raft_lift_mm(),
            made_on,
            ..ObjectSupportState::default()
        };
        document.stand_supports(id, state);
        document.drill_raft(id, carried.raft_holes);
    }
    carried.done
}

/// The supports of object `id` carried from its surface as it prints to `mesh`.
fn carried_onto(document: &Document, id: ObjectId, mesh: &Mesh) -> Option<Carried> {
    let (state, meshes) = document.object(id)?;
    let plate = document.support_state();
    let had = &state.supports;
    let mut supports = ModelSupports::restore(
        had.points.clone(),
        Region::default(),
        Region::default(),
        had.frozen.clone(),
    );
    supports.set_raft_lift_mm(had.raft_lift_mm);
    let surface = meshes.printed();
    let (was, now) = (Bvh::build(surface), Bvh::build(mesh));
    let surfaces = (
        &Placed::new(surface, &was, state.transform),
        &Placed::new(mesh, &now, state.transform),
    );
    let table = table_of(state, &plate.groups, plate.raft);
    Some(carry_supports(
        supports,
        surfaces,
        &table,
        &state.hollow.drains,
    ))
}

/// The resin `had` was made on, as the mark of what is left of it, `supports`.
fn made_on_still(had: &ObjectSupportState, supports: &ModelSupports) -> Option<SupportsMadeOn> {
    let key = supports_key(&had.points, &had.frozen);
    let resin = SupportsMadeOn::resin_of(had.made_on.as_ref(), key)?;
    Some(SupportsMadeOn {
        resin: resin.to_owned(),
        supports: supports_key(supports.points(), supports.frozen())?,
    })
}

/// Lets object `id` down off its raft by `by_mm`, never under the plate.
fn lower(document: &mut Document, id: ObjectId, by_mm: Scalar) {
    if let Some((state, meshes)) = document.object(id) {
        let transform = lowered(state.transform, &meshes.source, by_mm);
        document.set_transform(id, transform);
    }
}
