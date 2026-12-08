//! What a cut face is told to take of a joint before it is built. What has to hold is that it is
//! what the build then does, that nothing is made smaller unsaid, and that the size offered fits.
#![expect(
    clippy::expect_used,
    reason = "a broken fixture must fail the run loudly"
)]

use core_geometry::{
    Bvh, Mesh, Plane, Scalar, Vec3, cuboid, cut, cylinder, severed, signed_volume, turns,
};
use core_joint::{
    Change, Fit, Joinable, JointError, JointKind, Joints, Magnets, Nearby, Pegs, Refusal, Shown,
    Size, cut_and_join, join_along, joinable, joinable_along,
};

/// A 40 mm bar of `radius` cut square across, 30 mm up.
fn bar(radius: Scalar) -> (Mesh, Plane) {
    let bar = cylinder(Vec3::ZERO, Vec3::new(0.0, 0.0, 40.0), radius, 64);
    (bar, Plane::at(Vec3::Z, 30.0).expect("+Z is a direction"))
}

fn on_plane(mesh: Mesh, plane: Plane) -> Joinable {
    joinable(mesh, None, plane).expect("the plane crosses it")
}

fn fit(on: &Joinable, joints: &Joints) -> (Fit, Shown) {
    on.fit(joints, &Nearby::default())
        .expect("the sizes can be built")
}

#[test]
fn a_ball_recommendation_keeps_the_cup_able_to_grip() {
    let mesh = cuboid(Vec3::ZERO, Vec3::new(12.0, 12.0, 40.0));
    let on = on_plane(mesh, Plane::at(Vec3::Z, 20.0).expect("a horizontal plane"));
    let mut joints = Joints {
        kind: Some(JointKind::Ball),
        ..Joints::default()
    };
    joints.ball.diameter_mm = 12.0;
    joints.ball.clearance_mm = 0.4;
    joints.ball.grip_pct = 70.0;
    let (found, _) = fit(&on, &joints);
    assert_eq!(
        found.placed, 0,
        "a 12 mm ball leaves no wall in a 12 mm face"
    );
    let offered = taken(joints, &found);
    assert!(offered.check().is_ok(), "an offered cup must grip the ball");
}

#[test]
fn a_plane_cut_does_not_shorten_a_long_pin_for_assembly_travel() {
    let mesh = cuboid(Vec3::ZERO, Vec3::new(20.0, 20.0, 100.0));
    let plane = Plane::at(Vec3::Z, 50.0).expect("a horizontal plane");
    let mut joints = Joints {
        kind: Some(JointKind::Pins),
        ..Joints::default()
    };
    joints.pegs.auto_size = false;
    joints.pegs.per_piece = 1;
    joints.pegs.length_mm = 40.0;
    let (found, _) = fit(&on_plane(mesh.clone(), plane), &joints);
    let built = cut_and_join(&mesh, None, plane, Some(&joints)).expect("the plane cuts the block");
    let [_, length] = found.spots[0].size_mm.expect("the pin fits");
    assert!(
        (length - 40.0).abs() < 0.01,
        "the upper half has 50 mm for a 40 mm pin"
    );
    assert_eq!(found, built.joined.fit);
}

#[test]
fn only_one_manually_placed_ball_can_pivot_on_a_face() {
    let mesh = cuboid(Vec3::ZERO, Vec3::new(40.0, 20.0, 40.0));
    let on = on_plane(mesh, Plane::at(Vec3::Z, 20.0).expect("a horizontal plane"));
    let joints = Joints {
        kind: Some(JointKind::Ball),
        at: vec![Vec3::new(10.0, 10.0, 20.0), Vec3::new(30.0, 10.0, 20.0)],
        ..Joints::default()
    };
    let (found, _) = fit(&on, &joints);
    assert_eq!(found.placed, 1, "the 40 by 20 mm face takes one pivot");
    assert_eq!(found.spots[1].refused, Some(Refusal::AnotherBall));
    let [diameter, height] = found.spots[0].size_mm.expect("built dimensions");
    let radius = joints.ball.diameter_mm / 2.0;
    let under = (2.0 * joints.ball.grip_pct / 100.0 - 1.0) * radius;
    let swing = (radius * radius - under * under).sqrt() * joints.ball.swing_deg.to_radians().tan();
    assert!((diameter - 2.0 * radius).abs() < 0.01, "the ball diameter");
    assert!(
        (height - (radius + under + swing)).abs() < 0.01,
        "the ball's height above the face"
    );
}

