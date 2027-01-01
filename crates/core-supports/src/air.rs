use crate::clear::Beam;
use crate::placed::Placed;
use core_geometry::{Scalar, Vec3};

/// How far apart along a body its air is asked about, as a share of the ball asked with: a wall
/// beside it is then read at most 2 % of that ball too far off.
const STEP: Scalar = 0.25;

/// The least of those steps, mm.
const LEAST_STEP_MM: Scalar = 0.05;

/// How far off the plane of a face still counts as on it, mm: float noise at plate scale.
const ON_PLANE_MM: Scalar = 1e-3;

/// The least cosine between a face and the one an end meets for the two to be one surface: a
/// fold or a facet of a curve is, a wall standing at that surface is not.
const SAME_SURFACE_COS: Scalar = 0.5;

/// Where a body is built to meet the model, plate mm, and the outward normal of the face there.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Meets {
    pub at: Vec3,
    pub normal: Vec3,
}

impl Meets {
    /// Whether a face through `point` facing `normal` belongs to the surface met here: turned
    /// the same way, or curving away from it, so the body only leaves it behind.
    fn owns(&self, point: Vec3, normal: Vec3) -> bool {
        normal.dot(self.normal) >= SAME_SURFACE_COS || (self.at - point).dot(normal) <= ON_PLANE_MM
    }
}

/// Whether `body`, its own width, keeps `air_mm` from every surface of the model beside it but
/// those it is built to meet at `meets`; what lies past its lower end is not beside it.
pub(crate) fn has_air(placed: &Placed, body: &Beam, meets: &[Meets], air_mm: Scalar) -> bool {
    let offset = body.to - body.from;
    let length = offset.length();
    if length <= Scalar::EPSILON {
        return true;
    }
    let direction = offset / length;
    let mut found = Vec::new();
    // From the lower end, where a head is widest: what is near is met soonest there.
    let mut along = length;
    loop {
        let share = along / length;
        let centre = body.from + direction * along;
        let reach_mm =
            body.from_radius_mm + (body.to_radius_mm - body.from_radius_mm) * share + air_mm;
        let beside = |point: Vec3, normal: Vec3| {
            let normal = normal.normalize_or_zero();
            (centre - point).dot(normal) > ON_PLANE_MM
                && (point - body.from).dot(direction) <= length + ON_PLANE_MM
                && !meets.iter().any(|met| met.owns(point, normal))
        };
        if placed.any_in_ball(centre, reach_mm - ON_PLANE_MM, &mut found, beside) {
            return false;
        }
        if along <= 0.0 {
            return true;
        }
        along = (along - (reach_mm * STEP).max(LEAST_STEP_MM)).max(0.0);
    }
}

#[cfg(test)]
mod tests;
