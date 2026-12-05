//! Parts joined where one would not come off along a single loop wide enough for a joint; see
//! `docs/design/segmentation.md`, "Cuttable parts".

use core_geometry::{Components, Mesh, Scalar, Vec3};

use super::{Chain, Parted, chained};
use crate::faces::FaceGraph;
use crate::order::cutting_order;
use crate::segmentation::{Segments, biggest_first};

/// The narrowest loop a part comes off along, mm across: room for the smallest automatic peg,
/// 1.5 mm, its clearance and 0.8 mm of wall either side, with some to spare.
pub(crate) const LEAST_NECK_MM: Scalar = 4.0;

/// How far along a border its corners are averaged before it is measured, mm, as the line a
/// cut follows is evened (`loops/even.rs`).
const EVEN_MM: Scalar = 1.0;

/// `segments` of `mesh` with each part that would come off along more than one loop, or along
/// a closed one under [`LEAST_NECK_MM`] across, joined to the part beside its longest loop,
/// until none is.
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
        let Some(longest) = chains.iter().max_by_key(|chain| chain.corners.len()) else {
            continue;
        };
        // An arc closes over an earlier cut, so its own chord says nothing of the face's width.
        let narrow = longest.closed && across_mm(parted, longest) < LEAST_NECK_MM;
        if chains.len() > 1 || narrow {
            joins.push([part, longest.beside]);
        }
    }
    joins
}

/// How wide `chain` is: four times the area it spans over its length, the diameter of a
/// circle, less for a flattened ring; each corner first the mean of those within
/// [`EVEN_MM`] along it, as the line cut is evened, mm.
fn across_mm(parted: &Parted<'_>, chain: &Chain) -> Scalar {
    let vertices = &parted.graph.mesh.vertices;
    let corners: Vec<Vec3> = chain
        .corners
        .iter()
        .map(|at| vertices[*at as usize])
        .collect();
    let even = evened(&corners);
    let middle = even.iter().sum::<Vec3>() / even.len().max(1) as Scalar;
    let next = even.iter().cycle().skip(1);
    let (area, length) =
        (even.iter().zip(next)).fold((Vec3::ZERO, 0.0), |(area, length), (a, b)| {
            (
                area + (*a - middle).cross(*b - middle),
                length + a.distance(*b),
            )
        });
    if length > 0.0 {
        4.0 * (area.length() / 2.0) / length
    } else {
        0.0
    }
}

/// Each of `ring`'s corners as the mean of those within [`EVEN_MM`] of it along the ring.
fn evened(ring: &[Vec3]) -> Vec<Vec3> {
    let count = ring.len();
    let steps: Vec<Scalar> = (0..count)
        .map(|at| ring[at].distance(ring[(at + 1) % count]))
        .collect();
    (0..count)
        .map(|at| {
            let (mut sum, mut taken) = (ring[at], 1.0);
            for way in [1, count - 1] {
                let (mut along, mut from) = (0.0, at);
                // A walk round the ring ends within its corners.
                for _ in 1..count {
                    let to = (from + way) % count;
                    along += steps[if way == 1 { from } else { to }];
                    if along > EVEN_MM {
                        break;
                    }
                    (sum, taken, from) = (sum + ring[to], taken + 1.0, to);
                }
            }
            sum / taken
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::rod;

    /// A rod 30 mm long along X of `radius`, painted part 1 where `banded` holds of a face's
    /// middle x and part 0 elsewhere.
    fn painted_rod(radius: Scalar, banded: impl Fn(Scalar) -> bool) -> (Mesh, Segments) {
        let mesh = rod(Vec3::ZERO, Vec3::X * 30.0, radius, 48);
        let label: Vec<u32> = (mesh.faces.iter())
            .map(|face| {
                let middle = face
                    .map(|at| mesh.vertices[at as usize])
                    .iter()
                    .sum::<Vec3>()
                    / 3.0;
                u32::from(banded(middle.x))
            })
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
