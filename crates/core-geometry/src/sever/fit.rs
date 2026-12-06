//! A cap's inner points set on the field's half level, its rim held: the cap stays the disc it
//! was filled as, and bends round whatever lies inside the loop as the level does.

use crate::{FastSet, Scalar, Vec3};

use super::field::Field;

/// Rounds at most, and the move under which a round has settled, mm.
const ROUNDS: usize = 100;
const SETTLED_MM: Scalar = 1e-4;

/// The level a cap lies on: halfway between the rest's nought and the part's one.
const LEVEL: Scalar = 0.5;

/// How much of the way to its neighbours' mean, along the level, a point moves each round.
const EVENING: Scalar = 0.5;

/// Taubin's pair of smoothing shares, in then out, and the passes of both (Taubin 1995).
const SHRINK: Scalar = 0.5;
const SWELL: Scalar = -0.53;
const PASSES: usize = 30;

/// Under this rise per mm the field is flat there, and says nothing of where its level is.
const FLAT: Scalar = 1e-4;

/// Sets `made`, the inner points of a cap over `faces` numbered from `first_made`, on the half
/// level of `field`, a cell a round at most; one the field does not reach goes where it does.
pub(super) fn fitted(
    faces: &[[u32; 3]],
    (first_made, made): (u32, &mut [Vec3]),
    rim: impl Fn(u32) -> Vec3,
    field: &Field,
) {
    let beside = neighbours(faces, first_made, made.len());
    for _ in 0..ROUNDS {
        let mut moved: Scalar = 0.0;
        for inner in 0..made.len() {
            let point = made[inner];
            let rise = field.rise(point).filter(|rise| rise.length() > FLAT);
            let onto = match (field.at(point), rise) {
                (Some(value), Some(rise)) => rise * ((LEVEL - value) / rise.length_squared()),
                (None, _) => field
                    .reached_from(point)
                    .map_or(Vec3::ZERO, |to| to - point),
                _ => Vec3::ZERO,
            }
            .clamp_length_max(field.cell_mm);
            let mean = mean_beside(&beside[inner], (first_made, made), &rim);
            let mut even = (mean - point) * EVENING;
            if let Some(rise) = rise {
                let up = rise.normalize();
                even -= up * even.dot(up);
            }
            let step = onto + even;
            made[inner] += step;
            moved = moved.max(step.length());
        }
        if moved < SETTLED_MM {
            break;
        }
    }
}

/// `made`, the inner points of a cap over `faces` numbered from `first_made`, smoothed by
/// Taubin's two steps, one in and one out, so the cap loses the grid's creases but not its size.
pub(super) fn smoothed(
    faces: &[[u32; 3]],
    (first_made, made): (u32, &mut [Vec3]),
    rim: impl Fn(u32) -> Vec3,
) {
    let beside = neighbours(faces, first_made, made.len());
    for _ in 0..PASSES {
        for share in [SHRINK, SWELL] {
            let steps: Vec<Vec3> = (0..made.len())
                .map(|inner| {
                    let mean = mean_beside(&beside[inner], (first_made, made), &rim);
                    (mean - made[inner]) * share
                })
                .collect();
            for (point, step) in made.iter_mut().zip(steps) {
                *point += step;
            }
        }
    }
}

/// The mean of the points `around`, inner ones read from `made`.
fn mean_beside(
    around: &[u32],
    (first_made, made): (u32, &[Vec3]),
    rim: &impl Fn(u32) -> Vec3,
) -> Vec3 {
    let sum: Vec3 = (around.iter())
        .map(|at| match at.checked_sub(first_made) {
            Some(other) => made[other as usize],
            None => rim(*at),
        })
        .sum();
    sum / around.len().max(1) as Scalar
}

/// The points beside each inner point over `faces`, rim and inner alike.
pub(super) fn neighbours(faces: &[[u32; 3]], first_made: u32, made: usize) -> Vec<Vec<u32>> {
    let mut beside: Vec<Vec<u32>> = vec![Vec::new(); made];
    let mut seen: FastSet<(u32, u32)> = FastSet::default();
    for face in faces {
        for side in 0..3 {
            let (a, b) = (face[side], face[(side + 1) % 3]);
            if !seen.insert((a.min(b), a.max(b))) {
                continue;
            }
            for (from, to) in [(a, b), (b, a)] {
                if let Some(inner) = from.checked_sub(first_made) {
                    beside[inner as usize].push(to);
                }
            }
        }
    }
    beside
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rippled_cap_on_a_flat_rim_is_smoothed_toward_the_rims_plane() {
        // A 4 mm square rim, its sides in 1 mm steps, round a 3 by 3 grid of inner points.
        let rim: Vec<Vec3> = (0..16)
            .map(|at| match (at / 4, (at % 4) as Scalar) {
                (0, along) => Vec3::new(along, 0.0, 0.0),
                (1, along) => Vec3::new(4.0, along, 0.0),
                (2, along) => Vec3::new(4.0 - along, 4.0, 0.0),
                (_, along) => Vec3::new(0.0, 4.0 - along, 0.0),
            })
            .collect();
        let grid = |x: u32, y: u32| -> u32 {
            match (x, y) {
                (1..=3, 1..=3) => 16 + (y - 1) * 3 + (x - 1),
                (_, 0) => x,
                (4, _) => 4 + y,
                (_, 4) => 12 - x,
                _ => (16 - y) % 16,
            }
        };
        let faces: Vec<[u32; 3]> = (0..4)
            .flat_map(|y| (0..4).map(move |x| (x, y)))
            .flat_map(|(x, y)| {
                let [a, b, c, d] = [
                    grid(x, y),
                    grid(x + 1, y),
                    grid(x + 1, y + 1),
                    grid(x, y + 1),
                ];
                [[a, b, c], [a, c, d]]
            })
            .collect();
        let mut made: Vec<Vec3> = (0..9)
            .map(|at| {
                let ripple = if at % 2 == 0 { 0.3 } else { -0.3 };
                Vec3::new((at % 3 + 1) as Scalar, (at / 3 + 1) as Scalar, ripple)
            })
            .collect();

        smoothed(&faces, (16, &mut made), |at| rim[at as usize]);

        let highest = made.iter().map(|at| at.z.abs()).fold(0.0, Scalar::max);
        assert!(
            highest < 0.03,
            "ripples of 0.3 mm on a flat rim go under a tenth; got {highest}"
        );
    }
}
