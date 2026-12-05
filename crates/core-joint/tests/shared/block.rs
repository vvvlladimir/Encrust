//! A block cut in two and joined, shared by the tests of joints for resin.

use core_geometry::{Mesh, Plane, Scalar, Vec3, cuboid, diagnose, signed_volume};
use core_joint::{Fit, Frustum, JointKind, Joints, Pegs, cut_and_join};

pub const PI: Scalar = std::f32::consts::PI;
pub const HALF_MM3: Scalar = 40.0 * 20.0 * 10.0;

/// A 40 by 20 by 20 mm block, cut through the middle of its height.
pub fn block() -> (Mesh, Plane) {
    let mesh = cuboid(Vec3::ZERO, Vec3::new(40.0, 20.0, 20.0));
    (mesh, Plane::at(Vec3::Z, 10.0).expect("+Z is a direction"))
}

/// One 4 mm peg 6 mm long.
pub fn one_peg() -> Pegs {
    Pegs {
        per_piece: 1,
        auto_size: false,
        keyed: false,
        ..Pegs::default()
    }
}

pub fn of_kind(kind: JointKind) -> Joints {
    Joints {
        kind: Some(kind),
        pegs: one_peg(),
        frustum: Frustum {
            pegs: one_peg(),
            ..Frustum::default()
        },
        ..Joints::default()
    }
}

pub fn volume(mesh: &Mesh, what: &str) -> Scalar {
    let report = diagnose(mesh);
    assert_eq!(report.boundary_edges, 0, "{what} is open: {report:?}");
    signed_volume(mesh)
}

/// The block's halves joined, and what they hold over and under a plain half.
pub fn halves(joints: &Joints) -> (Mesh, Mesh, [Scalar; 2], Fit) {
    let (mesh, plane) = block();
    let cut = cut_and_join(&mesh, None, plane, Some(joints)).expect("the plane crosses it");
    assert_eq!(cut.unjoined, None, "{:?}", joints.kind);
    let joined = cut.joined;
    let gained = volume(&joined.below, "the lower half") - HALF_MM3;
    let lost = HALF_MM3 - volume(&joined.above, "the upper half");
    (joined.below, joined.above, [gained, lost], joined.fit)
}

pub fn near(actual: Scalar, expected: Scalar, share: Scalar, why: &str) {
    assert!(
        (actual - expected).abs() <= share * expected.abs(),
        "{why}: expected {expected}, got {actual}"
    );
}
