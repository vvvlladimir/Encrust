//! Parts joined where one would not come off along a single loop wide enough for a joint; see
//! `docs/design/segmentation.md`, "Cuttable parts".

use core_geometry::{Components, Mesh, Scalar, Vec3, loop_vector_area, polyline_length_mm};

use super::{Chain, Parted, chained, evened_off};
use crate::faces::FaceGraph;
use crate::order::cutting_order;
use crate::segmentation::{Segments, biggest_first};

/// The narrowest loop a part comes off along, mm across: room for the smallest automatic peg,
/// 1.5 mm, its clearance and 0.8 mm of wall either side, with some to spare.
pub(crate) const LEAST_NECK_MM: Scalar = 4.0;

/// How far to either side along a border its corners are evened before it is measured, mm.
const EVEN_MM: Scalar = 1.0;

/// `segments` of `mesh` with each part that would come off along more than one loop, or along
/// a closed one under [`LEAST_NECK_MM`] across, joined to the part beside its longest loop
/// in mm, until none is.
pub(crate) fn cuttable(mesh: &Mesh, segments: &Segments) -> Segments {
    let graph = FaceGraph::of(mesh);
    let mut segments = segments.clone();
    // Each pass that joins any parts leaves fewer, so it ends within their count.
    for _ in 0..segments.count {
        let joins = uncuttable(&Parted::of(&graph, &segments), segments.count);
        if joins.is_empty() {
            break;
        }
        let mut joined = Components::new(segments.count);
        let mut touched = vec![false; segments.count];
        for [part, beside] in joins {
            // A part joined this pass has new borders, read on the next.
            if !touched[part as usize] && !touched[beside as usize] {
                joined.union(part, beside);
                (touched[part as usize], touched[beside as usize]) = (true, true);
            }
        }
        let label: Vec<u32> = (segments.part_of_face.iter())
            .map(|part| joined.find(*part))
            .collect();
        segments = biggest_first(&label);
    }
    segments
}

/// Each part, in the order they come off, that does not come off along one wide loop, with the
/// part beside its longest.
fn uncuttable(parted: &Parted<'_>, count: usize) -> Vec<[u32; 2]> {
    let mut gone = vec![false; count];
    let mut joins = Vec::new();
    for part in cutting_order(&parted.neighbours, &parted.areas_mm2) {
        gone[part as usize] = true;
        let chains = chained(&parted.edges_left(part, &gone));
        let longest = (chains.iter())
            .map(|chain| {
                let corners = corners_of(parted, chain);
                (chain, polyline_length_mm(&corners, chain.closed), corners)
            })
            .max_by(|(_, a_mm, _), (_, b_mm, _)| a_mm.total_cmp(b_mm));
        let Some((longest, _, corners)) = longest else {
            continue;
        };
        // An arc closes over an earlier cut, so its own chord says nothing of the face's width.
        let narrow = longest.closed && across_mm(&corners) < LEAST_NECK_MM;
        if chains.len() > 1 || narrow {
            joins.push([part, longest.beside]);
        }
    }
    joins
}

/// How wide a closed border of `corners` is: four times the area it spans over its length,
/// the diameter of a circle, less for a flattened ring; evened over [`EVEN_MM`] first, mm.
fn across_mm(corners: &[Vec3]) -> Scalar {
    let even = evened_off(corners, true, EVEN_MM);
    let length = polyline_length_mm(&even, true);
    if length > 0.0 {
        4.0 * loop_vector_area(&even).length() / length
    } else {
        0.0
    }
}

fn corners_of(parted: &Parted<'_>, chain: &Chain) -> Vec<Vec3> {
    let vertices = &parted.graph.mesh.vertices;
    (chain.corners.iter())
        .map(|at| vertices[*at as usize])
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::{middle, rod};

    /// A rod 30 mm long along X of `radius`, painted part 1 where `banded` holds of a face's
    /// middle x and part 0 elsewhere.
    fn painted_rod(radius: Scalar, banded: impl Fn(Scalar) -> bool) -> (Mesh, Segments) {
        let mesh = rod(Vec3::ZERO, Vec3::X * 30.0, radius, 48);
        let label: Vec<u32> = (0..mesh.faces.len())
            .map(|face| u32::from(banded(middle(&mesh, face).x)))
            .collect();
        (mesh, biggest_first(&label))
    }

    #[test]
    fn halves_of_a_rod_wider_than_a_neck_stay_apart() {
        let (mesh, painted) = painted_rod(4.0, |x| x > 15.0);
        assert_eq!(
            cuttable(&mesh, &painted).count,
            2,
            "an 8 mm rod takes a joint across it"
        );
    }

    #[test]
    fn halves_of_a_rod_narrower_than_a_neck_are_joined() {
        let (mesh, painted) = painted_rod(1.5, |x| x > 15.0);
        assert_eq!(
            cuttable(&mesh, &painted).count,
            1,
            "a 3 mm rod is under the 4 mm neck"
        );
    }

    #[test]
    fn a_band_that_would_come_off_along_two_loops_is_joined() {
        let (mesh, painted) = painted_rod(4.0, |x| (10.0..20.0).contains(&x));
        assert_eq!(painted.count, 2, "the band and the ends either side of it");
        assert_eq!(
            cuttable(&mesh, &painted).count,
            1,
            "no one loop takes the band off"
        );
    }
}
