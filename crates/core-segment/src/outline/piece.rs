//! One face shared out between the parts that hold it.

use core_geometry::{Scalar, Vec3};

use super::share_of;

/// Shares this near count as equal: rounding parts them where a border runs along an edge.
const EQUAL: Scalar = 1e-4;

/// What one part holds of a face.
pub(super) struct Piece {
    pub part: u32,
    /// Convex, wound as the face.
    pub corners: Vec<Vec3>,
    pub border: Vec<[Vec3; 2]>,
}

/// A place on the face and by how much the piece's part outweighs the others there, each held
/// at its own place among them.
#[derive(Clone)]
struct Corner {
    at: Vec3,
    over: Vec<Scalar>,
}

impl Corner {
    /// Where `other` is level with this one on the way between them.
    fn level(&self, next: &Self, other: usize) -> Self {
        // From the same end whichever way round, so the pieces beside meet bit for bit.
        let is_first = self.at.to_array() < next.at.to_array();
        let (from, to) = if is_first { (self, next) } else { (next, self) };
        let share = from.over[other] / (from.over[other] - to.over[other]);
        let between = |a: Scalar, b: Scalar| a + (b - a) * share;
        let mut over: Vec<Scalar> = (from.over.iter().zip(&to.over))
            .map(|(a, b)| between(*a, *b))
            .collect();
        over[other] = 0.0;
        Self {
            at: from.at + (to.at - from.at) * share,
            over,
        }
    }
}

/// The face with `corners` and the `shares` at them, in a piece for each part that holds some
/// of it: the place where its share, read evenly across the face, is the largest.
pub(super) fn pieces_of(corners: [Vec3; 3], shares: &[&[(u32, Scalar)]; 3]) -> Vec<Piece> {
    let mut parts: Vec<u32> = shares
        .iter()
        .copied()
        .flatten()
        .map(|share| share.0)
        .collect();
    parts.sort_unstable();
    parts.dedup();
    (parts.iter())
        .filter_map(|part| piece_of(corners, shares, (*part, &parts)))
        .collect()
}

fn piece_of(
    corners: [Vec3; 3],
    shares: &[&[(u32, Scalar)]; 3],
    (part, parts): (u32, &[u32]),
) -> Option<Piece> {
    let others: Vec<u32> = parts.iter().copied().filter(|at| *at != part).collect();
    let mut held: Vec<Corner> = (corners.iter().zip(shares))
        .map(|(at, shares)| Corner {
            at: *at,
            over: (others.iter())
                .map(|other| share_of(shares, part) - share_of(shares, *other))
                .map(|over| if over.abs() < EQUAL { 0.0 } else { over })
                .collect(),
        })
        .collect();
    for (other, label) in others.iter().enumerate() {
        // Level all over, the face goes to the lower label alone.
        let is_level = held.iter().all(|corner| corner.over[other] == 0.0);
        if is_level && *label < part {
            return None;
        }
        held = kept(&held, other);
    }
    let twice_area: Scalar = (2..held.len())
        .map(|at| (held[at - 1].at - held[0].at).cross(held[at].at - held[0].at))
        .map(Vec3::length)
        .sum();
    if twice_area <= 0.0 {
        return None;
    }
    let sides = (0..held.len()).map(|at| [&held[at], &held[(at + 1) % held.len()]]);
    let border = sides
        .filter(|[from, to]| {
            let is_level = |other: usize| from.over[other] == 0.0 && to.over[other] == 0.0;
            from.at != to.at && (0..others.len()).any(is_level)
        })
        .map(|ends| ends.map(|corner| corner.at));
    Some(Piece {
        part,
        border: border.collect(),
        corners: held.iter().map(|corner| corner.at).collect(),
    })
}

/// The side of the polygon `held` where `other` outweighs the part nowhere.
fn kept(held: &[Corner], other: usize) -> Vec<Corner> {
    let mut kept = Vec::new();
    for (at, corner) in held.iter().enumerate() {
        let next = &held[(at + 1) % held.len()];
        let (over, next_over) = (corner.over[other], next.over[other]);
        if over >= 0.0 {
            kept.push(corner.clone());
        }
        if (over > 0.0 && next_over < 0.0) || (over < 0.0 && next_over > 0.0) {
            kept.push(corner.level(next, other));
        }
    }
    kept
}
