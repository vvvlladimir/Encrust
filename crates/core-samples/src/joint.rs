//! The joint gauge: one joint cut into a pair of small blocks at each clearance, so which pair
//! goes together tells the clearance the resin wants; see `docs/design/joints.md`.

use core_geometry::{Mesh, Plane, Quat, Scalar, Transform, Vec2, Vec3, cuboid, transform_mesh};
use core_joint::{JointError, JointKind, Joints, cut_and_join};

/// Its STL's name, the same in every language and safe on every file system.
pub const JOINT_GAUGE: &str = "joint-gauge.stl";

/// The clearance of each pair, mm a side, in the order they stand.
const CLEARANCES_MM: [Scalar; 5] = [0.0, 0.05, 0.10, 0.15, 0.20];
/// Between one part of the gauge and the next, mm.
const APART_MM: Scalar = 3.0;
/// Resin round and under what the joint takes, mm, over what it needs.
const ROUND_MM: Scalar = 2.5;
/// The bumps on a lower block's front that count its place in the row, mm.
const BUMP_MM: Vec3 = Vec3::new(0.8, 0.5, 1.2);
const BUMP_PITCH_MM: Scalar = 1.6;
/// How far a bump reaches into its block, mm.
const EMBED_MM: Scalar = 0.2;

/// The fit gauge of `joints` as set, sizes off the face aside: for each clearance from 0 to
/// 0.2 mm a lower block, its upper one lying on its back behind it, and what goes between them.
/// The lower blocks are marked with one to five bumps. [`JointError`] where the joint cannot be
/// built at its sizes.
pub fn joint_gauge(joints: &Joints) -> Result<Mesh, JointError> {
    let mut gauge = Mesh::default();
    let mut x = 0.0;
    for (place, clearance_mm) in CLEARANCES_MM.into_iter().enumerate() {
        let joint = alone(joints, clearance_mm);
        let size = block_mm(&joint);
        for part in pair(&joint, size, place + 1)? {
            let at = Transform::from_translation(Vec3::X * x);
            gauge.append(&transform_mesh(&part, at));
        }
        x += size.x + APART_MM;
    }
    Ok(gauge)
}

/// `joints` as one fixing of its sizes with `clearance_mm` round it, in the middle of its face.
fn alone(joints: &Joints, clearance_mm: Scalar) -> Joints {
    let mut joints = joints.clone();
    joints.at.clear();
    for pegs in [&mut joints.pegs, &mut joints.frustum.pegs] {
        pegs.per_piece = 1;
        pegs.auto_size = false;
        pegs.clearance_mm = clearance_mm;
    }
    (joints.magnets.per_piece, joints.rod.per_piece) = (1, 1);
    joints.magnets.clearance_mm = clearance_mm;
    joints.rod.clearance_mm = clearance_mm;
    joints.key.clearance_mm = clearance_mm;
    joints.dovetail.clearance_mm = clearance_mm;
    joints.ball.clearance_mm = clearance_mm;
    joints
}

/// The block that holds the joint: how wide and deep it is, and how tall each half of it.
fn block_mm(joints: &Joints) -> Vec3 {
    // A triangle's socket is wider by twice its clearance, a ball's half leans over its own.
    let (across, over) = match joints.kind {
        None => (0.0, 0.0),
        Some(JointKind::Pins | JointKind::Dowels) => {
            (joints.pegs.diameter_mm, joints.pegs.length_mm)
        }
        Some(JointKind::Frustum) => {
            let pegs = &joints.frustum.pegs;
            (pegs.diameter_mm, pegs.length_mm)
        }
        Some(JointKind::Magnets) => (joints.magnets.diameter_mm, joints.magnets.thickness_mm),
        Some(JointKind::Rod) => (joints.rod.diameter_mm, joints.rod.depth_mm),
        Some(JointKind::Key) => (4.0 * joints.key.width_mm, joints.key.height_mm),
        Some(JointKind::Dovetail) => {
            let dovetail = &joints.dovetail;
            let lean = 2.0 * dovetail.depth_mm * dovetail.flank_deg.to_radians().tan();
            (dovetail.width_mm + 2.0 * lean, dovetail.depth_mm)
        }
        Some(JointKind::Ball) => (joints.ball.diameter_mm, 1.5 * joints.ball.diameter_mm),
    };
    let bumps = CLEARANCES_MM.len() as Scalar * BUMP_PITCH_MM;
    let side = (across + 2.0 * ROUND_MM).max(bumps);
    Vec3::new(side, side, over + joints.glue_mm.max(0.0) + ROUND_MM)
}