fn magnets(diameter_mm: Scalar, thickness_mm: Scalar) -> Joints {
    Joints {
        kind: Some(JointKind::Magnets),
        magnets: Magnets {
            per_piece: 1,
            diameter_mm,
            thickness_mm,
            ..Magnets::default()
        },
        ..Joints::default()
    }
}

fn key(width_mm: Scalar, height_mm: Scalar) -> Joints {
    let mut joints = Joints {
        kind: Some(JointKind::Key),
        ..Joints::default()
    };
    (joints.key.width_mm, joints.key.height_mm) = (width_mm, height_mm);
    joints
}

/// `joints` with every size `fit` offers.
fn taken(mut joints: Joints, fit: &Fit) -> Joints {
    for most in &fit.most {
        *most.size.held(&mut joints) = most.mm;
    }
    joints
}

#[test]
fn a_magnet_too_wide_is_offered_the_widest_that_fits() {
    let (mesh, plane) = bar(3.0);
    let on = on_plane(mesh, plane);
    let (found, shown) = fit(&on, &magnets(6.0, 2.0));
    assert_eq!((found.asked, found.placed, found.bare), (1, 0, 1));
    let widest = (found.most.iter())
        .find(|most| most.size == Size::MagnetDiameter)
        .expect("a narrower magnet fits");
    // 3 mm of radius less 0.4 mm of wall and 0.1 mm of clearance, to a grid of 0.05 mm.
    assert!(
        (widest.mm - 5.0).abs() < 0.21,
        "2 × (3 − 0.4 − 0.1) is 5 mm, got {}",
        widest.mm
    );
    assert!(shown.stands.faces.is_empty());
    assert!(
        !shown.refused.faces.is_empty(),
        "the one that does not fit is drawn"
    );
    let (again, _) = fit(&on, &taken(magnets(6.0, 2.0), &found));
    assert_eq!(again.placed, 1, "what is offered goes in");
}

#[test]
fn a_magnet_too_wide_for_one_piece_of_two_is_offered_the_size_that_fits_both() {
    let (mut mesh, plane) = bar(3.0);
    mesh.append(&cylinder(
        Vec3::X * 20.0,
        Vec3::new(20.0, 0.0, 40.0),
        6.0,
        64,
    ));
    let on = on_plane(mesh, plane);
    let (found, _) = fit(&on, &magnets(6.0, 2.0));
    assert_eq!(
        (found.asked, found.placed),
        (2, 1),
        "only the wide bar takes one"
    );
    assert!(
        !found.together,
        "the diameter alone lets both in: {found:?}"
    );
    let (again, _) = fit(&on, &taken(magnets(6.0, 2.0), &found));
    assert_eq!(
        again.placed, 2,
        "what is offered goes in on both: {found:?}"
    );
}

#[test]
fn a_magnet_too_wide_and_too_thick_is_offered_both_at_once() {
    let mesh = cuboid(Vec3::ZERO, Vec3::new(8.0, 8.0, 6.0));
    let plane = Plane::at(Vec3::Z, 3.0).expect("+Z is a direction");
    let on = on_plane(mesh, plane);
    let (found, _) = fit(&on, &magnets(20.0, 10.0));
    assert!(found.together, "neither alone lets it in: {found:?}");
    assert_eq!(found.most.len(), 2);
    let (again, _) = fit(&on, &taken(magnets(20.0, 10.0), &found));
    assert_eq!(again.placed, 1, "what is offered goes in");
}

#[test]
fn a_key_wider_than_its_face_says_how_wide_it_comes_out() {
    let (mesh, plane) = bar(3.0);
    let on = on_plane(mesh, plane);
    let (found, _) = fit(&on, &key(10.0, 2.0));
    let Some(Change::Smaller {
        size: Size::KeyWidth,
        asked_mm,
        built_mm,
    }) = found.changes.first().copied()
    else {
        panic!("a 10 mm key on a 6 mm bar comes out narrower: {found:?}");
    };
    assert!((asked_mm - 10.0).abs() < 1e-6);
    // The thin wall and the clearance leave a plug of 2 × (3 − 0.5) mm.
    assert!(
        (built_mm - 5.0).abs() < 0.21,
        "a plug of 5 mm, got {built_mm}"
    );
    let (again, _) = fit(&on, &taken(key(10.0, 2.0), &found));
    let smaller = |change: &Change| matches!(change, Change::Smaller { .. });
    assert!(!again.changes.iter().any(smaller), "{again:?}");
}

