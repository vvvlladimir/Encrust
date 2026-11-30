//! The rings a cut's segments close into, and filling them: what a flat cut and a cut along
//! a loop both close their halves with.

use crate::{FastMap, Scalar, Vec2, ring_area, ring_contains, triangulate};

/// `rings` over the points `flat` filled with triangles, each ring either an outside of the
/// section or a hole in one.
pub(crate) fn fill_rings(rings: Vec<Vec<u32>>, flat: &[Vec2]) -> Vec<[u32; 3]> {
    let mut rings: Vec<(Vec<u32>, Scalar)> = rings
        .into_iter()
        .map(|ring| {
            let area = ring_area(ring.iter().map(|point| flat[*point as usize]));
            (ring, area)
        })
        .collect();
    // The outside of the section winds one way and its holes the other. Which way
    // that is comes from the mesh, so it is read off the largest ring rather than
    // assumed.
    let outward = rings
        .iter()
        .max_by(|a, b| a.1.abs().total_cmp(&b.1.abs()))
        .is_none_or(|(_, area)| *area >= 0.0);
    rings.sort_by(|a, b| b.1.abs().total_cmp(&a.1.abs()));

    let (outers, holes): (Vec<_>, Vec<_>) = rings
        .into_iter()
        .partition(|(_, area)| (*area >= 0.0) == outward);

    // A hole is in the smallest outer ring round it: the outers run largest first, and
    // a hole in an island in a cavity lies inside the outside wall too.
    let mut inner: Vec<Vec<&Vec<u32>>> = vec![Vec::new(); outers.len()];
    for (hole, _) in &holes {
        let around = hole.first().and_then(|point| {
            (0..outers.len()).rev().find(|at| {
                let ring = outers[*at].0.iter().map(|corner| flat[*corner as usize]);
                ring_contains(ring, flat[*point as usize])
            })
        });
        if let Some(at) = around {
            inner[at].push(hole);
        }
    }
    let mut triangles = Vec::new();
    for ((outer, _), inner) in outers.iter().zip(&inner) {
        triangles.extend(triangulate(outer, inner, flat));
    }
    triangles
}

/// The segments walked into closed rings. A chain that never comes back to where it
/// started is counted and dropped: a hole in the model is not a cap to be guessed.
pub(crate) fn closed_rings(segments: &[(u32, u32)]) -> (Vec<Vec<u32>>, usize) {
    let mut next: FastMap<u32, Vec<u32>> = FastMap::default();
    for (from, to) in segments {
        next.entry(*from).or_default().push(*to);
    }

    let mut rings = Vec::new();
    let mut open = 0;
    while let Some(start) = next.keys().copied().next() {
        let mut ring = vec![start];
        let mut at = start;
        loop {
            let Some(step) = next.get_mut(&at).and_then(Vec::pop) else {
                open += 1;
                ring.clear();
                break;
            };
            if next.get(&at).is_some_and(Vec::is_empty) {
                next.remove(&at);
            }
            if step == start {
                break;
            }
            ring.push(step);
            at = step;
        }
        if ring.len() >= 3 {
            rings.push(ring);
        }
    }
    (rings, open)
}
