//! Several models made one by a boolean (`docs/design/document.md`).

use core_edit::{ObjectId, Op};
use core_engine::project::hollow_of;
use core_geometry::{Bvh, Mesh, Scalar, Transform, Vec3, transform_mesh};
use core_volume::{
    Boolean, Cancel, Combined, CsgError, ModelHollow, Operand, Outside, VolumeError, combine,
    combine_exact_toward, combined_shell,
};

use crate::apply::{Applied, Report};
use crate::document::Document;
use crate::error::ApplyError;
use crate::hollow::{Rehollowed, walled};
use crate::piece::{Piece, Role};

/// What a combination made: the model, the lattice it was sampled on, millimetres, where it
/// was not cut exactly, and the hollows of the models it keeps carried into it (ADR 0487).
#[derive(Debug, Clone)]
pub struct Made {
    pub piece: Piece,
    pub voxel_mm: Option<Scalar>,
    pub hollowed: Rehollowed,
    /// The model whose own hollow numbers the result keeps: the first hollow one it keeps, or
    /// the first where none is hollow.
    pub numbers_of: usize,
}

/// `placed`, models where they stand on the plate, combined by `op`, the first being what a
/// difference keeps and named `first` in an error. With `toward` set the cut is exact.
pub fn combined(
    placed: &[Mesh],
    op: Boolean,
    toward: Option<Vec3>,
    cancel: Cancel<'_>,
    first: ObjectId,
) -> Result<Combined, ApplyError> {
    if placed.len() < 2 {
        return Err(ApplyError::TooFew);
    }
    let made = match toward {
        Some(toward) => combine_exact_toward(placed, op, toward).map(|mesh| Combined {
            mesh,
            voxel_mm: None,
        }),
        None => combine(placed, op, cancel),
    };
    made.map_err(|error| match error {
        VolumeError::NothingLeft => ApplyError::NothingLeft,
        VolumeError::Csg(CsgError::NotSolid(_)) => ApplyError::NotSolid(first),
        other => ApplyError::of_volume(first, other),
    })
}

/// [`combined`], with `hollows`, each model's hollow and placement, carried into the result:
/// the cavities of the models it keeps as cut, opened where the others cut in (ADR 0487).
pub fn combined_hollow(
    (placed, hollows): (&[Mesh], &[(ModelHollow, Transform)]),
    op: Boolean,
    toward: Option<Vec3>,
    cancel: Cancel<'_>,
    first: ObjectId,
) -> Result<Made, ApplyError> {
    let made = combined(placed, op, toward, cancel, first)?;
    let piece = Piece::sound(Role::Combined, made.mesh);
    let sampled = made.voxel_mm.is_some();
    let (hollowed, numbers_of) =
        carried_into(&piece, (placed, hollows), (op, sampled), cancel, first)?;
    Ok(Made {
        piece,
        voxel_mm: made.voxel_mm,
        hollowed,
        numbers_of,
    })
}

/// The hollows of the models `op` keeps carried into `piece`, what it made of `placed`; with
/// which model's numbers it keeps.
fn carried_into(
    piece: &Piece,
    (placed, hollows): (&[Mesh], &[(ModelHollow, Transform)]),
    (op, sampled): (Boolean, bool),
    cancel: Cancel<'_>,
    id: ObjectId,
) -> Result<(Rehollowed, usize), ApplyError> {
    let source = &piece.mesh;
    let bvh = Bvh::build(source);
    let kept = || (hollows.iter().enumerate()).filter(|(index, _)| op.keeps(*index));
    let carried: Vec<ModelHollow> = kept()
        .map(|(_, (hollow, at))| hollow.carried_onto(source, &bvh, *at))
        .collect();
    let carried = ModelHollow::gathered(&carried);
    let Some((index, built)) =
        kept().find_map(|(index, (hollow, _))| Some((index, hollow.built()?)))
    else {
        let solid = Rehollowed {
            hollow: carried,
            through: None,
        };
        return Ok((solid, 0));
    };
    let operands: Vec<Operand<'_>> = (placed.iter().zip(hollows))
        .map(|(outside, (hollow, at))| Operand {
            outside,
            shell: hollow.built().map(|shell| (shell, *at)),
        })
        .collect();
    let outside = Outside {
        mesh: source,
        sampled,
    };
    let keep = |settings| combined_shell(outside, &operands, op, settings, cancel);
    let hollowed = walled(
        (source, &bvh),
        (carried, built),
        piece.transform,
        keep,
        (cancel, id),
    )?;
    Ok((hollowed, index))
}

/// Replaces `ids` by the one object `op` makes of them, at the first's place; the plugs laid for
/// any of them go too.
pub(crate) fn apply_combine(
    document: &mut Document,
    ids: &[ObjectId],
    op: Op,
    toward: Option<Vec3>,
    cancel: Cancel<'_>,
) -> Result<Applied, ApplyError> {
    let mut ids = ids.to_vec();
    let mut seen = Vec::new();
    ids.retain(|id| {
        let new = !seen.contains(id);
        seen.push(*id);
        new
    });
    let (first, rest) = match ids.split_first() {
        Some((first, rest)) if !rest.is_empty() => (first, rest),
        _ => return Err(ApplyError::TooFew),
    };
    let mut placed = Vec::with_capacity(ids.len());
    let mut hollows = Vec::with_capacity(ids.len());
    let mut owns = Vec::with_capacity(ids.len());
    let mut raft_lifts = Vec::with_capacity(ids.len());
    for id in &ids {
        let (state, meshes) = document.object(*id).ok_or(ApplyError::NoObject(*id))?;
        placed.push(transform_mesh(&meshes.source, state.transform));
        hollows.push((hollow_of(&state.hollow, meshes), state.transform));
        owns.push(state.own_hollow.clone());
        raft_lifts.push(state.supports.raft_lift_mm);
    }
    if cancel.asked() {
        return Err(ApplyError::Cancelled);
    }
    let made = combined_hollow((&placed, &hollows), op, toward, cancel, *first)?;
    let lowest = (placed.iter()).map(|mesh| mesh.aabb().map(|bounds| bounds.mins.z));
    let raft_mm = raft_lift_under(lowest.zip(raft_lifts), op);
    let mut removed = vec![*first];
    removed.extend(document.take_plugs_of(*first));
    let added = document.put_in_place(*first, vec![made.piece.off_raft(raft_mm)]);
    for id in rest {
        removed.extend(document.remove(*id));
    }
    let cavity = made.hollowed.through;
    if let Some(&(combined, _)) = added.first() {
        let own = owns.get(made.numbers_of).cloned().flatten();
        document.set_own_hollow(combined, own);
        made.hollowed.lay_on(document, combined);
    }
    Ok(Applied {
        removed,
        added,
        report: Report::Combined {
            voxel_mm: made.voxel_mm,
            cavity,
        },
    })
}

/// How far, mm, what `op` makes of models comes down off the raft: the raft's lift in the height
/// of the lowest it keeps, each of `stood` being a model's lowest point and its raft's lift.
pub fn raft_lift_under(
    stood: impl IntoIterator<Item = (Option<Scalar>, Scalar)>,
    op: Boolean,
) -> Scalar {
    (stood.into_iter().enumerate())
        .filter(|(index, _)| op.keeps(*index))
        .filter_map(|(_, (lowest_mm, raft_mm))| Some((lowest_mm?, raft_mm)))
        .min_by(|(one, _), (other, _)| one.total_cmp(other))
        .map_or(0.0, |(_, raft_mm)| raft_mm)
}

#[cfg(test)]
mod tests;
