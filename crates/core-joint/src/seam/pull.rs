//! The way a curved seam's halves come straight apart along; see `docs/design/joints.md`,
//! "A curved seam".

use core_geometry::{Scalar, Vec3};

/// Under this cosine to the way the halves pull apart, a face of a seam stands square to it.
const SQUARE_COS: Scalar = 1e-3;

/// The most of a seam that may face the other way and still come apart: slivers at its rim,
/// where the line it was cut along doubles back on itself, not a fold.
const TURNED_SHARE: Scalar = 0.05;

/// Steps of the search for the narrowest cone round the seam's normals, at most; the cone
/// found is within a few degrees of the narrowest by then.
const STEPS: usize = 96;

/// The least cosine of a way found to the way asked: nearer square, which side of the seam
/// the part lies on is not told by `toward`.
const LEAST_COS: Scalar = 0.1;

/// How far `way` is turned toward the faces against it each step, some 1.5°, and the steps
/// at most: a polish near the cone's middle, not a search.
const SETTLE_STEP: Scalar = 0.025;
const SETTLE_STEPS: usize = 16;

/// The way a seam whose faces have `normals`, each twice its area long, comes apart along, on
/// `toward`'s side; none where there is none. See `docs/design/joints.md`, "A curved seam".
pub(super) fn pull(normals: &[Vec3], toward: Vec3) -> Option<Vec3> {
    if comes_apart(normals, toward) {
        return Some(toward);
    }
    let facing: Vec3 = normals.iter().sum();
    let sign = if facing.dot(toward) < 0.0 { -1.0 } else { 1.0 };
    let normals: Vec<Vec3> = normals.iter().map(|normal| *normal * sign).collect();
    let way = settled(&normals, narrowest_cone(&normals, toward)?);
    let way = if way.dot(toward) < 0.0 { -way } else { way };
    (way.dot(toward) > LEAST_COS && comes_apart(&normals, way)).then_some(way)
}

/// `way` turned toward the faces still against it until the seam comes apart along it.
fn settled(normals: &[Vec3], mut way: Vec3) -> Vec3 {
    for _ in 0..SETTLE_STEPS {
        if comes_apart(normals, way) {
            break;
        }
        let against: Vec3 = (normals.iter())
            .filter(|normal| normal.normalize_or_zero().dot(way) < -SQUARE_COS)
            .sum();
        let Some(turn) = against.try_normalize() else {
            break;
        };
        way = (way + turn * SETTLE_STEP).normalize();
    }
    way
}

/// Whether, but for slivers, the seam's faces all face along `way` or lie square to it.
pub(super) fn comes_apart(normals: &[Vec3], way: Vec3) -> bool {
    let (mut along, mut against) = (0.0, 0.0);
    for normal in normals {
        let cos = normal.normalize_or_zero().dot(way);
        if cos > SQUARE_COS {
            along += normal.length();
        } else if cos < -SQUARE_COS {
            against += normal.length();
        }
    }
    along.max(against) > 0.0 && along.min(against) <= TURNED_SHARE * along.max(against)
}

/// The middle of the narrowest cone holding the unit normals of all but a sliver of the seam,
/// by Bădoiu and Clarkson's walk: each step a share smaller toward the normal furthest out.
fn narrowest_cone(normals: &[Vec3], start: Vec3) -> Option<Vec3> {
    let total: Scalar = normals.iter().map(|normal| normal.length()).sum();
    let sliver = 0.5 * TURNED_SHARE * total;
    let mut faces: Vec<(Vec3, Scalar)> = (normals.iter())
        .filter_map(|normal| Some((normal.try_normalize()?, normal.length())))
        .collect();
    let mut way = start.try_normalize()?;
    for step in 1..=STEPS {
        let furthest = first_past(&mut faces, way, sliver)?;
        way = way
            .lerp(furthest, 1.0 / (step as Scalar + 1.0))
            .try_normalize()?;
    }
    Some(way)
}

