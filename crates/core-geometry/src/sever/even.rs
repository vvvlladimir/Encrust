//! Triangles over a ring, flat or not, made finer and evener inside it, its own sides left
//! whole, so a cap over them can bend without slivers.

use crate::{FastMap, FastSet, Scalar, Vec2, Vec3};

/// Rounds of halving and of turning edges at most.
const ROUNDS: usize = 16;
const TURNS: usize = 8;

/// An edge inside the ring: the triangles either side of it and the corner of each across it.
pub(super) struct Inner {
    pub edge: (u32, u32),
    pub faces: [usize; 2],
    across: [u32; 2],
}

/// A point of a cap being evened: on the plane, or in space.
pub(super) trait Spot: Copy {
    fn distance(self, other: Self) -> Scalar;
    fn midpoint(self, other: Self) -> Self;
    /// The angle at `self` between the ways to `from` and to `to`, radians.
    fn angle(self, from: Self, to: Self) -> f64;
    /// Whether two triangles face the same way.
    fn alike(one: [Self; 3], other: [Self; 3]) -> bool;
}

impl Spot for Vec2 {
    fn distance(self, other: Self) -> Scalar {
        Vec2::distance(self, other)
    }
    fn midpoint(self, other: Self) -> Self {
        Vec2::midpoint(self, other)
    }
    fn angle(self, from: Self, to: Self) -> f64 {
        let (one, other) = ((from - self).as_dvec2(), (to - self).as_dvec2());
        one.perp_dot(other).abs().atan2(one.dot(other))
    }
    fn alike(one: [Self; 3], other: [Self; 3]) -> bool {
        let area = |[a, b, c]: [Self; 3]| (b - a).as_dvec2().perp_dot((c - a).as_dvec2());
        area(one) * area(other) > 0.0
    }
}

impl Spot for Vec3 {
    fn distance(self, other: Self) -> Scalar {
        Vec3::distance(self, other)
    }
    fn midpoint(self, other: Self) -> Self {
        Vec3::midpoint(self, other)
    }
    fn angle(self, from: Self, to: Self) -> f64 {
        let (one, other) = ((from - self).as_dvec3(), (to - self).as_dvec3());
        one.cross(other).length().atan2(one.dot(other))
    }
    fn alike(one: [Self; 3], other: [Self; 3]) -> bool {
        let normal = |[a, b, c]: [Self; 3]| (b - a).as_dvec3().cross((c - a).as_dvec3());
        normal(one).dot(normal(other)) > 0.0
    }
}

/// `faces` over `points`, with inner edges halved until none is longer than `longest_mm`; the
/// points made are put on the end of `points`.
pub(super) fn evened<P: Spot>(flat: &mut Vec<P>, faces: &mut Vec<[u32; 3]>, longest_mm: Scalar) {
    turned(flat, faces);
    for _ in 0..ROUNDS {
        if !halved(flat, faces, longest_mm) {
            return;
        }
        turned(flat, faces);
    }
}

/// Halves the long inner edges, longest first, no triangle twice; whether any was.
fn halved<P: Spot>(flat: &mut Vec<P>, faces: &mut Vec<[u32; 3]>, longest_mm: Scalar) -> bool {
    let length = |flat: &[P], (a, b): (u32, u32)| flat[a as usize].distance(flat[b as usize]);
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
fn turned<P: Spot>(flat: &[P], faces: &mut [[u32; 3]]) {
    let key = |a: u32, b: u32| (a.min(b), a.max(b));
    for _ in 0..TURNS {
        let mut taken = vec![false; faces.len()];
        let mut any = false;
        // A surface folded in space can already hold the edge a turn makes.
        let mut edges: FastSet<(u32, u32)> = (faces.iter())
            .flat_map(|face| (0..3).map(move |side| key(face[side], face[(side + 1) % 3])))
            .collect();
        for Inner {
            edge: (a, b),
            faces: [one, other],
            across: [c, d],
        } in inner(faces)
        {
            if taken[one]
                || taken[other]
                || edges.contains(&key(c, d))
                || !better_turned(flat, [a, b, c, d])
            {
                continue;
            }
            (taken[one], taken[other]) = (true, true);
            any = true;
            edges.remove(&key(a, b));
            edges.insert(key(c, d));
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

/// Whether the edge `a`–`b` between `c` and `d` is better run from `c` to `d`: the angles across
/// it sum to more than a half turn (Delaunay), and both new triangles face one way.
fn better_turned<P: Spot>(flat: &[P], [a, b, c, d]: [u32; 4]) -> bool {
    let at = |index: u32| flat[index as usize];
    let sum = at(c).angle(at(a), at(b)) + at(d).angle(at(a), at(b));
    sum > std::f64::consts::PI + 1e-6 && P::alike([c, a, d].map(at), [d, b, c].map(at))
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

    /// Twice the signed area of `face`.
    fn area(flat: &[Vec2], face: [u32; 3]) -> f64 {
        let [a, b, c] = face.map(|at| flat[at as usize].as_dvec2());
        (b - a).perp_dot(c - a)
    }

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
