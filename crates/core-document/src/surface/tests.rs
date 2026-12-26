use core_geometry::cuboid;

use super::*;

const CUBE: ObjectId = ObjectId(0);

/// A cube of 40 mm from the origin, standing 100 mm along X.
fn asked(near: Vec3) -> Result<Vec3, ApplyError> {
    let transform = Transform {
        translation: Vec3::new(100.0, 0.0, 0.0),
        ..Transform::default()
    };
    let into_model = (transform.inverse_matrix()).expect("a move can be undone");
    let bvh = Bvh::build(&cuboid(Vec3::ZERO, Vec3::splat(40.0)));
    nearest_on(&bvh, (transform, into_model), near, CUBE).map(|closest| closest.point)
}

#[test]
fn a_point_over_a_face_or_deep_inside_names_the_nearest_surface() {
    let over = asked(Vec3::new(120.0, 20.0, 60.0)).expect("20 mm over the top");
    assert!(over.distance(Vec3::new(20.0, 20.0, 40.0)) < 1e-3, "{over}");
    assert!(
        asked(Vec3::new(120.0, 20.0, 20.0)).is_ok(),
        "the middle, 20 mm from each face"
    );
}

#[test]
fn a_point_far_outside_the_model_is_off_it() {
    let far = Vec3::new(120.0, 20.0, 90.0);
    let refused = asked(far);
    let Err(ApplyError::OffModel { at_mm, off_mm, .. }) = refused else {
        panic!("50 mm over the top: {refused:?}");
    };
    assert_eq!(at_mm, far);
    assert!((off_mm - 50.0).abs() < 1e-3, "50 mm off, said {off_mm}");
}

#[test]
fn a_place_whose_reach_meets_the_model_is_near_it() {
    let bvh = Bvh::build(&cuboid(Vec3::ZERO, Vec3::splat(40.0)));
    let here = (Transform::default(), Mat4::IDENTITY);
    let over = Vec3::new(20.0, 20.0, 90.0);
    assert_eq!(all_near(&bvh, here, [(over, 60.0)], CUBE), Ok(()));
    assert!(
        all_near(&bvh, here, [(over, 40.0)], CUBE).is_err(),
        "50 mm off"
    );
}
