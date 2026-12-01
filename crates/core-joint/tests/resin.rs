//! The joints for resin, each on a block cut in two. What has to hold is that both halves stay
//! closed, that what is added and taken out has the volume its sizes give, that a half comes
//! off the way it is meant to, and that what cannot be built is refused for its own reason.
#![expect(
    clippy::expect_used,
    reason = "a broken fixture must fail the run loudly"
)]

use core_csg::Solid;
use core_geometry::{
    Mesh, Plane, Ray, Scalar, Transform, Vec3, cuboid, cylinder, diagnose, severed, signed_volume,
    transform_mesh, turns,
};
use core_joint::{
    Ball, Change, Dovetail, Fit, Frustum, JointAsked, JointError, JointKind, Joints, Pegs, Profile,
    Refusal, Rod, Size, cut_and_join, join_along, joinable,
};

const PI: Scalar = std::f32::consts::PI;
const HALF_MM3: Scalar = 40.0 * 20.0 * 10.0;

/// A 40 by 20 by 20 mm block, cut through the middle of its height.
fn block() -> (Mesh, Plane) {
    let mesh = cuboid(Vec3::ZERO, Vec3::new(40.0, 20.0, 20.0));
    (mesh, Plane::at(Vec3::Z, 10.0).expect("+Z is a direction"))
}

/// One 4 mm peg 6 mm long.
fn one_peg() -> Pegs {
    Pegs {
        per_piece: 1,
        auto_size: false,
        keyed: false,
        ..Pegs::default()
    }
}

