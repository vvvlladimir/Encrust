use core_geometry::{Plane, Scalar, Vec3, signed_volume, transform_mesh};
use core_volume::Cancel;

use crate::Document;
use crate::fixtures::{SIDE_MM, cube};
use crate::{ApplyError, apply};
use core_edit::Edit;
use core_edit::{Joints, Keep, ObjectId};

/// What f32 sums over a cube's cut faces drift by, mm³.
const VOLUME_MM3: Scalar = 1e-2;
const CUBE: ObjectId = ObjectId(1);

/// A cut of the cube across the plane square to `normal`, `at_mm` along it from the origin.
fn cut_across(normal: Vec3, at_mm: Scalar) -> Edit {
    Edit::Cut {
        object: CUBE,
        normal,
        at_mm,
        keep: Keep::Both,
        joints: Joints::default(),
        lay_flat: false,
    }
}

/// The volume of each object `edit` leaves, in the order it added them.
fn volumes_after(edit: &Edit) -> Vec<Scalar> {
    let mut document = Document::from_project(cube());
    let applied = apply(&mut document, edit, Cancel::never()).expect("the plane crosses the cube");
    applied
        .added
        .iter()
        .map(|(id, _)| {
            let (state, meshes) = document.object(*id).expect("an added object is there");
            signed_volume(&transform_mesh(&meshes.source, state.transform))
        })
        .collect()
}

#[test]
fn a_cube_cut_aslant_through_a_corner_leaves_an_eighth_and_the_rest() {
    let half = SIDE_MM / 2.0;
    let points = [
        Vec3::new(half, 0.0, 0.0),
        Vec3::new(0.0, 0.0, half),
        Vec3::new(half, SIDE_MM, 0.0),
    ];
    let plane = Plane::through(points).expect("three points off one line");

    let volumes = volumes_after(&cut_across(plane.normal, plane.offset_mm()));

    let whole = SIDE_MM.powi(3);
    let expected = [whole / 8.0, whole * 7.0 / 8.0];
    assert_eq!(volumes.len(), 2, "two halves, got {volumes:?}");
    for (volume, expected) in volumes.iter().zip(expected) {
        assert!(
            (volume - expected).abs() < VOLUME_MM3,
            "the halves hold {expected:?} mm³, got {volumes:?}"
        );
    }
}

#[test]
fn a_cut_square_to_no_direction_is_refused_as_such() {
    let mut document = Document::from_project(cube());
    let edit = cut_across(Vec3::ZERO, 1.0);

    let error = apply(&mut document, &edit, Cancel::never()).expect_err("no plane to cut by");

    assert_eq!(error, ApplyError::NoDirection(CUBE));
}
