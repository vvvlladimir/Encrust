//! A shell kept under a model whose outside a relief or a label remade: its cavity carried
//! over as it was cut and opened where the outside cuts into it, never cut again (ADR 0486).

use std::ops::Range;
use std::sync::Arc;

use core_geometry::{
    Bvh, Mat3, Mesh, PlacedMesh, Scalar, Transform, placed_crossings, signed_volume, transform_mesh,
};

use crate::cancel::Cancel;
use crate::drilled::{Unmatched, cavity_last};
use crate::error::VolumeError;
use crate::model_read::{ModelRead, faces_of};
use crate::{HollowMode, HollowSettings, Shell};

/// How far apart two placements may measure the same length and keep one wall: what a turn
/// leaves of float dust, relative to the longest side.
const SAME_LENGTHS: Scalar = 1e-4;

/// How a model's own space moved under an edit that remade its outside.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Resurfacing {
    /// The old own space into the new one: what the edit pressed into the mesh.
    pub carry: Transform,
    /// The new placement with its turn taken out (`Transform::unturned`).
    pub shape: Mat3,
}

/// `shell`'s cavity under `surface`, the new outside in own space with its `bvh`, opened where
/// the outside cuts into it; `None` for a mould, an open floor or a carry that changes lengths.
pub fn kept_under(
    shell: &Shell,
    (surface, bvh): (&Mesh, &Bvh),
    resurfacing: Resurfacing,
    settings: HollowSettings,
    cancel: Cancel<'_>,
) -> Result<Option<Shell>, VolumeError> {
    let carry = resurfacing.carry.linear();
    let keeps = carriable(shell, &settings) && same_lengths(resurfacing.shape * carry, shell.shape);
    if !keeps {
        return Ok(None);
    }
    let (mesh, cavity) = appended(surface, &[(shell, resurfacing.carry)]);
    let kept = Shell {
        mesh: Arc::new(mesh),
        cavity,
        shape: resurfacing.shape,
        settings,
        ..shell.clone()
    };
    let opened = opened((surface, bvh), kept, cancel)?;
    Ok(Some(Shell {
        cavity_mm3: cavity_mm3(surface, &opened.mesh),
        ..opened
    }))
}

/// `outside` with the cavity of every one of `hollow`, where it stands, appended, then every
/// infill; with the cavities' range.
pub(crate) fn appended(outside: &Mesh, hollow: &[(&Shell, Transform)]) -> (Mesh, Range<usize>) {
    let placed = |range: fn(&Shell) -> Range<usize>| {
        (hollow.iter()).map(move |(shell, at)| {
            transform_mesh(&faces_of(&shell.mesh, range(shell), false), *at)
        })
    };
    let mut mesh = outside.clone();
    let start = mesh.faces.len();
    placed(|shell| shell.cavity.clone()).for_each(|cavity| mesh.append(&cavity));
    let end = mesh.faces.len();
    placed(|shell| shell.cavity.end..shell.mesh.faces.len())
        .for_each(|infill| mesh.append(&infill));
    (mesh, start..end)
}

/// The cavity `shell`, `outside` with its cavities, holds: an opened one bounds nothing of its
/// own, so it is what the outside holds and prints not.
pub(crate) fn cavity_mm3(outside: &Mesh, shell: &Mesh) -> Scalar {
    signed_volume(outside) - signed_volume(shell)
}

/// `kept`, the outside with the cavity appended, taken out exactly where the outside cuts into
/// the cavity, so a cut through the wall opens it as a drilled hole does (ADR 0322).
fn opened(
    (surface, bvh): (&Mesh, &Bvh),
    kept: Shell,
    cancel: Cancel<'_>,
) -> Result<Shell, VolumeError> {
    if !cuts_into((surface, bvh), &kept) {
        return Ok(kept);
    }
    let read = ModelRead::of_shell(&kept.mesh, &kept.cavity);
    let solid = read.shell(&kept.mesh, &kept.cavity, cancel);
    if cancel.asked() {
        return Err(VolumeError::Cancelled);
    }
    // A shell the engine refuses still prints opened by the winding rule; only its view does not.
    let Some(solid) = solid else {
        return Ok(kept);
    };
    let (mesh, cavity) = cavity_last(
        solid.mesh(),
        &kept.mesh,
        (kept.cavity.clone(), Unmatched::Own),
    );
    Ok(Shell {
        mesh: Arc::new(mesh),
        cavity,
        ..kept
    })
}

/// Whether the outside crosses the cavity `kept` appends to it anywhere.
fn cuts_into((surface, bvh): (&Mesh, &Bvh), kept: &Shell) -> bool {
    let cavity = faces_of(&kept.mesh, kept.cavity.clone(), false);
    let cavity_bvh = Bvh::build(&cavity);
    let placed = |mesh, bvh| {
        Some(PlacedMesh {
            mesh,
            bvh,
            transform: Transform::default(),
            bounds_mm: Mesh::aabb(mesh)?,
        })
    };
    let (Some(outside), Some(inside)) = (placed(surface, bvh), placed(&cavity, &cavity_bvh)) else {
        return false;
    };
    !placed_crossings(&outside, &inside).is_empty()
}

/// Whether `shell`'s cavity stands apart from its outside, to be rebuilt to `settings`: not a
/// mould's nor an open floor's, which are one with it.
pub(crate) fn carriable(shell: &Shell, settings: &HollowSettings) -> bool {
    settings.mode == HollowMode::Internal
        && shell.settings.mode == HollowMode::Internal
        && settings.open_toward.is_none()
        && shell.settings.open_toward.is_none()
        && !shell.cavity.is_empty()
        && shell.cavity.end <= shell.mesh.faces.len()
}

/// Whether `moved` measures every length as `shape` did, whatever it turns.
pub(crate) fn same_lengths(moved: Mat3, shape: Mat3) -> bool {
    let (now, then) = (moved.transpose() * moved, shape.transpose() * shape);
    let size = then
        .abs()
        .to_cols_array()
        .into_iter()
        .fold(1.0, Scalar::max);
    now.abs_diff_eq(then, SAME_LENGTHS * size)
}

#[cfg(test)]
mod tests;
