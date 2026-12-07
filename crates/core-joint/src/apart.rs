//! Whether a cut's halves come apart along the way its joint goes in, so the parts can be put
//! together; see `docs/design/joints.md`, "Beside other cuts".

use core_geometry::{Bvh, Mesh, Ray, Scalar, Vec3};
use rayon::prelude::*;

/// Where a ray from a corner starts off it, mm: past the seam it may stand on.
const START_MM: Scalar = 0.05;
/// How near the seam a corner lies for its sliding to be the seam's own lean at its rim,
/// which the way it comes apart allows for, mm.
const RIM_MM: Scalar = 1.0;
/// How deep a corner may sink into the other half on its way, mm: the clearance of a fit and
/// the give of the resin take it up, as where a fold of the model leans over the seam.
const SINK_MM: Scalar = 0.2;
/// Halvings that find where a corner sinks past [`SINK_MM`], to a thousandth of its way.
const HALVINGS: usize = 10;
/// How far the halves going together along the seam's own way is enough, mm: a pin twice
/// 5 mm long holds a part well, and leaning it is no gain.
const ENOUGH_MM: Scalar = 10.0;
/// How much further another way has to let the halves go together to be taken, mm.
const ROOMIER_MM: Scalar = 0.5;
/// Faces a ray from a corner inside the other half, as a proud loop cap leaves some, is let
/// out through before it is taken to stay inside.
const CROSSINGS: usize = 8;

