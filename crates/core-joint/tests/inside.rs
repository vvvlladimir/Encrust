//! Joints in bodies whose sides lean in over the cut. What has to hold is that nothing of a joint
//! comes out of the model, but for the one end a dovetail slides in by.
#![expect(
    clippy::expect_used,
    reason = "a broken fixture must fail the run loudly"
)]

use core_geometry::{
    Aabb, Bvh, Mesh, Plane, Ray, Scalar, Vec2, Vec3, cuboid, diagnose, revolve, turns,
};
use core_joint::{
    Ball, Dovetail, Frustum, JointKind, Joints, Key, Magnets, Nearby, Pegs, cut_and_join, joinable,
};

const CUT_MM: Scalar = 10.0;

fn plane() -> Plane {
    Plane::at(Vec3::Z, CUT_MM).expect("+Z is a direction")
}

/// 12 mm round up to the cut, and a cone over it that leans in by `lean` for each millimetre.
fn leaning(lean: Scalar) -> Mesh {
    let circle: Vec<Vec2> = turns(64).collect();
    let rings = [
        (0.0, 12.0),
        (CUT_MM, 12.0),
        (CUT_MM + 10.0 / lean.max(0.5), 2.0),
    ];
    revolve(Vec3::ZERO, Vec3::Z, &rings, &circle)
}

/// A roof 40 mm long along x, 24 mm across at the cut and leaning in from there by `lean`.
fn roof(lean: Scalar) -> Mesh {
    let mut mesh = cuboid(Vec3::ZERO, Vec3::new(40.0, 24.0, 18.0));
    for vertex in &mut mesh.vertices {
        let over = vertex.z - CUT_MM;
        vertex.y = 12.0 + (vertex.y - 12.0).signum() * (12.0 - over * lean).max(1.0);
    }
    mesh
}

fn of_kind(kind: JointKind) -> Joints {
    let pegs = Pegs {
        per_piece: 2,
        auto_size: false,
        keyed: false,
        ..Pegs::default()
    };
    Joints {
        kind: Some(kind),
        pegs,
        frustum: Frustum {
            pegs,
            ..Frustum::default()
        },
        magnets: Magnets {
            per_piece: 4,
            ..Magnets::default()
        },
        // A ball that leans over has its face cut away out to the edge, as it is meant to.
        ball: Ball {
            swing_deg: 0.0,
            ..Ball::default()
        },
        ..Joints::default()
    }
}

fn upper(mesh: &Mesh, joints: &Joints) -> Mesh {
    let cut = cut_and_join(mesh, None, plane(), Some(joints)).expect("the plane crosses it");
    let kind = joints.kind;
    assert_eq!(cut.unjoined, None, "{kind:?}");
    assert!(cut.joined.fit.placed > 0, "{kind:?} goes in");
    let report = diagnose(&cut.joined.above);
    assert_eq!(report.boundary_edges, 0, "{kind:?}: {report:?}");
    cut.joined.above
}

/// Rays from outside `bounds` along `toward`, half a millimetre apart across its upper half.
fn rays(bounds: &Aabb, toward: Vec3) -> Vec<Ray> {
    let side = if toward.z.abs() > 0.5 {
        Vec3::X
    } else {
        Vec3::Z.cross(toward)
    };
    let up = toward.cross(side);
    let middle = bounds.center().with_z(CUT_MM) - toward * 100.0;
    (-60..60)
        .flat_map(|across| (-60..60).map(move |over| (across, over)))
        .map(|(across, over)| {
            let off = side * (across as Scalar * 0.5 + 0.13) + up * (over as Scalar * 0.5 + 0.11);
            Ray::new(middle + off, toward)
        })
        .collect()
}

/// How many of the rays along `toward` that meet `whole` over the cut first meet `joined` off
/// its surface: by distance to it, as a ray grazing the side scales an ulp's step along itself.
fn changed(whole: &Mesh, joined: &Mesh, toward: Vec3) -> usize {
    let bounds = whole.aabb().expect("it has bounds");
    let (before, after) = (Bvh::build(whole), Bvh::build(joined));
    (rays(&bounds, toward).iter())
        .filter(|ray| {
            let Some(hit) = before.raycast(ray) else {
                return false;
            };
            let over = (ray.origin + ray.direction * hit.t).z > CUT_MM + 0.02;
            let off_mm = |t: Scalar| {
                let at = ray.origin + ray.direction * t;
                (before.closest(at)).map_or(Scalar::INFINITY, |near| near.point.distance(at))
            };
            over && (after.raycast(ray)).is_none_or(|joined| off_mm(joined.t) > 0.01)
        })
        .count()
}

