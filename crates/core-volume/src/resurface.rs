//! A shell kept under a model whose outside a relief or a label remade: its cavity carried
//! over as it was cut, never cut again for it (ADR 0486).

use std::sync::Arc;

use core_geometry::{Mat3, Mat4, Mesh, Scalar};

use crate::model_read::faces_of;
use crate::{HollowMode, HollowSettings, Shell};

/// How far apart two placements may measure the same length and keep one wall: what a turn
/// leaves of float dust, relative to the longest side.
const SAME_LENGTHS: Scalar = 1e-4;

/// How a model's own space moved under an edit that remade its outside.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Resurfacing {
    /// The old own space into the new one: what the edit pressed into the mesh.
    pub carry: Mat4,
    /// The new placement with its turn taken out (`Transform::unturned`).
    pub shape: Mat3,
}

/// `shell`'s cavity under `surface`, the new outside in own space, however near it comes or
/// through; `None` for a mould, an open floor or a carry that changes the plate's lengths.
pub fn kept_under(
    shell: &Shell,
    surface: &Mesh,
    resurfacing: Resurfacing,
    settings: HollowSettings,
) -> Option<Shell> {
    let carry = Mat3::from_mat4(resurfacing.carry);
    let keeps = settings.mode == HollowMode::Internal
        && shell.settings.mode == HollowMode::Internal
        && settings.open_toward.is_none()
        && shell.settings.open_toward.is_none()
        && !shell.cavity.is_empty()
        && shell.cavity.end <= shell.mesh.faces.len()
        && same_lengths(resurfacing.shape * carry, shell.shape);
    if !keeps {
        return None;
    }
    let mut mesh = surface.clone();
    let cavity = mesh.faces.len()..mesh.faces.len() + shell.cavity.len();
    mesh.append(&carried(shell, resurfacing.carry));
    Some(Shell {
        mesh: Arc::new(mesh),
        cavity,
        shape: resurfacing.shape,
        settings,
        ..shell.clone()
    })
}

/// Whether `moved` measures every length as `shape` did, whatever it turns.
fn same_lengths(moved: Mat3, shape: Mat3) -> bool {
    let (now, then) = (moved.transpose() * moved, shape.transpose() * shape);
    let size = then
        .abs()
        .to_cols_array()
        .into_iter()
        .fold(1.0, Scalar::max);
    now.abs_diff_eq(then, SAME_LENGTHS * size)
}

/// The cavity and infill of `shell`, its faces from the cavity's first, carried by `carry`;
/// a mirroring carry turns them over so they still face the way they did.
fn carried(shell: &Shell, carry: Mat4) -> Mesh {
    let mirrored = Mat3::from_mat4(carry).determinant() < 0.0;
    let mut inside = faces_of(
        &shell.mesh,
        shell.cavity.start..shell.mesh.faces.len(),
        mirrored,
    );
    for vertex in &mut inside.vertices {
        *vertex = carry.transform_point3(*vertex);
    }
    inside
}

#[cfg(test)]
mod tests;