/// A cut's halves, each read once to be sounded by the other's corners.
pub(crate) struct Apart<'a> {
    below: (&'a Mesh, Bvh),
    above: (&'a Mesh, Bvh),
}

impl<'a> Apart<'a> {
    pub fn of((below, above): (&'a Mesh, &'a Mesh)) -> Self {
        Self {
            below: (below, Bvh::build(below)),
            above: (above, Bvh::build(above)),
        }
    }

    /// The first of `ways` the halves go together along furthest, by its place, and how far, up
    /// to `most_mm`; the first kept where it goes [`ENOUGH_MM`], and another sounded through
    /// only where it clears the best so far.
    pub fn roomiest(&self, seam: &Bvh, ways: &[Vec3], most_mm: Scalar) -> (usize, Scalar) {
        let mut best = (0, 0.0);
        for (at, way) in ways.iter().enumerate() {
            let own_way_enough = at > 0 && best.0 == 0 && best.1 >= ENOUGH_MM;
            if best.1 >= most_mm || own_way_enough {
                break;
            }
            let past = best.1 + ROOMIER_MM;
            if at == 0 || self.goes_past(seam, *way, past.min(most_mm)) {
                let free = self.free_mm(seam, *way, most_mm);
                if at == 0 || free > best.1 {
                    best = (at, free);
                }
            }
        }
        best
    }

    /// How far `above` goes along `normal` off `below`, and `below` the other way, before a
    /// corner of either sinks into the other, up to `most_mm`. Corners alone are sounded, so
    /// an edge passing an edge is not seen.
    fn free_mm(&self, seam: &Bvh, normal: Vec3, most_mm: Scalar) -> Scalar {
        let pushed = |(moving, _): &(&Mesh, Bvh), (still, bvh): &(&Mesh, Bvh), way: Vec3| {
            (moving.vertices.par_iter())
                .filter(|corner| seam.closest_within(**corner, RIM_MM).is_none())
                .map(|corner| sunk((still, bvh), *corner, (way, most_mm)))
                .reduce(|| most_mm, Scalar::min)
        };
        pushed(&self.above, &self.below, normal).min(pushed(&self.below, &self.above, -normal))
    }

    /// Whether the halves go `past_mm` together along `normal`, the first corner that does not
    /// ending the sounding.
    fn goes_past(&self, seam: &Bvh, normal: Vec3, past_mm: Scalar) -> bool {
        let stops = |(moving, _): &(&Mesh, Bvh), (still, bvh): &(&Mesh, Bvh), way: Vec3| {
            (moving.vertices.par_iter())
                .filter(|corner| seam.closest_within(**corner, RIM_MM).is_none())
                .any(|corner| sunk((still, bvh), *corner, (way, past_mm)) < past_mm)
        };
        !stops(&self.above, &self.below, normal) && !stops(&self.below, &self.above, -normal)
    }
}

/// How far a corner at `from` goes along `way` before it sinks [`SINK_MM`] into `still`, let
/// out through its faces from inside first; `most_mm` where it does not.
fn sunk((still, bvh): (&Mesh, &Bvh), from: Vec3, (way, most_mm): (Vec3, Scalar)) -> Scalar {
    let hit_from = |gone: Scalar| {
        let hit = bvh.raycast_within(&Ray::new(from + way * gone, way), most_mm - gone)?;
        let facing = still.triangle(hit.face)?.normal_unnormalized().dot(way);
        Some((gone + hit.t, facing < 0.0))
    };
    let deep = |gone: Scalar| bvh.closest_within(from + way * gone, SINK_MM).is_none();
    let mut gone = START_MM;
    for _ in 0..CROSSINGS {
        let Some((into, entering)) = hit_from(gone) else {
            return most_mm;
        };
        let out = hit_from(into + START_MM).map_or(most_mm, |(out, _)| out);
        // Deepest about halfway through: a graze never gets past a touch there.
        let middle = f32::midpoint(into, out);
        if entering && deep(middle) {
            let (mut shallow, mut sunk) = (into, middle);
            for _ in 0..HALVINGS {
                let half = f32::midpoint(shallow, sunk);
                if deep(half) {
                    sunk = half;
                } else {
                    shallow = half;
                }
            }
            return shallow;
        }
        gone = (if entering { out } else { into }) + START_MM;
    }
    most_mm
}

#[cfg(test)]
mod tests {
    use core_geometry::cuboid;

    use super::*;

    /// The rest's top at 5 mm up and the part on it, 2 to 8 mm each way.
    fn on_the_rest(rest: &[Mesh]) -> Scalar {
        let mut below = cuboid(Vec3::ZERO, Vec3::new(10.0, 10.0, 5.0));
        for more in rest {
            below.append(more);
        }
        let above = cuboid(Vec3::new(2.0, 2.0, 5.0), Vec3::new(8.0, 8.0, 10.0));
        let mut seam = cuboid(Vec3::new(2.0, 2.0, 4.0), Vec3::new(8.0, 8.0, 5.0));
        let up: Vec<bool> = seam
            .triangles()
            .map(|face| face.normal_unnormalized().z > 0.0)
            .collect();
        let mut kept = up.into_iter();
        seam.faces.retain(|_| kept.next().unwrap_or(false));
        Apart::of((&below, &above)).free_mm(&Bvh::build(&seam), Vec3::Z, 30.0)
    }

    #[test]
    fn a_way_round_a_roof_over_the_part_is_taken_where_it_leaves_more_room() {
        // A post up one side and a roof over the part, 2 mm above its top, out to x = 9.
        let mut below = cuboid(Vec3::ZERO, Vec3::new(10.0, 10.0, 5.0));
        below.append(&cuboid(
            Vec3::new(0.0, 0.0, 5.0),
            Vec3::new(1.0, 10.0, 14.0),
        ));
        below.append(&cuboid(
            Vec3::new(0.0, 0.0, 12.0),
            Vec3::new(9.0, 10.0, 14.0),
        ));
        let above = cuboid(Vec3::new(2.0, 2.0, 5.0), Vec3::new(8.0, 8.0, 10.0));
        let seam = Bvh::build(&cuboid(Vec3::new(2.0, 2.0, 5.0), Vec3::new(8.0, 8.0, 5.0)));
        let leaning = Vec3::new(1.0, 0.0, 1.0).normalize();
        let (way, free) = Apart::of((&below, &above)).roomiest(&seam, &[Vec3::Z, leaning], 30.0);
        assert_eq!(
            way, 1,
            "leant clear of the roof's edge, the part goes further"
        );
        assert!(
            free > 2.5,
            "expected more than the 2.2 mm under the roof, got {free}"
        );
    }

    #[test]
    fn a_block_cut_across_comes_apart_as_far_as_asked() {
        assert_eq!(on_the_rest(&[]), 30.0);
    }

    #[test]
    fn a_part_under_a_roof_of_the_rest_goes_as_far_as_the_roof() {
        // A post up one side and a roof over the part, 2 mm above its top.
        let post = cuboid(Vec3::new(0.0, 0.0, 5.0), Vec3::new(1.0, 10.0, 14.0));
        let roof = cuboid(Vec3::new(0.0, 0.0, 12.0), Vec3::new(10.0, 10.0, 14.0));
        let free = on_the_rest(&[post, roof]);
        let expected = 2.0 + SINK_MM;
        assert!(
            (free - expected).abs() < 0.01,
            "expected the 2 mm to the roof and what may sink, {expected} mm, got {free}"
        );
    }

    #[test]
    fn a_ledge_the_part_only_grazes_lets_it_by() {
        // A ledge of the rest reaches 0.1 mm over the part's side, 3 mm above the cut.
        let ledge = cuboid(Vec3::new(7.9, 0.0, 8.0), Vec3::new(10.0, 10.0, 9.0));
        assert_eq!(on_the_rest(&[ledge]), 30.0);
    }

    #[test]
    fn a_lip_of_the_rest_over_the_seams_rim_is_the_seams_own() {
        // The rest leans 0.5 mm over the part's foot, 2 mm up, as a seam leaning at its rim.
        let lip = cuboid(Vec3::new(7.5, 0.0, 7.0), Vec3::new(10.0, 10.0, 9.0));
        let wall = cuboid(Vec3::new(8.0, 0.0, 5.0), Vec3::new(10.0, 10.0, 9.0));
        assert_eq!(on_the_rest(&[lip, wall]), 30.0);
    }

    #[test]
    fn a_corner_inside_the_other_half_is_let_out_of_it() {
        // A sliver of the rest 0.5 mm over the cut inside the part, as a proud loop cap leaves.
        let proud = cuboid(Vec3::new(3.0, 3.0, 5.0), Vec3::new(7.0, 7.0, 5.5));
        assert_eq!(on_the_rest(&[proud]), 30.0);
    }
}
