//! Whether two bodies whose faces cross share room there, or only lie against each other.

use core_geometry::{Bvh, Crossing, Mesh, Scalar, Transform, Vec3, Winding, smallest_scale};

/// How deep in both bodies a point is for them to share room, mm: past what rounding leaves
/// of a surface they share, and far under a pixel.
pub(super) const CONTACT_MM: Scalar = 5e-3;

/// How deep a point is looked for, so one that is deep enough is not lost to rounding.
const LOOKED_MM: Scalar = 1.5 * CONTACT_MM;

/// How far from where faces cross it is looked for at most, mm: faces lying nearer against
/// each other than this allows part too slowly to tell.
const REACH_MM: Scalar = 1.0;

/// A body as it is asked for what lies in it.
pub(super) struct Solid<'a> {
    pub mesh: &'a Mesh,
    pub bvh: &'a Bvh,
    pub winding: &'a Winding,
    pub transform: Transform,
}

impl Solid<'_> {
    /// Whether plate point `at` lies in it, [`CONTACT_MM`] or more from its surface.
    pub fn holds(&self, at: Vec3) -> bool {
        let Some(inverse) = self.transform.inverse_matrix() else {
            return false;
        };
        let own = inverse.transform_point3(at);
        // Near in the body's own space wherever it is near on the plate.
        let reach = CONTACT_MM / smallest_scale(self.transform.linear());
        let matrix = self.transform.to_matrix();
        let near = self.bvh.closest_within(own, reach);
        let clear =
            near.is_none_or(|near| matrix.transform_point3(near.point).distance(at) >= CONTACT_MM);
        clear && self.winding.is_inside(self.mesh, own)
    }

    fn corners(&self, face: u32) -> [Vec3; 3] {
        let matrix = self.transform.to_matrix();
        self.mesh.faces[face as usize]
            .map(|corner| matrix.transform_point3(self.mesh.vertices[corner as usize]))
    }
}

/// Whether `one` and `other` share room beside where two of their faces cross: below both
/// faces there is a point deep in both.
pub(super) fn overlap(one: &Solid<'_>, other: &Solid<'_>, crossing: &Crossing) -> bool {
    let corners = [
        one.corners(crossing.faces[0]),
        other.corners(crossing.faces[1]),
    ];
    let [a, b] = corners.map(|at| (at[1] - at[0]).cross(at[2] - at[0]).normalize_or_zero());
    // Along this both faces are left equally fast, and it is nothing where they face.
    let inward = -(a + b) / 2.0;
    let slope = inward.length();
    if slope * REACH_MM <= LOOKED_MM {
        return false;
    }
    let into = inward * (LOOKED_MM / (slope * slope));
    let holds = |at: Vec3| one.holds(at + into) && other.holds(at + into);
    match crossing.seam_mm {
        Some([from, to]) => holds(from.midpoint(to)) || holds(from) || holds(to),
        None => {
            corners.into_iter().flatten().any(holds)
                || corners
                    .iter()
                    .any(|at| holds((at[0] + at[1] + at[2]) / 3.0))
        }
    }
}