#[test]
fn a_shorter_key_on_a_curved_seam_is_no_secret() {
    // 2.2 mm over a level loop: a 2 mm key takes 2.0 + 0.1 + 0.8, one of 1.0 mm takes 1.9.
    let bar = cylinder(Vec3::ZERO, Vec3::new(0.0, 0.0, 32.2), 5.0, 64);
    let round: Vec<Vec3> = turns(48).map(|at| (at * 5.0).extend(30.0)).collect();
    let cut = severed(&bar, &Bvh::build(&bar), &round, &[]).expect("the loop cuts");
    let on = joinable_along(
        std::sync::Arc::new(bar.clone()),
        (cut.rest.clone(), cut.part.clone()),
        (Some(cut.toward_part), &cut.seam),
    )
    .expect("a level seam comes straight apart");
    let (found, _) = fit(&on, &key(1.2, 2.0));
    let height = found.changes.iter().find_map(|change| match change {
        Change::Smaller {
            size: Size::KeyHeight,
            built_mm,
            ..
        } => Some(*built_mm),
        _ => None,
    });
    assert_eq!(height, Some(1.0), "{found:?}");
    let sides = (cut.rest, cut.part);
    let seam = (Some(cut.toward_part), &cut.seam);
    let built = join_along(&bar, sides, seam, Some(&key(1.2, 2.0)));
    assert_eq!(built.joined.fit, found, "what was told is what was built");
}

#[test]
fn a_peg_shortened_to_its_depth_says_so() {
    let mesh = cuboid(Vec3::ZERO, Vec3::new(40.0, 10.0, 15.5));
    let plane = Plane::at(Vec3::Z, 10.0).expect("+Z is a direction");
    let joints = Joints {
        kind: Some(JointKind::Pins),
        pegs: Pegs {
            auto_size: false,
            ..Pegs::default()
        },
        ..Joints::default()
    };
    let (found, _) = fit(&on_plane(mesh, plane), &joints);
    let Some(Change::Smaller {
        size: Size::PegLength,
        built_mm,
        ..
    }) = found.changes.first().copied()
    else {
        panic!("a 6 mm pin does not fit in 5.5 mm: {found:?}");
    };
    assert!(
        (built_mm - 4.6).abs() < 0.01,
        "5.5 − 0.8 − 0.1 is 4.6 mm, got {built_mm}"
    );
}

#[test]
fn a_thinner_wall_round_a_magnet_is_no_secret() {
    let (mesh, plane) = bar(3.2);
    let (found, _) = fit(&on_plane(mesh, plane), &magnets(5.0, 2.0));
    assert_eq!(found.placed, 1);
    assert_eq!(found.changes, [Change::ThinWall { wall_mm: 0.4 }]);
}

#[test]
fn what_is_told_before_is_what_is_built() {
    let (mesh, plane) = bar(5.0);
    for kind in JointKind::ALL {
        let joints = Joints {
            kind: Some(kind),
            ..Joints::default()
        };
        let on = joinable(mesh.clone(), None, plane).expect("the plane crosses the bar");
        let (told, shown) = fit(&on, &joints);
        let built = cut_and_join(&mesh, None, plane, Some(&joints)).expect("it cuts");
        assert_eq!(built.joined.fit, told, "{kind:?}");
        assert!(signed_volume(&shown.stands) > 0.0, "{kind:?} is drawn");
    }
}

#[test]
fn a_plain_cut_is_asked_nothing_and_a_size_that_is_none_is_refused() {
    let (mesh, plane) = bar(5.0);
    let on = on_plane(mesh.clone(), plane);
    assert_eq!(fit(&on, &Joints::default()).0, Fit::default());
    let refused = on.fit(&magnets(0.0, 2.0), &Nearby::default());
    assert!(matches!(refused, Err(JointError::BadSize { .. })));
    let seam = cut(&mesh, plane).below;
    let halves = (mesh.clone(), mesh.clone());
    let none = joinable_along(std::sync::Arc::new(mesh), halves, (None, &seam));
    assert!(matches!(none, Err(JointError::NotRelief)));
}
