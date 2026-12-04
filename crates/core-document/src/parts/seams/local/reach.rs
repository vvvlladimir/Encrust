//! Where a joint on a loop's seam reads the halves, and whether a change comes there.

use core_edit::CutLine;
use core_geometry::{Scalar, Vec3};

/// How far round its seam a joint on a loop reaches into the halves: an automatic peg is at most
/// 1.2 radii wide and twice that long (`docs/design/joints.md`), and a margin for the clearance.
const AXIAL_SHARE: Scalar = 2.5;
const MARGIN_MM: Scalar = 2.0;

/// Whether `line`, or the cap across it, comes where a joint on `rings`' seam may reach: a
/// cylinder round their middle, square to their plane. A loop with no plane reaches all.
pub(super) fn near(rings: &[CutLine], line: &[CutLine]) -> bool {
    let ours: Vec<Vec3> = rings
        .iter()
        .flat_map(|ring| ring.points.iter().copied())
        .collect();
    let Some((middle, normal)) = plane_of(&ours) else {
        return true;
    };
    let radii = ours
        .iter()
        .map(|at| (*at - middle).reject_from_normalized(normal).length());
    let (most, sum) = radii.fold((0.0, 0.0), |(most, sum): (Scalar, Scalar), radius| {
        (most.max(radius), sum + radius)
    });
    let mean = sum / ours.len() as Scalar;
    let heights = ours.iter().map(|at| (*at - middle).dot(normal).abs());
    let fold = heights.fold(0.0, Scalar::max);
    let (radial, axial) = (most + MARGIN_MM, fold + AXIAL_SHARE * mean + MARGIN_MM);
    let inside = |at: Vec3| {
        let off = at - middle;
        off.dot(normal).abs() <= axial && off.reject_from_normalized(normal).length() <= radial
    };
    line.iter().any(|ring| {
        let Some(centre) = mean_of(&ring.points) else {
            return false;
        };
        // The cap as a fan from its middle: the line, half way in, and the middle.
        let cap = ring
            .points
            .iter()
            .flat_map(|at| [*at, centre.lerp(*at, 0.5)]);
        inside(centre) || cap.into_iter().any(inside)
    })
}

/// The middle of `points` and the way their vector area faces, unit.
fn plane_of(points: &[Vec3]) -> Option<(Vec3, Vec3)> {
    let middle = mean_of(points)?;
    let next = points.iter().cycle().skip(1);
    let area: Vec3 = (points.iter().zip(next))
        .map(|(a, b)| (*a - middle).cross(*b - middle))
        .sum();
    Some((middle, area.try_normalize()?))
}

fn mean_of(points: &[Vec3]) -> Option<Vec3> {
    (!points.is_empty()).then(|| points.iter().sum::<Vec3>() / points.len() as Scalar)
}
