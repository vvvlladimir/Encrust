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
            let around = &beside[inner];
            let mean = (around.iter())
                .map(|at| match at.checked_sub(first_made) {
                    Some(other) => made[other as usize],
                    None => rim(*at),
                })
                .sum::<Vec3>()
                / around.len().max(1) as Scalar;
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

/// The points beside each inner point over `faces`, rim and inner alike.
fn neighbours(faces: &[[u32; 3]], first_made: u32, made: usize) -> Vec<Vec<u32>> {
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