fn of_kind(kind: JointKind) -> Joints {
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

fn volume(mesh: &Mesh, what: &str) -> Scalar {
    let report = diagnose(mesh);
    assert_eq!(report.boundary_edges, 0, "{what} is open: {report:?}");
    signed_volume(mesh)
}

/// The block's halves joined, and what they hold over and under a plain half.
fn halves(joints: &Joints) -> (Mesh, Mesh, [Scalar; 2], Fit) {
    let (mesh, plane) = block();
    let cut = cut_and_join(&mesh, None, plane, Some(joints)).expect("the plane crosses it");
    assert_eq!(cut.unjoined, None, "{:?}", joints.kind);
    let joined = cut.joined;
    let gained = volume(&joined.below, "the lower half") - HALF_MM3;
    let lost = HALF_MM3 - volume(&joined.above, "the upper half");
    (joined.below, joined.above, [gained, lost], joined.fit)
}

fn near(actual: Scalar, expected: Scalar, share: Scalar, why: &str) {
    assert!(
        (actual - expected).abs() <= share * expected.abs(),
        "{why}: expected {expected}, got {actual}"
    );
}

/// What both meshes hold of the same place, mm³.
fn shared(a: &Mesh, b: &Mesh) -> Scalar {
    let solid = |mesh| Solid::new(mesh).expect("a half is a solid");
    let both = solid(a).intersection(&solid(b)).expect("they intersect");
    signed_volume(&both.mesh())
}

#[test]
fn a_pin_of_each_profile_has_its_prisms_volume_and_its_socket_is_wider_by_the_clearance() {
    // The area inside a unit circle of each outline.
    for (profile, area, inner) in [
        (Profile::Hexagon, 2.598, (PI / 6.0).cos()),
        (Profile::Square, 2.0, (PI / 4.0).cos()),
        (Profile::Triangle, 1.299, 0.5),
    ] {
        let mut joints = of_kind(JointKind::Pins);
        joints.pegs.profile = profile;
        let (_, _, [pin, socket], _) = halves(&joints);
        near(
            pin,
            area * 4.0 * 6.0,
            0.07,
            "a prism, less vent and chamfer",
        );
        let around = 2.0 + 0.1 / inner;
        let expected = area * around * around * 6.3;
        near(
            socket,
            expected,
            0.08,
            "a prism 0.1 mm wider a side, and its mouth",
        );
    }
}

#[test]
fn a_round_frustum_has_a_cut_cones_volume() {
    let mut joints = of_kind(JointKind::Frustum);
    joints.frustum.pegs.profile = Profile::Round;
    joints.frustum.pegs.diameter_mm = 6.0;
    let (below, _, [cone, _], _) = halves(&joints);
    let tip = 3.0 - 6.0 * 10f32.to_radians().tan();
    let expected = PI * 6.0 / 3.0 * (9.0 + 3.0 * tip + tip * tip);
    near(cone, expected, 0.08, "pi h / 3 (R2 + R r + r2)");
    let top = below.aabb().expect("a half has bounds").maxs.z;
    near(top, 16.0, 1e-4, "6 mm over the cut at 10 mm");
}

#[test]
fn a_hexagonal_frustum_leans_by_its_angle_across_its_flats() {
    let mut joints = of_kind(JointKind::Frustum);
    joints.frustum.pegs.profile = Profile::Hexagon;
    joints.frustum.pegs.diameter_mm = 6.0;
    let (_, _, [cone, socket], _) = halves(&joints);
    let inner = (PI / 6.0).cos();
    let tip = 3.0 - 6.0 * 10f32.to_radians().tan() / inner;
    let expected = 2.598 * 6.0 / 3.0 * (9.0 + 3.0 * tip + tip * tip);
    near(cone, expected, 0.07, "a hexagonal cone cut off at its tip");
    assert!(socket > cone, "its socket is wider");
}

#[test]
fn a_keyed_set_of_frusta_has_one_smaller_whole() {
    let mut joints = of_kind(JointKind::Frustum);
    joints.frustum.pegs.per_piece = 2;
    let (_, _, [same, _], _) = halves(&joints);
    joints.frustum.pegs.keyed = true;
    let (_, _, [keyed, _], fit) = halves(&joints);
    assert_eq!(fit.placed, 2);
    // 0.7 cubed of one of the two.
    near(
        keyed / same,
        f32::midpoint(1.0, 0.343),
        0.03,
        "one scaled whole",
    );
}

#[test]
fn nothing_of_a_joint_meets_the_other_half_where_it_goes_together() {
    for kind in JointKind::ALL {
        for flipped in [false, true] {
            let joints = Joints {
                flipped,
                ..of_kind(kind)
            };
            let (below, above, _, fit) = halves(&joints);
            assert!(fit.placed > 0, "{kind:?} goes in");
            let both = shared(&below, &above);
            assert!(both.abs() < 0.01, "{kind:?} meets itself by {both} mm3");
        }
    }
}

#[test]
fn a_flipped_joint_stands_on_the_upper_half() {
    for kind in JointKind::ALL.into_iter().filter(|kind| kind.is_carried()) {
        let plain = halves(&of_kind(kind));
        let flipped = halves(&Joints {
            flipped: true,
            ..of_kind(kind)
        });
        let lowest = flipped.1.aabb().expect("a half has bounds").mins.z;
        assert!(lowest < 10.0 - 1.0, "{kind:?} hangs to {lowest}");
        let gained = -flipped.2[1];
        near(gained, plain.2[0], 0.02, "the same body on the other half");
    }
}

#[test]
fn a_rod_leaves_two_holes_and_says_how_long_to_cut_it() {
    let (below, _, [gained, lost], fit) = halves(&of_kind(JointKind::Rod));
    assert_eq!(fit.rods_mm, [10.0], "5 mm into each half");
    let hole = PI * 0.6 * 0.6 * 5.2;
    near(lost, hole, 0.1, "a hole 0.1 mm wider a side, 0.2 mm deeper");
    near(-gained, hole, 0.1, "the same in the other half");
    assert!(below.aabb().expect("a half has bounds").maxs.z <= 10.0 + 1e-4);
}

#[test]
fn a_rod_too_deep_for_its_half_is_cut_shorter_and_says_so() {
    let (mesh, _) = block();
    let plane = Plane::at(Vec3::Z, 16.0).expect("+Z is a direction");
    let on = joinable(mesh, None, plane).expect("the plane crosses it");
    let (fit, _) = on.fit(&of_kind(JointKind::Rod)).expect("it can be built");
    let Some(Change::Smaller {
        size: Size::RodDepth,
        built_mm,
        ..
    }) = fit.changes.first().copied()
    else {
        panic!("a 5 mm hole does not fit in 4 mm: {fit:?}");
    };
    near(
        built_mm,
        4.0 - 0.8 - 0.2,
        0.01,
        "4 mm less the floor and the glue",
    );
    near(fit.rods_mm[0], 2.0 * built_mm, 1e-4, "a rod for both holes");
}

#[test]
fn the_glue_gap_deepens_a_socket() {
    let deep = |glue_mm| {
        let joints = Joints {
            glue_mm,
            ..of_kind(JointKind::Pins)
        };
        halves(&joints).2[1]
    };
    near(
        deep(1.2) - deep(0.2),
        PI * 2.1 * 2.1,
        0.03,
        "a millimetre more of a 2.1 mm hole",
    );
}

#[test]
fn a_dovetail_slides_along_its_rail_and_holds_across_it() {
    let (below, above, [rail, groove], fit) = halves(&of_kind(JointKind::Dovetail));
    assert_eq!((fit.asked, fit.placed), (1, 1));
    let top = 4.0 + 2.0 * 3.0 * 15f32.to_radians().tan();
    near(
        rail,
        f32::midpoint(4.0, top) * 3.0 * 40.0,
        0.01,
        "a trapezoid along the block",
    );
    assert!(groove > rail, "its groove is wider");
    let moved = |by: Vec3| transform_mesh(&above, Transform::from_translation(by));
    let along = shared(&below, &moved(Vec3::X * 15.0));
    assert!(along.abs() < 0.01, "it slides along the block: {along}");
    let up = shared(&below, &moved(Vec3::Z * 1.0));
    assert!(up > 1.0, "its flanks keep it from lifting off: {up}");
    let bounds = below.aabb().expect("a half has bounds");
    near(
        bounds.maxs.x - bounds.mins.x,
        40.0,
        1e-4,
        "its ends are flush",
    );
}

#[test]
fn a_dovetail_turned_square_runs_the_short_way() {
    let mut joints = of_kind(JointKind::Dovetail);
    joints.dovetail.direction_deg = 90.0;
    let (_, _, [rail, _], _) = halves(&joints);
    let top = 4.0 + 2.0 * 3.0 * 15f32.to_radians().tan();
    near(
        rail,
        f32::midpoint(4.0, top) * 3.0 * 20.0,
        0.01,
        "across the block",
    );
}

#[test]
fn a_dovetail_runs_over_every_piece_in_line_and_takes_another_beside() {
    let leg = |x, y| cuboid(Vec3::new(x, y, 0.0), Vec3::new(x + 20.0, y + 16.0, 20.0));
    let mut legs = leg(0.0, 0.0);
    legs.append(&leg(24.0, 0.0));
    legs.append(&leg(0.0, 30.0));
    let plane = Plane::at(Vec3::Z, 10.0).expect("+Z is a direction");
    let joints = of_kind(JointKind::Dovetail);
    let cut = cut_and_join(&legs, None, plane, Some(&joints)).expect("it cuts");
    assert_eq!((cut.unjoined, cut.joined.fit.placed), (None, 3));
    let gained = volume(&cut.joined.below, "the lower halves") - 3.0 * 20.0 * 16.0 * 10.0;
    let top = 4.0 + 2.0 * 3.0 * 15f32.to_radians().tan();
    near(
        gained,
        f32::midpoint(4.0, top) * 3.0 * 60.0,
        0.02,
        "20 mm of rail a leg",
    );
}

#[test]
fn a_dovetail_too_deep_is_built_shallower_and_says_so() {
    let mut joints = of_kind(JointKind::Dovetail);
    joints.dovetail.depth_mm = 9.5;
    let (_, _, _, fit) = halves(&joints);
    let Some(Change::Smaller { built_mm, .. }) = fit.changes.first() else {
        panic!("9.5 mm and its floor do not fit in 10 mm: {fit:?}");
    };
    near(*built_mm, 9.5 * 0.75, 1e-3, "three quarters of it do");
}

#[test]
fn a_dovetail_in_a_hollow_shell_stands_in_a_block_of_its_own() {
    let (solid, plane) = block();
    let mut shell = solid.clone();
    let mut cavity = cuboid(Vec3::splat(2.0), Vec3::new(38.0, 18.0, 18.0));
    cavity.faces.iter_mut().for_each(|face| face.swap(1, 2));
    shell.append(&cavity);
    let joints = of_kind(JointKind::Dovetail);
    let cut = cut_and_join(&shell, Some(&solid), plane, Some(&joints)).expect("it cuts");
    assert_eq!(cut.unjoined, None);
    assert_eq!(cut.joined.fit.placed, 1);
    let plain = signed_volume(&shell) / 2.0;
    let gained = volume(&cut.joined.below, "the lower half") - plain;
    assert!(gained > 600.0, "the rail and its block, gained {gained}");
    let both = shared(&cut.joined.below, &cut.joined.above);
    assert!(both.abs() < 0.01, "the halves meet by {both}");
}

#[test]
fn a_dovetail_on_a_curved_seam_is_refused_by_name() {
    let bar = cylinder(Vec3::ZERO, Vec3::new(0.0, 0.0, 40.0), 8.0, 64);
    let round: Vec<Vec3> = turns(48)
        .map(|at| (at * 8.0).extend(20.0 + at.x * at.y))
        .collect();
    let cut = severed(&bar, &round).expect("the loop cuts");
    let sides = (cut.rest, cut.part);
    let seam = (Some(cut.toward_part), &cut.seam);
    let joined = join_along(&bar, sides, seam, Some(&of_kind(JointKind::Dovetail)));
    assert_eq!(joined.unjoined, Some(JointError::NotFlat));
}

#[test]
fn every_other_kind_goes_into_a_waved_seam_either_way_round() {
    let bar = cylinder(Vec3::ZERO, Vec3::new(0.0, 0.0, 60.0), 8.0, 64);
    let round: Vec<Vec3> = turns(48)
        .map(|at| (at * 8.0).extend(30.0 + 0.6 * at.x * at.y))
        .collect();
    let cut = severed(&bar, &round).expect("the loop cuts");
    for kind in JointKind::ALL {
        if kind == JointKind::Dovetail {
            continue;
        }
        for flipped in [false, true] {
            let joints = Joints {
                flipped,
                ..of_kind(kind)
            };
            let sides = (cut.rest.clone(), cut.part.clone());
            let seam = (Some(cut.toward_part), &cut.seam);
            let done = join_along(&bar, sides, seam, Some(&joints));
            assert_eq!(done.unjoined, None, "{kind:?}");
            assert!(
                done.joined.fit.placed > 0,
                "{kind:?}: {:?}",
                done.joined.fit
            );
            volume(&done.joined.below, "the rest");
            volume(&done.joined.above, "the part");
            let both = shared(&done.joined.below, &done.joined.above);
            assert!(both.abs() < 0.05, "{kind:?} {flipped}: they meet by {both}");
        }
    }
}

#[test]
fn a_ball_is_held_and_leans_over_as_far_as_asked() {
    let (mesh, plane) = (
        cylinder(Vec3::ZERO, Vec3::new(0.0, 0.0, 40.0), 8.0, 64),
        Plane::at(Vec3::Z, 20.0).expect("+Z is a direction"),
    );
    let joints = of_kind(JointKind::Ball);
    let cut = cut_and_join(&mesh, None, plane, Some(&joints)).expect("it cuts");
    let (below, above) = (cut.joined.below, cut.joined.above);
    let top = below.aabb().expect("a half has bounds").maxs.z;
    // 70 % of the 6 mm ball is over its lip, which 15° of swing lifts off the cut.
    let lip = (9.0f32 - 1.44).sqrt();
    let middle = 1.2 + lip * 15f32.to_radians().tan();
    near(top, 20.0 + middle + 3.0, 1e-3, "the top of the ball");
    let pivot = Vec3::new(0.0, 0.0, 20.0 + middle);
    for turn in [0.0f32, 1.0, 2.5] {
        let axis = Vec3::new(turn.cos(), turn.sin(), 0.0);
        let mut leant = above.clone();
        let quat = core_geometry::Quat::from_axis_angle(axis, 14.5f32.to_radians());
        for vertex in &mut leant.vertices {
            *vertex = pivot + quat * (*vertex - pivot);
        }
        let met = shared(&below, &leant);
        assert!(met.abs() < 0.05, "leant over it meets the other by {met}");
    }
    let lifted = transform_mesh(&above, Transform::from_translation(Vec3::Z * 0.7));
    assert!(shared(&below, &lifted) > 0.05, "its lip holds the ball");
}

#[test]
fn balls_on_two_pieces_of_one_face_are_both_built() {
    let mut legs = cuboid(Vec3::ZERO, Vec3::new(20.0, 20.0, 30.0));
    legs.append(&cuboid(
        Vec3::new(24.0, 0.0, 0.0),
        Vec3::new(44.0, 20.0, 30.0),
    ));
    let plane = Plane::at(Vec3::Z, 15.0).expect("+Z is a direction");
    let joints = of_kind(JointKind::Ball);
    let cut = cut_and_join(&legs, None, plane, Some(&joints)).expect("it cuts");
    assert_eq!((cut.unjoined, cut.joined.fit.placed), (None, 2));
    volume(&cut.joined.above, "the upper halves");
}

fn by_hand(at: &[Vec3]) -> Fit {
    let (mesh, plane) = block();
    let joints = Joints {
        at: at.to_vec(),
        ..of_kind(JointKind::Pins)
    };
    let on = joinable(mesh, None, plane).expect("the plane crosses it");
    let (fit, shown) = on.fit(&joints).expect("it can be built");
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
    let (fit, _) = on.fit(&joints).expect("it can be built");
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
    let (spread, _) = on.fit(&joints).expect("it can be built");
    let joints = Joints {
        at: spread.spots.iter().map(|spot| spot.at_mm).collect(),
        ..joints
    };
    let (again, _) = on.fit(&joints).expect("it can be built");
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
    let bare = PI * 6.3;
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
    let error = |joints: &Joints| on.fit(joints).expect_err("it cannot be built");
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
                glue_mm: -0.1,
                ..of_kind(JointKind::Pins)
            },
            "glue gap",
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
