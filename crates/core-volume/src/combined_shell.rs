//! The shell a combination leaves of models some of which were hollow: each cavity carried in
//! as it was cut, never cut again (ADR 0487).

use std::ops::Range;
use std::sync::Arc;

use core_csg::Solid;
use core_geometry::{Mat3, Mesh, Transform, signed_volume, transform_mesh};
use rayon::prelude::*;

use crate::boolean::joined;
use crate::cancel::{Cancel, Step};
use crate::drilled::{Unmatched, cavity_last};
use crate::error::VolumeError;
use crate::mend::readable;
use crate::model_read::{ModelRead, faces_of};
use crate::resurface::{carriable, same_lengths};
use crate::{Boolean, HollowSettings, Shell};

/// One model a combination takes: its outside where it stands on the plate, and, where it is
/// hollow, its shell with the placement that stands it there.
#[derive(Debug, Clone, Copy)]
pub struct Operand<'a> {
    pub outside: &'a Mesh,
    pub shell: Option<(&'a Shell, Transform)>,
}

/// What `op` made of `operands`' outsides.
#[derive(Debug, Clone, Copy)]
pub struct Outside<'a> {
    pub mesh: &'a Mesh,
    /// Whether it was sampled on a lattice rather than cut exactly.
    pub sampled: bool,
}

/// The shell `op` makes of `operands` under `outside`, to `settings`, each kept cavity as cut;
/// `None` where none is hollow, or one is a mould, opens through its floor or was resized.
pub fn combined_shell(
    outside: Outside<'_>,
    operands: &[Operand<'_>],
    op: Boolean,
    settings: HollowSettings,
    cancel: Cancel<'_>,
) -> Result<Option<Shell>, VolumeError> {
    let hollow: Vec<(&Shell, Transform)> = (operands.iter().enumerate())
        .filter(|(index, _)| op.keeps(*index))
        .filter_map(|(_, operand)| operand.shell)
        .collect();
    let Some(&(first, _)) = hollow.first() else {
        return Ok(None);
    };
    let carried = |(shell, placement): &(&Shell, Transform)| {
        carriable(shell, &settings) && same_lengths(placement.unturned(), shell.shape)
    };
    if !hollow.iter().all(carried) {
        return Ok(None);
    }
    let placed: Vec<(Mesh, Range<usize>)> = (hollow.iter())
        .map(|(shell, placement)| {
            (
                transform_mesh(&shell.mesh, *placement),
                shell.cavity.clone(),
            )
        })
        .collect();
    let (appended, cavity) = appended(outside.mesh, &placed);
    let printed = if outside.sampled {
        None
    } else {
        printed(operands, op, cancel)?
    };
    // A combination the engine refuses still prints its cavities by the winding rule.
    let (mesh, cavity) = match printed {
        Some(printed) => cavity_last(printed.mesh(), &appended, (cavity, Unmatched::Cavity)),
        None => (appended, cavity),
    };
    // An opened cavity bounds nothing of its own: it is what the outside holds and prints not.
    let cavity_mm3 = signed_volume(outside.mesh) - signed_volume(&mesh);
    Ok(Some(Shell {
        mesh: Arc::new(mesh),
        cavity,
        cavity_mm3,
        voxel_mm: first.voxel_mm,
        coarsened: first.coarsened,
        shape: Mat3::IDENTITY,
        settings,
    }))
}

/// `outside` with every cavity of `placed` appended, then every infill; with the cavities' range.
fn appended(outside: &Mesh, placed: &[(Mesh, Range<usize>)]) -> (Mesh, Range<usize>) {
    let mut mesh = outside.clone();
    let start = mesh.faces.len();
    for (shell, cavity) in placed {
        mesh.append(&faces_of(shell, cavity.clone(), false));
    }
    let end = mesh.faces.len();
    for (shell, cavity) in placed {
        mesh.append(&faces_of(shell, cavity.end..shell.faces.len(), false));
    }
    (mesh, start..end)
}

/// `op` over what each of `operands` prints, its shell where it is hollow and kept; `None`
/// where the engine refuses one of them or their combination.
fn printed(
    operands: &[Operand<'_>],
    op: Boolean,
    cancel: Cancel<'_>,
) -> Result<Option<Solid>, VolumeError> {
    cancel.begin(Step::Reading, operands.len());
    let read: Vec<Option<(Solid, usize)>> = (operands.par_iter().enumerate())
        .map(|(index, operand)| {
            let solid = match operand.shell.filter(|_| op.keeps(index)) {
                Some((shell, placement)) => {
                    let placed = transform_mesh(&shell.mesh, placement);
                    let faces = placed.faces.len();
                    let read = ModelRead::of_shell(&placed, &shell.cavity);
                    read.shell(&placed, &shell.cavity, cancel)
                        .map(|solid| (solid, faces))
                }
                None => readable(operand.outside, Cancel::never())
                    .ok()
                    .map(|solid| (solid, operand.outside.faces.len())),
            };
            cancel.advance(1);
            solid
        })
        .collect();
    if cancel.asked() {
        return Err(VolumeError::Cancelled);
    }
    let Some(read) = read.into_iter().collect::<Option<Vec<_>>>() else {
        return Ok(None);
    };
    let (solids, faces): (Vec<Solid>, Vec<usize>) = read.into_iter().unzip();
    cancel.begin(Step::Combining, 0);
    let combined = joined(&solids, &faces, op).ok();
    cancel.begin(Step::Finishing, 0);
    Ok(combined.filter(|solid| !solid.is_empty()))
}

#[cfg(test)]
mod tests;
