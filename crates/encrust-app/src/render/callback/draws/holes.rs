//! The holes, channels and pockets of one model, carried onto the plate for the shader.

use core_geometry::{Scalar, Transform, Vec3};
use core_volume::{Channel, DrainHole, MOUTH_LIFT_MM};

use crate::render::gpu::{DrainCut, MAX_CUTS, PlateBox};

/// The holes and channels of one model, in plate millimetres, ready for the shader.
///
/// A channel is handed over a leg at a time with its mitres, the same prism `core-volume`
/// meshes it as. Past `MAX_CUTS` a plate is drawn with its later holes uncut.
pub(crate) fn cuts_of(
    drains: &[DrainHole],
    channels: &[Channel],
    transform: Transform,
) -> Vec<DrainCut> {
    let matrix = transform.to_matrix();
    let smallest = transform.least_scale();
    let place = |point: Vec3, radius_mm: Scalar| {
        let at = matrix.transform_point3(point);
        [at.x, at.y, at.z, radius_mm * smallest]
    };

    let mut cuts = Vec::new();
    for hole in drains {
        let Some(axis) = hole.axis.try_normalize() else {
            continue;
        };
        let radius = hole.diameter_mm / 2.0;
        cuts.push(DrainCut {
            mouth: place(hole.at - axis * hole.lift_mm.max(MOUTH_LIFT_MM), radius),
            tip: place(hole.at + axis * hole.depth_mm, radius * hole.taper),
            corner: corner_of(hole.corner(), hole.axis, transform),
            ..DrainCut::default()
        });
    }
    for channel in channels {
        let radius = channel.diameter_mm / 2.0;
        let sides = channel.shape.corners();
        for leg in channel.legs() {
            let axis = leg.to - leg.from;
            let mut cut = DrainCut {
                mouth: place(leg.from, radius),
                tip: place(leg.to, radius),
                corner: corner_of(sides.map(|sides| (leg.corner, sides)), axis, transform),
                start: mitre_of(leg.start, transform),
                end: mitre_of(leg.end, transform),
            };
            // A channel is open at both ends, which the shader reads off the sign of the far
            // radius; its legs meet at their mitres.
            cut.tip[3] = -cut.tip[3];
            cuts.push(cut);
        }
    }
    cuts.truncate(MAX_CUTS);
    cuts
}

/// A channel leg's mitre plane carried onto the plate: a plane's normal goes by the inverse
/// transpose; all zero for an end that opens.
fn mitre_of(normal: Option<Vec3>, transform: Transform) -> [f32; 4] {
    let Some(placed) =
        normal.and_then(|normal| (transform.normal_matrix() * normal).try_normalize())
    else {
        return [0.0; 4];
    };
    [placed.x, placed.y, placed.z, 1.0]
}

/// A polygonal cut's first corner about `axis` carried onto the plate, square to the axis
/// there, and its sides; all zero for a round one, which the shader cuts as a circle.
fn corner_of(corner: Option<(Vec3, usize)>, axis: Vec3, transform: Transform) -> [f32; 4] {
    let linear = transform.linear();
    let Some((corner, sides)) = corner else {
        return [0.0; 4];
    };
    let axis = (linear * axis).normalize_or_zero();
    let placed = linear * corner;
    let Some(across) = (placed - axis * placed.dot(axis)).try_normalize() else {
        return [0.0; 4];
    };
    [across.x, across.y, across.z, sides as f32]
}

/// The boxes of the pockets found in one model, carried onto the plate: a pocket travels
/// with the model it was found in, the way a hole does.
pub(super) fn pockets_of(found: &[core_supports::Trapped], transform: Transform) -> Vec<PlateBox> {
    let matrix = transform.to_matrix();
    found
        .iter()
        .map(|pocket| {
            let mut placed = core_geometry::Aabb::new(
                matrix.transform_point3(pocket.bounds.mins),
                matrix.transform_point3(pocket.bounds.mins),
            );
            for index in 1..8 {
                let pick = |axis: usize| match index >> axis & 1 {
                    0 => pocket.bounds.mins[axis],
                    _ => pocket.bounds.maxs[axis],
                };
                placed.take_point(matrix.transform_point3(Vec3::new(pick(0), pick(1), pick(2))));
            }
            PlateBox {
                low: placed.mins.extend(0.0).to_array(),
                high: placed.maxs.extend(0.0).to_array(),
            }
        })
        .collect()
}
