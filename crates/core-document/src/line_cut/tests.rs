use core_edit::{Edit, LineShape};
use core_geometry::{CutLineError, Mesh, Scalar, Vec3, signed_volume, transform_mesh};

use super::*;
use crate::apply::apply;
use crate::fixtures::{cube, sheet};

/// What f32 sums over a cube's faces drift by, mm³.
const VOLUME_MM3: Scalar = 1e-2;
const CUBE: ObjectId = ObjectId(1);

/// A knife down the cube's top at `x`, seen from above: the part is the side past `x`.
fn knife_at(x: Scalar, keep: Keep, lay_flat: bool) -> Edit {
    Edit::CutAlong {
        object: CUBE,
        line: CutLine {
            points: vec![Vec3::new(x, -1.0, 10.0), Vec3::new(x, 11.0, 10.0)],
            shape: LineShape::Knife {
                toward: Vec3::NEG_Z,
            },
        },
        keep,
        lay_flat,
    }
}

fn placed(document: &Document, id: ObjectId) -> Mesh {
    let (state, meshes) = document.object(id).expect("an added object is there");
    transform_mesh(&meshes.source, state.transform)
}

#[test]
fn a_knife_down_a_cube_leaves_the_part_and_the_rest() {
    let mut document = Document::from_project(cube());

    let applied = apply(
        &mut document,
        &knife_at(4.0, Keep::Both, false),
        Cancel::never(),
    )
    .expect("the knife crosses the cube");

    assert_eq!(applied.removed, [CUBE]);
    let roles: Vec<Role> = applied.added.iter().map(|(_, role)| *role).collect();
    assert_eq!(
        roles,
        [Role::Part(1), Role::Part(2)],
        "the part first, then the rest"
    );
    for ((id, _), expected) in applied.added.iter().zip([600.0, 400.0]) {
        let volume = signed_volume(&placed(&document, *id));
        assert!(
            (volume - expected).abs() < VOLUME_MM3,
            "expected {expected} mm³, got {volume}"
        );
    }
}

#[test]
fn a_part_kept_alone_and_laid_flat_lies_on_its_seam() {
    let mut document = Document::from_project(cube());

    let applied = apply(
        &mut document,
        &knife_at(4.0, Keep::Above, true),
        Cancel::never(),
    )
    .expect("the knife crosses the cube");

    let [(id, Role::Kept)] = applied.added[..] else {
        panic!("one side is kept, got {:?}", applied.added);
    };
    let bounds = placed(&document, id).aabb().expect("the part has bounds");
    let height = bounds.maxs.z - bounds.mins.z;
    assert!(
        bounds.mins.z.abs() < 1e-3,
        "it stands on the plate, at {}",
        bounds.mins.z
    );
    assert!(
        (height - 6.0).abs() < 1e-3,
        "x 4 to 10 stands up 6 mm, got {height}"
    );
}

#[test]
fn a_knife_beside_the_cube_misses_it() {
    let mut document = Document::from_project(cube());

    let error = apply(
        &mut document,
        &knife_at(20.0, Keep::Both, false),
        Cancel::never(),
    )
    .expect_err("nothing is there");

    assert_eq!(error, ApplyError::LineMissed(CUBE));
    assert!(
        document.object(CUBE).is_some(),
        "the cube is left as it was"
    );
}

#[test]
fn a_line_of_one_point_cannot_cut() {
    let mut document = Document::from_project(cube());
    let edit = Edit::CutAlong {
        object: CUBE,
        line: CutLine {
            points: vec![Vec3::splat(5.0)],
            shape: LineShape::Loop { bulge: 0.0 },
        },
        keep: Keep::Both,
        lay_flat: false,
    };

    let error = apply(&mut document, &edit, Cancel::never()).expect_err("one point");

    assert!(
        matches!(
            error,
            ApplyError::BadLine {
                object: CUBE,
                why: CutLineError::TooFewPoints { .. }
            }
        ),
        "{error:?}"
    );
}

#[test]
fn a_sheet_is_no_solid_to_cut_along_a_line() {
    let mut document = Document::from_project(sheet());

    let error = apply(
        &mut document,
        &knife_at(4.0, Keep::Both, false),
        Cancel::never(),
    )
    .expect_err("a sheet encloses nothing");

    assert_eq!(error, ApplyError::NotSolid(CUBE));
}

#[test]
fn a_cut_along_a_line_that_is_stopped_is_cancelled() {
    let mut document = Document::from_project(cube());
    let stopped = || true;

    let error = apply(
        &mut document,
        &knife_at(4.0, Keep::Both, false),
        Cancel::when(&stopped),
    )
    .expect_err("the run is stopped");

    assert_eq!(error, ApplyError::Cancelled);
}
