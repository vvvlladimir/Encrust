//! The surface point a plate point picks on a model standing on the plate.

use core_edit::ObjectId;
use core_geometry::{Bvh, ClosestPoint, Mat4, Mesh, Scalar, Transform, Vec3};

use crate::error::ApplyError;

/// Farther than this off its surface, a point outside a model's box names nothing on it.
const OFF_MODEL_MM: Scalar = 25.0;

/// The point nearest `near`, plate mm, on the surface behind `bvh` standing under `transform`
/// whose inverse is `into_model`, in its own space; refused for a point far off the model.
pub fn nearest_on(
    bvh: &Bvh,
    (transform, into_model): (Transform, Mat4),
    near: Vec3,
    object: ObjectId,
) -> Result<ClosestPoint, ApplyError> {
    let own = into_model.transform_point3(near);
    let refused = ApplyError::NoSurface(object);
    let (closest, bounds) = bvh.closest(own).zip(bvh.bounds()).ok_or(refused)?;
    let off_mm = (transform.to_matrix().transform_point3(closest.point)).distance(near);
    if off_mm > OFF_MODEL_MM && !bounds.contains_local_point(own) {
        return Err(ApplyError::OffModel {
            object,
            at_mm: near,
            off_mm,
        });
    }
    Ok(closest)
}

/// Refuses a point far off `object`, as [`nearest_on`] does, whose reach beside it, mm, falls
/// short of the object too.
pub fn all_near(
    bvh: &Bvh,
    stands: (Transform, Mat4),
    points: impl IntoIterator<Item = (Vec3, Scalar)>,
    object: ObjectId,
) -> Result<(), ApplyError> {
    for (near, reach_mm) in points {
        match nearest_on(bvh, stands, near, object) {
            Err(ApplyError::OffModel { off_mm, .. }) if off_mm <= reach_mm => {}
            found => _ = found?,
        }
    }
    Ok(())
}

/// The point of `mesh`'s surface nearest `near` and its outward normal, plate mm, the model
/// standing under `transform` whose inverse is `into_model`.
pub(crate) fn surface_near(
    (mesh, bvh): (&Mesh, &Bvh),
    (transform, into_model): (Transform, Mat4),
    near: Vec3,
    object: ObjectId,
) -> Result<(Vec3, Vec3), ApplyError> {
    let closest = nearest_on(bvh, (transform, into_model), near, object)?;
    let face = mesh
        .triangle(closest.face)
        .ok_or(ApplyError::NoSurface(object))?;
    let normal = (transform.normal_matrix() * face.normal_unnormalized()).normalize_or_zero();
    Ok((
        transform.to_matrix().transform_point3(closest.point),
        normal,
    ))
}

#[cfg(test)]
mod tests;
