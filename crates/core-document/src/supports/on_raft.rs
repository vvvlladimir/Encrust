use core_edit::ObjectId;
use core_geometry::{Bvh, Scalar, Transform, Vec3};
use core_volume::Cancel;

use super::carried::stand_at;
use super::groups::table_of;
use super::{kept_supports, supported};
use crate::apply::{Applied, Report};
use crate::document::Document;
use crate::error::ApplyError;
use crate::placement::{lowered, moved};

/// `applied`, a run of supports on object `id`, with the object stood up by the raft now under it,
/// or down where none is, and its trees grown there: a raft is not printed into it (ADR 0238).
pub(crate) fn settled_on_raft(
    document: &mut Document,
    id: ObjectId,
    applied: Applied,
    cancel: Cancel<'_>,
) -> Result<Applied, ApplyError> {
    document.object(id).ok_or(ApplyError::NoObject(id))?;
    let Some(transform) = settled(document, id, cancel)? else {
        return Ok(applied);
    };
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

/// Stands every object on the raft now under it, or down where none is, as the window's
/// `settle_on_raft` does after every change: what an edit leaves is never printed into a raft.
pub(crate) fn settle_on_raft(
    document: &mut Document,
    cancel: Cancel<'_>,
) -> Result<(), ApplyError> {
    for id in document.ids() {
        settled(document, id, cancel)?;
    }
    Ok(())
}

/// Object `id` stood up or down by the step to the raft under it, its trees standing again there;
/// where it stood, or `None` when it already stood so.
fn settled(
    document: &mut Document,
    id: ObjectId,
    cancel: Cancel<'_>,
) -> Result<Option<Transform>, ApplyError> {
    let Some((state, meshes)) = document.object(id) else {
        return Ok(None);
    };
    let raft_mm = raft_under_mm(document, id);
    let down_mm = state.supports.raft_lift_mm - raft_mm;
    if down_mm.abs() <= Scalar::EPSILON {
        return Ok(None);
    }
    let transform = lowered(state.transform, &meshes.source, down_mm);
    stand_at(document, id, transform, cancel)?;
    document.set_raft_lift(id, raft_mm);
    Ok(Some(transform))
}

/// Stands object `id` at `off_raft`, up by the raft under it; where it stood. In one step: a
/// frozen tree too short without the raft would thaw on the way.
pub(crate) fn stand_over_raft(
    document: &mut Document,
    id: ObjectId,
    off_raft: Transform,
    cancel: Cancel<'_>,
) -> Result<Transform, ApplyError> {
    let raft_mm = raft_under_mm(document, id);
    let transform = moved(off_raft, Vec3::Z * raft_mm);
    stand_at(document, id, transform, cancel)?;
    document.set_raft_lift(id, raft_mm);
    Ok(transform)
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

#[cfg(test)]
mod tests;
