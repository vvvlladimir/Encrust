//! A cap whose rim is the line walked, off the sheet: its inner points carried off the sheet
//! with the rim, faired, and kept under the surface beside the rim.

use crate::{FastMap, Scalar, Vec3};

/// Rounds of over-relaxed averaging at most, as many as the sheet settles in.
const SWEEPS: usize = 400;

/// Over-relaxation, as the sheet's.
const OMEGA: Scalar = 1.8;

/// Below this, mm, a round moves nothing worth another.
const SETTLED_MM: Scalar = 1e-5;

/// How far over the sheet each of a cap's `made` points stands, numbered from `first_made`,
/// as smooth over its faces as its rim, the points before them, lets it be; `rim_mm` tells
/// how far a rim point stands. All nought where the rim is on the sheet.
pub(super) fn lifts(
    faces: &[[u32; 3]],
    (first_made, made): (u32, usize),
    rim_mm: impl Fn(u32) -> Scalar,
) -> Vec<Scalar> {
    let mut rim: FastMap<u32, Scalar> = FastMap::default();
    let mut beside: Vec<Vec<u32>> = vec![Vec::new(); made];
    for face in faces {
        for side in 0..3 {
            let (at, other) = (face[side], face[(side + 1) % 3]);
            for (from, to) in [(at, other), (other, at)] {
                match from.checked_sub(first_made) {
                    Some(inner) => beside[inner as usize].push(to),
                    None => {
                        rim.entry(from).or_insert_with(|| rim_mm(from));
                    }
                }
            }
        }
    }
    let mut lift = vec![0.0; made];
    if rim.values().all(|mm| mm.abs() < SETTLED_MM) {
        return lift;
    }
    for _ in 0..SWEEPS {
        let mut moved: Scalar = 0.0;
        for inner in 0..made {
            let around = &beside[inner];
            if around.is_empty() {
                continue;
            }
            let height = |at: u32| match at.checked_sub(first_made) {
                Some(inner) => lift[inner as usize],
                None => rim.get(&at).copied().unwrap_or_default(),
            };
            let mean = around.iter().map(|at| height(*at)).sum::<Scalar>() / around.len() as Scalar;
            let step = OMEGA * (mean - lift[inner]);
            lift[inner] += step;
            moved = moved.max(step.abs());
        }
        if moved < SETTLED_MM {
            break;
        }
    }
    lift
}

/// `made`, the inner points of a cap numbered from `first_made`, moved each to the middle of
/// those beside it until they settle, the rim's points, read by `rim`, held: a cap as small as
/// its rim lets it be, which a rim off any one plane needs to keep inside what it closes.
pub(super) fn faired(
    faces: &[[u32; 3]],
    (first_made, made): (u32, &mut [Vec3]),
    rim: impl Fn(u32) -> Vec3,
) {
    let mut beside: Vec<Vec<u32>> = vec![Vec::new(); made.len()];
    let mut held: FastMap<u32, Vec3> = FastMap::default();
    for face in faces {
        for side in 0..3 {
            let (at, other) = (face[side], face[(side + 1) % 3]);
            for (from, to) in [(at, other), (other, at)] {
                match from.checked_sub(first_made) {
                    Some(inner) => beside[inner as usize].push(to),
                    None => {
                        held.entry(from).or_insert_with(|| rim(from));
                    }
                }
            }
        }
    }
    for _ in 0..SWEEPS {
        let mut moved: Scalar = 0.0;
        for inner in 0..made.len() {
            let around = &beside[inner];
            if around.is_empty() {
                continue;
            }
            let point = |at: u32| match at.checked_sub(first_made) {
                Some(other) => made[other as usize],
                None => held.get(&at).copied().unwrap_or_default(),
            };
            let mean = around.iter().map(|at| point(*at)).sum::<Vec3>() / around.len() as Scalar;
            let step = (mean - made[inner]) * OMEGA;
            made[inner] += step;
            moved = moved.max(step.length());
        }
        if moved < SETTLED_MM {
            break;
        }
    }
}

/// How far under the surface beside the rim a cap's point next to it is kept, mm.
const UNDER_MM: Scalar = 2e-3;

/// Each of `made` next to the rim kept under the surface at each rim point beside it, as
/// `normal_at` faces there: from a rim on a crease's side the cap goes into the material,
/// not across the crease through its other side.
pub(super) fn tucked(
    faces: &[[u32; 3]],
    (first_made, made): (u32, &mut [Vec3]),
    (rim, normal_at): (impl Fn(u32) -> Vec3, impl Fn(u32) -> Vec3),
) {
    for face in faces {
        for side in 0..3 {
            let (at, other) = (face[side], face[(side + 1) % 3]);
            let (Some(inner), None) = (other.checked_sub(first_made), at.checked_sub(first_made))
            else {
                continue;
            };
            let (from, normal) = (rim(at), normal_at(at));
            let point = &mut made[inner as usize];
            let over_mm = (*point - from).dot(normal) + UNDER_MM;
            if over_mm > 0.0 {
                *point -= normal * over_mm;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rim_on_the_sheet_leaves_the_cap_on_it() {
        let lift = lifts(&[[0, 1, 3], [1, 2, 3], [2, 0, 3]], (3, 1), |_| 0.0);
        assert_eq!(lift, [0.0]);
    }

    #[test]
    fn a_middle_point_stands_at_its_rims_mean() {
        // A square rim, two corners 2 mm up, round one point in its middle.
        let faces = [[0, 1, 4], [1, 2, 4], [2, 3, 4], [3, 0, 4]];
        let lift = lifts(&faces, (4, 1), |at| if at < 2 { 2.0 } else { 0.0 });
        assert!(
            (lift[0] - 1.0).abs() < 1e-4,
            "the mean of 2, 2, 0, 0 is 1; got {}",
            lift[0]
        );
    }
}
