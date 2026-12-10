//! What is asked of a joint for resin on a block cut in two: fixings put by hand, the cut face
//! under a ray, a resin's drift, and sizes that cannot be built refused by name.
#![expect(
    clippy::expect_used,
    reason = "a broken fixture must fail the run loudly"
)]

use core_geometry::{Plane, Ray, Scalar, Vec3};
use core_joint::{
    Ball, Dovetail, Fit, JointAsked, JointError, JointKind, Joints, Nearby, Pegs, Refusal, Rod,
    joinable,
};

#[path = "shared/block.rs"]
mod block;

use block::*;

fn by_hand(at: &[Vec3]) -> Fit {
    let (mesh, plane) = block();
    let joints = Joints {
        at: at.to_vec(),
        ..of_kind(JointKind::Pins)
    };
    let on = joinable(mesh, None, plane).expect("the plane crosses it");
    let (fit, shown) = on
        .fit(&joints, &Nearby::default())
        .expect("it can be built");
    assert_eq!(shown.refused.faces.is_empty(), fit.placed == fit.asked);
    fit
}

#[test]
fn a_pin_asked_at_a_place_stands_there() {
    let at = Vec3::new(8.0, 12.0, 10.0);
    let fit = by_hand(&[at + Vec3::Z * 3.0]);
    assert_eq!((fit.asked, fit.placed), (1, 1));
    assert!(
        fit.spots[0].at_mm.distance(at) < 1e-4,
        "set down on the cut"
    );
    assert_eq!(fit.spots[0].refused, None);
}

#[test]
fn a_place_that_does_not_fit_says_why_and_the_others_stay() {
    let fit = by_hand(&[
        Vec3::new(10.0, 10.0, 10.0),
        Vec3::new(12.0, 10.0, 10.0),
        Vec3::new(1.0, 10.0, 10.0),
        Vec3::new(60.0, 10.0, 10.0),
        Vec3::new(30.0, 10.0, 10.0),
    ]);
    let why: Vec<Option<Refusal>> = fit.spots.iter().map(|spot| spot.refused).collect();
    assert_eq!(
        why,
        [
            None,
            Some(Refusal::Crowded),
            Some(Refusal::AtEdge),
            Some(Refusal::OffFace),
            None
        ]
    );
    assert_eq!((fit.asked, fit.placed), (5, 2));
}

#[test]
fn a_place_over_too_little_is_shallow() {
    let (mesh, _) = block();
    let plane = Plane::at(Vec3::Z, 18.0).expect("+Z is a direction");
    let joints = Joints {
        at: vec![Vec3::new(20.0, 10.0, 18.0)],
        ..of_kind(JointKind::Pins)
    };
    let on = joinable(mesh, None, plane).expect("the plane crosses it");
    let (fit, _) = on
        .fit(&joints, &Nearby::default())
        .expect("it can be built");
    assert_eq!(fit.spots[0].refused, Some(Refusal::Shallow));
}

#[test]
fn the_places_a_spread_took_asked_by_hand_are_taken_again() {
    let (mesh, plane) = block();
    let joints = Joints {
        pegs: Pegs::default(),
        ..of_kind(JointKind::Pins)
    };
    let on = joinable(mesh, None, plane).expect("the plane crosses it");
    let (spread, _) = on
        .fit(&joints, &Nearby::default())
        .expect("it can be built");
    let joints = Joints {
        at: spread.spots.iter().map(|spot| spot.at_mm).collect(),
        ..joints
    };
    let (again, _) = on
        .fit(&joints, &Nearby::default())
        .expect("it can be built");
    assert_eq!((again.asked, again.placed), (2, 2));
}

#[test]
fn the_cut_face_is_found_under_a_ray_through_the_model() {
    let (mesh, plane) = block();
    let on = joinable(mesh, None, plane).expect("the plane crosses it");
    let down = |x| Ray::new(Vec3::new(x, 10.0, 50.0), Vec3::NEG_Z);
    let at = on.face_under(&down(8.0)).expect("the face is under it");
    assert!(at.distance(Vec3::new(8.0, 10.0, 10.0)) < 1e-4);
    assert_eq!(on.face_under(&down(60.0)), None);
    let area: Scalar = (on.face().triangles())
        .map(|triangle| triangle.normal_unnormalized().length() / 2.0)
        .sum();
    near(area, 800.0, 1e-4, "40 by 20 mm");
}

#[test]
fn a_resin_that_prints_holes_wide_gets_a_tighter_socket() {
    let mut joints = of_kind(JointKind::Pins);
    let (_, _, [_, plain], _) = halves(&joints);
    joints.drift.fit_mm = 0.1;
    let (_, _, [_, tight], _) = halves(&joints);
    let bare = PI * 6.1;
    near(
        plain - tight,
        bare * (2.1 * 2.1 - 4.0),
        0.2,
        "0.1 mm less a side, and 0.1 mm less deep",
    );
}

#[test]
fn a_size_an_angle_or_a_share_that_cannot_be_built_is_refused_by_name() {
    let (mesh, plane) = block();
    let on = joinable(mesh, None, plane).expect("the plane crosses it");
    let error = |joints: &Joints| {
        on.fit(joints, &Nearby::default())
            .expect_err("it cannot be built")
    };
    for (asked, what) in [
        (
            Joints {
                rod: Rod {
                    diameter_mm: 0.0,
                    ..Rod::default()
                },
                ..of_kind(JointKind::Rod)
            },
            "rod diameter",
        ),
        (
            Joints {
                dovetail: Dovetail {
                    depth_mm: Scalar::NAN,
                    ..Dovetail::default()
                },
                ..of_kind(JointKind::Dovetail)
            },
            "dovetail depth",
        ),
    ] {
        let error = error(&asked);
        assert!(
            matches!(error, JointError::BadSize { what: named, .. } if named == what),
            "{error:?}"
        );
    }
    let loose = Joints {
        ball: Ball {
            grip_pct: 90.0,
            ..Ball::default()
        },
        ..of_kind(JointKind::Ball)
    };
    assert!(matches!(
        error(&loose),
        JointError::OutOfRange {
            what: "ball grip",
            ..
        }
    ));
    let slips = Joints {
        ball: Ball {
            grip_pct: 60.0,
            ..Ball::default()
        },
        ..of_kind(JointKind::Ball)
    };
    assert!(
        matches!(error(&slips), JointError::NoGrip { least_pct } if (least_pct - 63.0).abs() < 1.0),
        "a 3.1 mm cup is over 3 mm wide less than 13 % under its middle"
    );
    let mut pointed = of_kind(JointKind::Frustum);
    pointed.frustum.taper_deg = 45.0;
    assert!(matches!(error(&pointed), JointError::NoTip { .. }));
}

#[test]
fn a_cone_sized_from_the_face_keeps_a_tip_at_any_angle() {
    let asked = JointAsked {
        angle_deg: Some(45.0),
        ..JointAsked::default()
    };
    let joints = Joints::asked(Some(JointKind::Frustum), &asked);
    let (_, _, [gained, _], fit) = halves(&joints);
    assert!(fit.placed > 0 && gained > 0.0, "{fit:?}");
}
