//! Flat triangles over a ring made finer and evener inside it, its own sides left whole, so a
//! cap over them can bend without slivers.

use crate::{FastMap, Scalar, Vec2};

/// Rounds of halving and of turning edges at most.
const ROUNDS: usize = 16;
const TURNS: usize = 8;

/// An edge inside the ring: the triangles either side of it and the corner of each across it.
pub(super) struct Inner {
    pub edge: (u32, u32),
    pub faces: [usize; 2],
    across: [u32; 2],
}

/// `faces` over `flat`, anticlockwise, with inner edges halved until none is longer than
/// `longest_mm`; the points made are put on the end of `flat`.
pub(super) fn evened(flat: &mut Vec<Vec2>, faces: &mut Vec<[u32; 3]>, longest_mm: Scalar) {
    turned(flat, faces);
    for _ in 0..ROUNDS {
        if !halved(flat, faces, longest_mm) {
            return;
        }
        turned(flat, faces);
    }
}

/// Halves the long inner edges, longest first, no triangle twice; whether any was.
fn halved(flat: &mut Vec<Vec2>, faces: &mut Vec<[u32; 3]>, longest_mm: Scalar) -> bool {
    let length = |flat: &[Vec2], (a, b): (u32, u32)| flat[a as usize].distance(flat[b as usize]);
    let mut long: Vec<(Scalar, Inner)> = inner(faces)
        .into_iter()
        .map(|found| (length(flat, found.edge), found))
        .filter(|(length, _)| *length > longest_mm)
        .collect();
    long.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.edge.cmp(&b.1.edge)));
    let mut taken = vec![false; faces.len()];
    let any = !long.is_empty();
    for (_, found) in long {
        if found.faces.iter().any(|face| taken[*face]) {
            continue;
        }
        let (a, b) = found.edge;
        let middle = flat.len() as u32;
        flat.push(flat[a as usize].midpoint(flat[b as usize]));
        for (face, across) in found.faces.into_iter().zip(found.across) {
            taken[face] = true;
            let before = faces[face];
            faces[face] = before.map(|at| if at == b { middle } else { at });
            faces.push(before.map(|at| if at == a { middle } else { at }));
            debug_assert!(
                before.contains(&across),
                "the corner across is the face's own"
            );
        }
    }
    any
}

/// Turns inner edges the other way where that makes the triangles evener (Delaunay).
fn turned(flat: &[Vec2], faces: &mut [[u32; 3]]) {
    for _ in 0..TURNS {
        let mut taken = vec![false; faces.len()];
        let mut any = false;
        for Inner {
            edge: (a, b),
            faces: [one, other],
            across: [c, d],
        } in inner(faces)
        {
            if taken[one] || taken[other] || !better_turned(flat, [a, b, c, d]) {
                continue;
            }
            (taken[one], taken[other]) = (true, true);
            any = true;
            // Wound as the two were: by the way the first walks the edge, not by area, which
            // rounding can turn over on a sliver.
            let ahead = (0..3).any(|side| faces[one][side] == a && faces[one][(side + 1) % 3] == b);
            (faces[one], faces[other]) = if ahead {
                ([c, a, d], [d, b, c])
            } else {
                ([d, a, c], [c, b, d])
            };
        }
        if !any {
            return;
        }
    }
}

/// Whether the edge `a`–`b` between `c` and `d` is better run from `c` to `d`: `d` lies in the
/// circle through the others, and both new triangles keep their winding.
fn better_turned(flat: &[Vec2], [a, b, c, d]: [u32; 4]) -> bool {
    let wide = |corner: u32, from: u32, to: u32| {
        let at = |index: u32| flat[index as usize].as_dvec2();
        let (one, other) = (at(from) - at(corner), at(to) - at(corner));
        one.dot(other).atan2(one.perp_dot(other).abs())
    };
    // The angles across an edge sum to more than a half turn where it is not Delaunay.
    let sum = wide(c, a, b) + wide(d, a, b);
    let (one, other) = (area(flat, [c, a, d]), area(flat, [d, b, c]));
    sum < -1e-6 && one * other > 0.0
}

/// Twice the signed area of `face`.
fn area(flat: &[Vec2], face: [u32; 3]) -> f64 {
    let [a, b, c] = face.map(|at| flat[at as usize].as_dvec2());
    (b - a).perp_dot(c - a)
}

/// The edges exactly two triangles share, in order.
pub(super) fn inner(faces: &[[u32; 3]]) -> Vec<Inner> {
    let mut uses: FastMap<(u32, u32), Vec<(usize, u32)>> = FastMap::default();
    for (face, corners) in faces.iter().enumerate() {
        for side in 0..3 {
            let (from, to) = (corners[side], corners[(side + 1) % 3]);
            let across = corners[(side + 2) % 3];
            uses.entry((from.min(to), from.max(to)))
                .or_default()
                .push((face, across));
        }
    }
    let mut found: Vec<Inner> = (uses.into_iter())
        .filter_map(|(edge, uses)| match uses[..] {
            [(one, c), (other, d)] if c != d => Some(Inner {
                edge,
                faces: [one, other],
                across: [c, d],
            }),
            _ => None,
        })
        .collect();
    found.sort_unstable_by_key(|found| found.edge);
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_evened_square_keeps_its_area_and_has_no_long_inner_edge() {
        // 10 mm square, its sides in 1 mm steps, fanned from one corner.
        let corner = |at: u32| match (at / 10, (at % 10) as Scalar) {
            (0, along) => Vec2::new(along, 0.0),
            (1, along) => Vec2::new(10.0, along),
            (2, along) => Vec2::new(10.0 - along, 10.0),
            (_, along) => Vec2::new(0.0, 10.0 - along),
        };
        let mut flat: Vec<Vec2> = (0..40).map(corner).collect();
        let ring: Vec<u32> = (0..40).collect();
        let mut faces = crate::triangulate(&ring, &[], &flat);
        evened(&mut flat, &mut faces, 2.0);
        let total: f64 = faces.iter().map(|face| area(&flat, *face)).sum::<f64>() / 2.0;
        assert!(
            (total - 100.0).abs() < 1e-3,
            "a 10 mm square is 100 mm², got {total}"
        );
        assert!(
            faces.iter().all(|face| area(&flat, *face) > 0.0),
            "every triangle winds as the square does"
        );
        let longest = (inner(&faces).iter())
            .map(|found| flat[found.edge.0 as usize].distance(flat[found.edge.1 as usize]))
            .fold(0.0, Scalar::max);
        assert!(
            longest <= 2.0,
            "inner edges are at most 2 mm, got {longest}"
        );
    }
}
