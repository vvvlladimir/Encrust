use super::{Meets, has_air};
use crate::clear::Beam;
use crate::fixtures::{box_mesh, shelf_beside_a_wall};
use crate::placed::Placed;
use core_geometry::{Bvh, Mesh, Scalar, Transform, Vec3, ball};

/// A body of radius 0.5 hanging 4 mm straight down from `top`.
fn hanging(top: Vec3) -> Beam {
    Beam {
        from: top,
        to: top - Vec3::Z * 4.0,
        from_radius_mm: 0.5,
        to_radius_mm: 0.5,
    }
}

fn keeps(model: &Mesh, transform: Transform, body: &Beam, air_mm: Scalar) -> bool {
    let bvh = Bvh::build(model);
    let placed = Placed::new(model, &bvh, transform);
    let meets = Meets {
        at: body.from,
        normal: -Vec3::Z,
    };
    has_air(&placed, body, &[meets], air_mm)
}

#[test]
fn the_air_beside_a_wall_is_the_gap_to_it() {
    // An axis 1.5 mm off the wall leaves a body of radius 0.5 a gap of 1 mm.
    let body = hanging(Vec3::new(3.5, 2.5, 13.0));
    let model = shelf_beside_a_wall();
    assert!(keeps(&model, Transform::default(), &body, 0.98));
    assert!(!keeps(&model, Transform::default(), &body, 1.02));
}

#[test]
fn a_mirrored_model_leaves_the_same_air() {
    let mirrored = Transform {
        scale: Vec3::new(-1.0, 1.0, 1.0),
        ..Transform::default()
    };
    let body = hanging(Vec3::new(-3.5, 2.5, 13.0));
    let model = shelf_beside_a_wall();
    assert!(keeps(&model, mirrored, &body, 0.98));
    assert!(!keeps(&model, mirrored, &body, 1.02));
}

#[test]
fn the_side_of_a_slab_its_tip_is_near_takes_no_air() {
    // 0.2 mm in from the slab's own edge: its side stands over the body, not beside it.
    let model = box_mesh(Vec3::new(0.0, -5.0, 10.0), Vec3::new(10.0, 5.0, 12.0));
    let body = hanging(Vec3::new(0.2, 0.0, 10.0));
    assert!(keeps(&model, Transform::default(), &body, 3.0));
}

#[test]
fn a_ball_curving_away_from_its_tip_takes_no_air() {
    let body = hanging(Vec3::new(0.0, 0.0, 10.0));
    let bead = ball(Vec3::new(0.0, 0.0, 11.0), 1.0, 16, 32);
    assert!(keeps(&bead, Transform::default(), &body, 3.0));
}

#[test]
fn what_lies_under_the_end_of_a_body_is_not_beside_it() {
    // The body ends at z = 6, half a millimetre over a floor.
    let mut model = box_mesh(Vec3::new(-5.0, -5.0, 10.0), Vec3::new(5.0, 5.0, 12.0));
    model.append(&box_mesh(
        Vec3::new(-5.0, -5.0, 0.0),
        Vec3::new(5.0, 5.0, 5.5),
    ));
    let body = hanging(Vec3::new(0.0, 0.0, 10.0));
    assert!(keeps(&model, Transform::default(), &body, 2.0));
}