/// The normal of `faces` at which their area, taken furthest from `way` first, passes
/// `sliver`: a weighted selection, linear in the faces where a sort is not.
fn first_past(faces: &mut [(Vec3, Scalar)], way: Vec3, mut sliver: Scalar) -> Option<Vec3> {
    let mut faces = faces;
    loop {
        if faces.is_empty() {
            return None;
        }
        let middle = faces.len() / 2;
        faces.select_nth_unstable_by(middle, |a, b| a.0.dot(way).total_cmp(&b.0.dot(way)));
        let before: Scalar = faces[..middle].iter().map(|(_, area)| area).sum();
        if before > sliver {
            faces = &mut faces[..middle];
        } else if before + faces[middle].1 > sliver {
            return Some(faces[middle].0);
        } else {
            sliver -= before + faces[middle].1;
            faces = &mut faces[middle + 1..];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_normal_past_a_sliver_is_the_one_a_sort_finds() {
        let mut faces: Vec<(Vec3, Scalar)> = (0..40)
            .map(|at| {
                let turn = at as Scalar * 0.37;
                (
                    Vec3::new(turn.cos(), turn.sin(), 0.3).normalize(),
                    0.5 + (at % 7) as Scalar,
                )
            })
            .collect();
        let way = Vec3::new(0.2, 0.9, 0.4).normalize();
        for sliver in [0.0, 3.0, 40.0, 150.0] {
            let mut sorted = faces.clone();
            sorted.sort_by(|a, b| a.0.dot(way).total_cmp(&b.0.dot(way)));
            let mut passed = 0.0;
            let by_sort = sorted.iter().find(|(_, area)| {
                passed += area;
                passed > sliver
            });
            assert_eq!(
                first_past(&mut faces, way, sliver),
                by_sort.map(|(at, _)| *at),
                "{sliver}"
            );
        }
    }

    /// Two faces of a roof, one leaning 37° off up and one 53° off sideways and down a little.
    fn roof() -> [Vec3; 2] {
        [Vec3::new(0.6, 0.0, 0.8), Vec3::new(0.8, 0.0, -0.6)]
    }

    #[test]
    fn a_seam_that_comes_apart_along_the_way_asked_keeps_it() {
        let normals = [Vec3::new(0.1, 0.0, 1.0), Vec3::new(-0.1, 0.0, 1.0)];
        assert_eq!(pull(&normals, Vec3::Z), Some(Vec3::Z));
    }

    #[test]
    fn a_seam_with_faces_against_the_way_asked_comes_apart_along_their_middle() {
        let way = pull(&roof(), Vec3::Z).expect("both faces lean toward +x");
        let middle = (roof()[0] + roof()[1]).normalize();
        assert!(
            way.dot(middle) > 0.99,
            "the faces are 90° apart, so the way is their middle {middle}, got {way}"
        );
    }

    #[test]
    fn a_seam_facing_every_way_comes_apart_along_none() {
        let normals = [Vec3::X, Vec3::NEG_X, Vec3::Y, Vec3::NEG_Y];
        assert_eq!(pull(&normals, Vec3::Z), None);
    }

    #[test]
    fn a_seam_facing_against_the_way_asked_comes_apart_along_it_as_well() {
        let normals = roof().map(|normal| -normal);
        let way = pull(&normals, Vec3::Z).expect("the roof faces down");
        let middle = (roof()[0] + roof()[1]).normalize();
        assert!(
            way.dot(middle) > 0.99,
            "the way is the roof's middle {middle}, got {way}"
        );
    }

    #[test]
    fn a_way_square_to_the_way_asked_is_refused() {
        let normals = [Vec3::new(1.0, 0.0, -0.5), Vec3::new(1.0, 0.0, 0.5)];
        assert_eq!(
            pull(&normals, Vec3::Z),
            None,
            "the faces come apart along x alone"
        );
    }
}
