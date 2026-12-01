//! A part's border moved into the part: the line where the distance over its faces from the
//! border reaches a depth. Across a limb it rings it squarer than the fold it joins at.

use std::collections::BinaryHeap;

use core_geometry::{FastMap, Scalar};

use crate::cheapest::Cheapest;
use crate::faces::FaceGraph;

/// The depths tried, as shares of the border's radius: a limb's own girth clears its join.
pub(super) const DEPTHS: [Scalar; 3] = [0.25, 0.5, 1.0];

/// For each of `DEPTHS` times `radius_mm`, the longest chain of edges where the faces of
/// `part` come to that distance from those of the parts `left` still holds, wound as `part`'s
/// face beyond it winds it; a depth the part does not reach gives none.
pub(super) fn inward_edges(
    graph: &FaceGraph<'_>,
    part_of_face: &[u32],
    (part, faces, left): (u32, &[usize], &dyn Fn(u32) -> bool),
    radius_mm: Scalar,
) -> Vec<Vec<[u32; 2]>> {
    let distance = from_border(graph, part_of_face, (part, faces, left));
    DEPTHS
        .iter()
        .map(|share| {
            let depth_mm = share * radius_mm;
            let mut edges = Vec::new();
            for (&face, &near) in &distance {
                if near >= depth_mm {
                    continue;
                }
                for other in graph.neighbours(face) {
                    let beyond = distance.get(&other).is_some_and(|far| *far >= depth_mm);
                    if let (true, Some(edge)) = (beyond, graph.mesh.shared_edge(other, face)) {
                        edges.push(edge);
                    }
                }
            }
            edges.sort_unstable();
            edges
        })
        .collect()
}

/// How far each of `faces`, those of `part`, lies from the parts `left` holds, mm, from
/// centroid to centroid over the part's own faces.
fn from_border(
    graph: &FaceGraph<'_>,
    part_of_face: &[u32],
    (part, faces, left): (u32, &[usize], &dyn Fn(u32) -> bool),
) -> FastMap<usize, Scalar> {
    let mut distance: FastMap<usize, Scalar> = FastMap::default();
    let mut queue = BinaryHeap::new();
    for &face in faces {
        let on_border = graph.neighbours(face).any(|other| {
            let across = part_of_face[other];
            across != part && left(across)
        });
        if on_border {
            distance.insert(face, 0.0);
            queue.push(Cheapest {
                cost: 0.0,
                item: face,
            });
        }
    }
    // Each face is settled once: a walk over the part's faces alone.
    while let Some(Cheapest { cost, item: face }) = queue.pop() {
        if distance.get(&face).is_some_and(|known| cost > *known) {
            continue;
        }
        for other in graph
            .neighbours(face)
            .filter(|other| part_of_face[*other] == part)
        {
            let reached = cost + graph.centroids[face].distance(graph.centroids[other]);
            if distance.get(&other).is_none_or(|known| reached < *known) {
                distance.insert(other, reached);
                queue.push(Cheapest {
                    cost: reached,
                    item: other,
                });
            }
        }
    }
    distance
}
