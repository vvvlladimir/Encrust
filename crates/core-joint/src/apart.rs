//! Whether a cut's halves come apart along the way its joint goes in, so the parts can be put
//! together; see `docs/design/joints.md`, "Beside other cuts".

use core_geometry::{Bvh, Mesh, Ray, Scalar, Vec3};
use rayon::prelude::*;

/// What a ray from a corner on the seam may meet of the other half before it counts, mm: the
/// seam it starts on, read again a hair off.
const CONTACT_MM: Scalar = 0.05;

/// Whether `above`, pushed off `below` along `normal`, meets it: a corner of either half sees the
/// other along the way it moves. Corners alone are sounded; an edge past an edge goes unseen.
pub(crate) fn blocked(below: &Mesh, above: &Mesh, normal: Vec3) -> bool {
    meets(above, &Bvh::build(below), normal) || meets(below, &Bvh::build(above), -normal)
}

/// Whether a corner of `moving`, going along `way`, runs into `still`.
fn meets(moving: &Mesh, still: &Bvh, way: Vec3) -> bool {
    (moving.vertices.par_iter()).any(|corner| {
        let ray = Ray::new(*corner + way * CONTACT_MM, way);
        still.raycast(&ray).is_some()
    })
}

#[cfg(test)]
mod tests {
    use core_geometry::cuboid;

    use super::*;

    #[test]
    fn a_block_cut_across_comes_apart_straight() {
        let below = cuboid(Vec3::ZERO, Vec3::new(10.0, 10.0, 5.0));
        let above = cuboid(Vec3::new(0.0, 0.0, 5.0), Vec3::splat(10.0));
        assert!(!blocked(&below, &above, Vec3::Z));
    }

    #[test]
    fn a_roof_of_the_rest_over_the_part_blocks_it_pulled_up() {
        // The rest stands a post up one side and a roof over the cut, 2 mm above the part.
        let mut below = cuboid(Vec3::ZERO, Vec3::new(10.0, 10.0, 5.0));
        below.append(&cuboid(
            Vec3::new(0.0, 0.0, 5.0),
            Vec3::new(2.0, 10.0, 12.0),
        ));
        below.append(&cuboid(
            Vec3::new(0.0, 0.0, 10.0),
            Vec3::new(10.0, 10.0, 12.0),
        ));
        let above = cuboid(Vec3::new(4.0, 0.0, 5.0), Vec3::new(8.0, 10.0, 8.0));
        assert!(blocked(&below, &above, Vec3::Z));
    }
}
