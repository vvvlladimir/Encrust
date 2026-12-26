use core_edit::ObjectId;
use core_geometry::{Bvh, Scalar};
use core_volume::Cancel;

use super::carried::stand_at;
use super::groups::table_of;
use super::{kept_supports, supported};
use crate::apply::{Applied, Report};
use crate::document::Document;
use crate::error::ApplyError;
use crate::placement::moved;

/// `applied`, a run of supports on object `id`, with the object stood up by the raft now under it,
/// or down where none is, and its trees grown there: a raft is not printed into it (ADR 0238).
pub(crate) fn settled_on_raft(
    document: &mut Document,
    id: ObjectId,
    applied: Applied,
    cancel: Cancel<'_>,
) -> Result<Applied, ApplyError> {
    let (state, _) = document.object(id).ok_or(ApplyError::NoObject(id))?;
    let raft_mm = raft_under_mm(document, id);
    let step_mm = raft_mm - state.supports.raft_lift_mm;
    if step_mm.abs() <= Scalar::EPSILON {
        return Ok(applied);
    }
    let transform = moved(state.transform, core_geometry::Vec3::Z * step_mm);
    stand_at(document, id, transform, cancel)?;
    document.set_raft_lift(id, raft_mm);
    let Report::Supported { placed, .. } = applied.report else {
        return Ok(applied);
    };
    let (state, meshes) = document.object(id).ok_or(ApplyError::NoObject(id))?;
    let plate = document.support_state();
    let table = table_of(state, &plate.groups, plate.raft);
    let supports = kept_supports(state, meshes, &Bvh::build(meshes.printed()), &table);
    let grown = supports.grown(transform);
    let report = supported(&supports, (placed, grown.len()), transform);
    let kept = (
        supports.points().to_vec(),
        supports.frozen().to_vec(),
        grown,
    );
    document.set_every_support(id, kept);
    Ok(Applied { report, ..applied })
}

/// How thick the raft under object `id` is, mm: nought with none on, or no supports to need one.
fn raft_under_mm(document: &Document, id: ObjectId) -> Scalar {
    let Some((state, _)) = document.object(id) else {
        return 0.0;
    };
    if state.supports.points.is_empty() && state.supports.frozen.is_empty() {
        return 0.0;
    }
    let plate = document.support_state();
    let table = table_of(state, &plate.groups, plate.raft);
    let raft = table.first().map(|ground| ground.raft);
    raft.filter(|raft| raft.enabled)
        .map_or(0.0, |raft| raft.thickness_mm)
}
