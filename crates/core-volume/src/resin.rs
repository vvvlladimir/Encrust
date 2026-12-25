//! What resin a model keeps that Check warns of before a print: a cavity with no way out, and
//! a solid model a wall would save much of (ADR 0393).

use core_geometry::{Bvh, Mat3, Mesh, Scalar, signed_volume};
use rayon::prelude::*;

use crate::drain::{DrainHole, MOUTH_LIFT_MM};
use crate::hollow::{HollowMode, HollowSettings};

/// Least resin hollowing must save for Check to suggest it, mm³: 10 ml.
pub const MIN_SAVED_MM3: Scalar = 10_000.0;
/// Least share of the model's resin hollowing must save for Check to suggest it.
pub const MIN_SAVED_SHARE: Scalar = 0.4;

/// Whether a cavity built by `settings` under `shape` in the solid `mesh` keeps its resin: grown
/// inward, its floor closed, no hole through the wall. A walled or support hole drains nothing.
pub fn holds_resin(
    (mesh, bvh): (&Mesh, &Bvh),
    settings: &HollowSettings,
    shape: Mat3,
    holes: &[DrainHole],
) -> bool {
    let normal_at = |hole: &DrainHole| {
        let closest = bvh.closest(hole.at)?;
        // A mouth off the surface, as in another hole's floor, is under no face of the model.
        let on_face = (shape * (closest.point - hole.at)).length() <= MOUTH_LIFT_MM;
        let face = mesh.triangle(closest.face).filter(|_| on_face)?;
        face.normal_unnormalized().try_normalize()
    };
    settings.mode == HollowMode::Internal
        && settings.open_toward.is_none()
        && !holes
            .iter()
            .any(|hole| hole.opens_wall(settings.thickness_mm, shape, normal_at(hole)))
}

/// Resin a wall of `wall_mm` would save in the solid `mesh` placed by `linear`, mm³, when it
/// is past both `MIN_SAVED_MM3` and `MIN_SAVED_SHARE` of the model.
pub fn hollowing_saves_mm3(mesh: &Mesh, linear: Mat3, wall_mm: Scalar) -> Option<Scalar> {
    let (volume_mm3, area_mm2) = placed_volume_and_area(mesh, linear);
    let saved_mm3 = raw_saving_mm3(volume_mm3, area_mm2, wall_mm);
    let worth = saved_mm3 >= f64::from(MIN_SAVED_MM3)
        && saved_mm3 >= f64::from(MIN_SAVED_SHARE) * volume_mm3;
    worth.then_some(saved_mm3 as Scalar)
}

/// The resin a wall of `wall_mm` is reckoned to save in a model of `volume_mm3` and
/// `area_mm2`, before the thresholds of [`hollowing_saves_mm3`], mm³.
pub fn raw_saving_mm3(volume_mm3: f64, area_mm2: f64, wall_mm: Scalar) -> f64 {
    // The wall is taken as surface times thickness, which a convex model never needs in
    // full, so the saving is never overstated where it counts.
    volume_mm3 - area_mm2 * f64::from(wall_mm)
}

/// The volume `mesh` encloses (mm³) and its surface (mm²), once placed by `linear`, in `f64`.
pub fn placed_volume_and_area(mesh: &Mesh, linear: Mat3) -> (f64, f64) {
    let volume_mm3 = f64::from(signed_volume(mesh).abs() * linear.determinant().abs());
    let area_x2: f64 = (0..mesh.faces.len())
        .into_par_iter()
        .filter_map(|face| mesh.triangle(face))
        .map(|triangle| {
            let [a, b, c] = [triangle.a, triangle.b, triangle.c].map(|corner| linear * corner);
            f64::from((b - a).cross(c - a).length())
        })
        .sum();
    (volume_mm3, area_x2 / 2.0)
}

#[cfg(test)]
mod tests;