#[test]
fn no_joint_comes_out_of_a_side_that_leans_in() {
    for lean in [0.5, 1.0] {
        let body = leaning(lean);
        for kind in JointKind::ALL {
            if kind == JointKind::Dovetail {
                continue;
            }
            let above = upper(&body, &of_kind(kind));
            for toward in [Vec3::X, Vec3::NEG_X, Vec3::Y, Vec3::NEG_Y, Vec3::NEG_Z] {
                let out = changed(&body, &above, toward);
                assert_eq!(out, 0, "{kind:?} comes out, seen along {toward}, at {lean}");
            }
        }
    }
}

#[test]
fn every_socket_keeps_its_wall_from_a_side_that_leans_in() {
    let lean: Scalar = 0.2;
    let circle: Vec<Vec2> = turns(64).collect();
    let rings = [(0.0, 12.0), (CUT_MM, 12.0), (CUT_MM + 40.0, 4.0)];
    let body = revolve(Vec3::ZERO, Vec3::Z, &rings, &circle);
    let outside = Bvh::build(&body);
    for kind in JointKind::ALL {
        if kind == JointKind::Dovetail {
            continue;
        }
        let above = upper(&body, &of_kind(kind));
        let thinnest = (above.vertices.iter())
            .filter(|vertex| vertex.z > CUT_MM + 0.4)
            .filter_map(|vertex| outside.closest(*vertex))
            .map(|closest| closest.distance)
            // On the outside itself, as every vertex not a joint's is.
            .filter(|mm| *mm > 0.02)
            .fold(Scalar::MAX, Scalar::min);
        // 0.8 mm level, read to two 0.05 mm cells, square to a side that leans by `lean`.
        let least = 0.65 / (1.0 + lean * lean).sqrt();
        assert!(
            thinnest >= least,
            "{kind:?} keeps {least} mm of wall, got {thinnest}"
        );
    }
}

#[test]
fn a_key_too_tall_for_the_model_over_it_is_built_shorter() {
    let mesh = cuboid(Vec3::ZERO, Vec3::new(30.0, 30.0, CUT_MM + 3.0));
    let mut joints = of_kind(JointKind::Key);
    joints.key = Key {
        height_mm: 4.0,
        ..Key::default()
    };
    let on = joinable(mesh.clone(), None, plane()).expect("the plane crosses it");
    let (fit, _) = on
        .fit(&joints, &Nearby::default())
        .expect("it can be built");
    assert_eq!(fit.placed, 1);
    assert!(
        !fit.changes.is_empty(),
        "3 mm hold no 4 mm tongue and a floor"
    );
    let above = upper(&mesh, &joints);
    assert_eq!(changed(&mesh, &above, Vec3::NEG_Z), 0, "its top is whole");
}

#[test]
fn a_dovetail_is_open_at_one_end_alone() {
    for (body, direction_deg) in [(roof(0.0), 0.0), (roof(0.5), 0.0), (roof(0.5), 180.0)] {
        let mut joints = of_kind(JointKind::Dovetail);
        joints.dovetail.direction_deg = direction_deg;
        let above = upper(&body, &joints);
        for toward in [Vec3::Y, Vec3::NEG_Y, Vec3::NEG_Z] {
            assert_eq!(changed(&body, &above, toward), 0, "out along {toward}");
        }
        let open = [Vec3::X, Vec3::NEG_X].map(|toward| changed(&body, &above, toward) > 0);
        assert_ne!(open[0], open[1], "one end and not the other: {open:?}");
    }
}

#[test]
fn a_dovetail_that_would_come_out_of_both_sides_is_refused() {
    // 45° in from 12 mm: 10 mm of rail and its walls are nowhere inside 3 mm over the cut.
    let joints = Joints {
        dovetail: Dovetail {
            width_mm: 20.0,
            ..Dovetail::default()
        },
        ..of_kind(JointKind::Dovetail)
    };
    let on = joinable(roof(1.0), None, plane()).expect("the plane crosses it");
    let (fit, shown) = on
        .fit(&joints, &Nearby::default())
        .expect("it can be built");
    assert_eq!((fit.asked, fit.placed), (1, 0));
    assert!(
        !shown.refused.faces.is_empty(),
        "what does not fit is drawn"
    );
}
