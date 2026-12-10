//! A ring in space filled as a disc by cutting ears, shortest new side first: a loop round a bent
//! knee overlaps itself on its plane. See `docs/design/cutting.md`, "The cap's field".

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use crate::{Scalar, Vec3};

/// An ear waiting: whether it has no area, whether it turns against the ring, its new side's
/// length, its corner, and the round its neighbours were last changed in, to tell it stale.
type Ear = Reverse<(bool, bool, OrderedMm, usize, u32)>;

/// Under this share of its longest side squared, an ear's area is none: three points of a line
/// walked along one edge of the model.
const FLAT_SHARE: Scalar = 1e-6;

/// A length that orders, NaN last.
#[derive(Debug, Clone, Copy, PartialEq)]
struct OrderedMm(Scalar);

impl Eq for OrderedMm {}

impl PartialOrd for OrderedMm {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for OrderedMm {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0.total_cmp(&other.0)
    }
}

/// Triangles over `ring`, corners of `points` in order, each walking the ring's sides the way
/// it runs; none for a ring of fewer than three.
pub(super) fn disc(ring: &[u32], points: &[Vec3]) -> Vec<[u32; 3]> {
    let count = ring.len();
    if count < 3 {
        return Vec::new();
    }
    let at = |corner: usize| points[ring[corner] as usize];
    let normal = (0..count)
        .map(|corner| at(corner).cross(at((corner + 1) % count)))
        .sum::<Vec3>();
    let mut before: Vec<usize> = (0..count)
        .map(|corner| (corner + count - 1) % count)
        .collect();
    let mut after: Vec<usize> = (0..count).map(|corner| (corner + 1) % count).collect();
    let mut stamp = vec![0u32; count];
    let ear = |corner: usize, before: &[usize], after: &[usize], stamp: u32| -> Ear {
        let corners = [at(before[corner]), at(corner), at(after[corner])];
        let (flat, against, new_mm) = cut_off(corners, normal);
        Reverse((flat, against, new_mm, corner, stamp))
    };
    let mut ears: BinaryHeap<Ear> = (0..count)
        .map(|corner| ear(corner, &before, &after, 0))
        .collect();
    let mut faces = Vec::with_capacity(count - 2);
    let mut left = count;
    while left > 3 {
        let Some(Reverse((.., corner, made))) = ears.pop() else {
            break;
        };
        if made != stamp[corner] || before[corner] == usize::MAX {
            continue;
        }
        let (prev, next) = (before[corner], after[corner]);
        faces.push([ring[prev], ring[corner], ring[next]]);
        after[prev] = next;
        before[next] = prev;
        before[corner] = usize::MAX;
        left -= 1;
        for side in [prev, next] {
            stamp[side] += 1;
            ears.push(ear(side, &before, &after, stamp[side]));
        }
    }
    if let Some(last) = (0..count).find(|corner| before[*corner] != usize::MAX) {
        faces.push([ring[before[last]], ring[last], ring[after[last]]]);
    }
    faces
}

/// Whether the ear `a`, `b`, `c` has no area, whether it turns against `normal`, and the length
/// of the new side cutting it off makes.
fn cut_off([a, b, c]: [Vec3; 3], normal: Vec3) -> (bool, bool, OrderedMm) {
    let turn = (b - a).cross(c - b);
    let longest = (a.distance_squared(b))
        .max(b.distance_squared(c))
        .max(a.distance_squared(c));
    let flat = turn.length() <= FLAT_SHARE * longest;
    (flat, turn.dot(normal) < 0.0, OrderedMm(a.distance(c)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ring_of_n_corners_is_n_less_two_triangles_walking_its_sides() {
        let points: Vec<Vec3> = (0..12)
            .map(|step| {
                let turn = std::f32::consts::TAU * step as Scalar / 12.0;
                // A saddle: no plane sees it as a simple ring with an inside to bend.
                Vec3::new(turn.cos(), turn.sin(), 0.5 * (2.0 * turn).cos())
            })
            .collect();
        let ring: Vec<u32> = (0..12).collect();
        let faces = disc(&ring, &points);
        assert_eq!(faces.len(), 10, "a ring of 12 fills with 10 triangles");
        for corner in 0..12u32 {
            let side = (corner, (corner + 1) % 12);
            let walked =
                (faces.iter()).any(|face| (0..3).any(|at| (face[at], face[(at + 1) % 3]) == side));
            assert!(walked, "side {side:?} is walked the way the ring runs");
        }
    }
}