/// A block cut and joined: its lower half standing at the origin, its upper lying on its back
/// behind it and its loose dowels in front, every part on the plate.
fn pair(joints: &Joints, size: Vec3, place: usize) -> Result<Vec<Mesh>, JointError> {
    let whole = cuboid(Vec3::ZERO, Vec3::new(size.x, size.y, 2.0 * size.z));
    let plane = Plane {
        point: Vec3::Z * size.z,
        normal: Vec3::Z,
    };
    let Some(cut) = cut_and_join(&whole, None, plane, Some(joints)) else {
        return Ok(Vec::new());
    };
    if let Some(error) = cut.unjoined {
        return Err(error);
    }
    let mut lower = cut.joined.below;
    lower.append(&bumps(place));
    let back = Transform {
        rotation: Quat::from_rotation_x(std::f32::consts::PI),
        translation: Vec3::new(0.0, 2.0 * size.y + APART_MM, 2.0 * size.z),
        ..Transform::default()
    };
    let mut parts = vec![lower, transform_mesh(&cut.joined.above, back)];
    let mut front = -APART_MM - BUMP_MM.y;
    for dowel in cut.joined.loose {
        front -= dowel.radius_mm;
        let at = Vec2::new(size.x / 2.0, front).extend(0.0);
        parts.push(transform_mesh(&dowel.mesh, Transform::from_translation(at)));
        front -= dowel.radius_mm + APART_MM;
    }
    Ok(parts)
}

/// `count` bumps in a row up the front of a block.
fn bumps(count: usize) -> Mesh {
    let mut mesh = Mesh::default();
    for bump in 0..count {
        let x = BUMP_PITCH_MM / 2.0 + bump as Scalar * BUMP_PITCH_MM;
        let low = Vec3::new(x, -BUMP_MM.y, 1.0);
        mesh.append(&cuboid(low, low + BUMP_MM + Vec3::Y * EMBED_MM));
    }
    mesh
}

#[cfg(test)]
mod tests {
    use core_geometry::{diagnose, list_shells, signed_volume};

    use super::*;

    #[test]
    fn a_gauge_of_every_kind_is_closed_and_stands_on_the_plate() {
        for kind in JointKind::ALL {
            for flipped in [false, true] {
                let joints = Joints {
                    kind: Some(kind),
                    flipped,
                    ..Joints::default()
                };
                let gauge = joint_gauge(&joints).expect("the default sizes build");
                let report = diagnose(&gauge);
                assert_eq!(report.boundary_edges, 0, "{kind:?}: {report:?}");
                let low = gauge.aabb().expect("it has bounds").mins.z;
                assert!(low.abs() < 1e-3, "{kind:?} stands at {low}");
            }
        }
    }

    #[test]
    fn a_wider_clearance_takes_more_out_of_its_block() {
        for kind in JointKind::ALL {
            let joints = Joints {
                kind: Some(kind),
                ..Joints::default()
            };
            let upper = |clearance| {
                let joint = alone(&joints, clearance);
                let size = block_mm(&joint);
                let parts = pair(&joint, size, 1).expect("the default sizes build");
                signed_volume(&parts[1])
            };
            let held: Vec<Scalar> = CLEARANCES_MM.into_iter().map(upper).collect();
            assert!(held.is_sorted_by(|a, b| a > b), "{kind:?}: {held:?}");
        }
    }

    #[test]
    fn a_gauge_of_dowels_has_ten_blocks_five_dowels_and_fifteen_bumps() {
        let joints = Joints {
            kind: Some(JointKind::Dowels),
            ..Joints::default()
        };
        let gauge = joint_gauge(&joints).expect("the default sizes build");
        assert_eq!(list_shells(&gauge).len(), 10 + 5 + 15);
    }

    #[test]
    fn a_joint_that_cannot_be_built_has_no_gauge() {
        let mut joints = Joints {
            kind: Some(JointKind::Pins),
            ..Joints::default()
        };
        joints.pegs.length_mm = 0.0;
        let refused = joint_gauge(&joints);
        assert!(matches!(refused, Err(JointError::BadSize { .. })));
    }
}
