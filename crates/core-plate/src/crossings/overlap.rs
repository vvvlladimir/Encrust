//! Whether two bodies whose faces cross share room there, or only lie against each other.

use core_geometry::{
    Bvh, Crossing, FastMap, Mat4, Mesh, Scalar, Transform, Vec3, Winding, cell_of_point,
    smallest_scale,
};
use rayon::prelude::*;

use super::places::ONE_PLACE_MM;

/// How deep in both bodies a point is for them to share room, mm: past what rounding leaves
/// of a surface they share, and far under a pixel.
pub(super) const CONTACT_MM: Scalar = 5e-3;

/// How deep a point is looked for, so one that is deep enough is not lost to rounding.
const LOOKED_MM: Scalar = 1.5 * CONTACT_MM;
const NEAR_CONTACT_MM: Scalar = 1.01 * CONTACT_MM;

/// How far from where faces cross it is looked for at most, mm: faces lying nearer against
/// each other than this allows part too slowly to tell.
const REACH_MM: Scalar = 1.0;

/// A body as it is asked for what lies in it.
pub(super) struct Solid<'a> {
    mesh: &'a Mesh,
    bvh: &'a Bvh,
    winding: &'a Winding,
    matrix: Mat4,
    inverse: Mat4,
    reach: Scalar,
    mirrored: bool,
}

impl<'a> Solid<'a> {
    pub fn new(
        mesh: &'a Mesh,
        bvh: &'a Bvh,
        winding: &'a Winding,
        transform: Transform,
    ) -> Option<Self> {
        Some(Self {
            mesh,
            bvh,
            winding,
            matrix: transform.to_matrix(),
            inverse: transform.inverse_matrix()?,
            reach: CONTACT_MM / smallest_scale(transform.linear()),
            mirrored: transform.is_mirrored(),
        })
    }

    /// Whether plate point `at` lies in it, [`CONTACT_MM`] or more from its surface.
    pub fn holds(&self, at: Vec3) -> bool {
        let own = self.inverse.transform_point3(at);
        // Near in the body's own space wherever it is near on the plate.
        let near = self.bvh.closest_within(own, self.reach);
        let clear = near
            .is_none_or(|near| self.matrix.transform_point3(near.point).distance(at) >= CONTACT_MM);
        clear && self.winding.is_inside(self.mesh, own)
    }

    fn corners(&self, face: u32) -> [Vec3; 3] {
        let mut corners = self.mesh.faces[face as usize].map(|corner| {
            self.matrix
                .transform_point3(self.mesh.vertices[corner as usize])
        });
        if self.mirrored {
            corners.swap(1, 2);
        }
        corners
    }
}

/// The crossings beside which `one` and `other` share room, asked a cell [`ONE_PLACE_MM`] wide
/// at a time: a cell where one piece of seam shares room keeps all its pieces (ADR 0502).
pub(super) fn sharing(one: &Solid<'_>, other: &Solid<'_>, crossed: &[Crossing]) -> Vec<Crossing> {
    let (mut cells, mut level): (FastMap<[i32; 3], Vec<Crossing>>, Vec<Crossing>) =
        (FastMap::default(), Vec::new());
    for crossing in crossed {
        match crossing.seam_mm {
            Some([from, to]) => cells
                .entry(cell_of_point(from.midpoint(to), ONE_PLACE_MM))
                .or_default()
                .push(*crossing),
            None => level.push(*crossing),
        }
    }
    let lying = (level.into_par_iter()).filter(|crossing| overlap(one, other, crossing));
    (cells.into_par_iter())
        .filter(|(_, pieces)| pieces.iter().any(|crossing| overlap(one, other, crossing)))
        .flat_map_iter(|(_, pieces)| pieces)
        .chain(lying)
        .collect()
}

/// Whether `one` and `other` share room beside where two of their faces cross: below both
/// faces there is a point deep in both.
fn overlap(one: &Solid<'_>, other: &Solid<'_>, crossing: &Crossing) -> bool {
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
    let along = inward / (slope * slope);
    let holds = |at: Vec3| {
        [LOOKED_MM, NEAR_CONTACT_MM].into_iter().any(|depth| {
            let point = at + along * depth;
            one.holds(point) && other.holds(point)
        })
    };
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
