use core_edit::Edit;
use core_geometry::{Scalar, Vec3, cuboid, signed_volume, transform_mesh};

use super::*;
use crate::apply::apply;
use crate::fixtures::{
    SIDE_MM, cavity_faces_outside, cavity_mm3_of, cube, cubes_with_plug, hollowing, sheet_of,
};
use crate::hollow::CavityThrough;

/// What f32 sums over a cube's faces drift by, mm³.
const VOLUME_MM3: Scalar = 1e-2;
const FIRST: ObjectId = ObjectId(1);
const SECOND: ObjectId = ObjectId(2);

/// Two cubes of [`SIDE_MM`], the second `gap_mm` along x of the first's far face; a negative
/// gap overlaps them.
fn two_cubes(gap_mm: Scalar) -> Document {
    let mut project = cube();
    let meshes = project.models[0].clone();
    let mut second = project.manifest.objects[0].clone();
    second.id = SECOND;
    second.transform.translation = Vec3::new(SIDE_MM + gap_mm, 0.0, 0.0);
    project.manifest.objects[0].id = FIRST;
    project.manifest.objects.push(second);
    project.models.push(meshes);
    Document::from_project(project)
}

fn combine_edit(op: Op, objects: Vec<ObjectId>) -> Edit {
    Edit::Combine {
        objects,
        op,
        toward: None,
    }
}

fn combined_volume(op: Op) -> Scalar {
    let mut document = two_cubes(-5.0);
    let edit = combine_edit(op, vec![FIRST, SECOND]);

    let applied = apply(&mut document, &edit, Cancel::never()).expect("the cubes overlap");

    assert_eq!(applied.removed, [FIRST, SECOND]);
    let [(id, Role::Combined)] = applied.added[..] else {
        panic!("one combined object, got {:?}", applied.added);
    };
    assert!(document.object(FIRST).is_none() && document.object(SECOND).is_none());
    let (state, meshes) = document.object(id).expect("the result is on the plate");
    signed_volume(&transform_mesh(&meshes.source, state.transform))
}

#[test]
fn cubes_overlapping_by_half_make_a_union_of_one_and_a_half_cubes() {
    let volume = combined_volume(Op::Union);
    assert!(
        (volume - 1500.0).abs() < VOLUME_MM3,
        "expected 1500, got {volume}"
    );
}

#[test]
fn cubes_overlapping_by_half_leave_half_a_cube_less_the_second() {
    let volume = combined_volume(Op::Difference);
    assert!(
        (volume - 500.0).abs() < VOLUME_MM3,
        "expected 500, got {volume}"
    );
}

#[test]
fn cubes_overlapping_by_half_intersect_in_half_a_cube() {
    let volume = combined_volume(Op::Intersection);
    assert!(
        (volume - 500.0).abs() < VOLUME_MM3,
        "expected 500, got {volume}"
    );
}

#[test]
fn cubes_apart_intersect_in_nothing_and_stay() {
    let mut document = two_cubes(5.0);
    let edit = combine_edit(Op::Intersection, vec![FIRST, SECOND]);

    let error = apply(&mut document, &edit, Cancel::never()).expect_err("they share nothing");

    assert_eq!(error, ApplyError::NothingLeft);
    assert!(document.object(FIRST).is_some() && document.object(SECOND).is_some());
}

#[test]
fn one_object_is_too_few_to_combine() {
    let mut document = two_cubes(5.0);
    for objects in [vec![FIRST], vec![FIRST, FIRST], Vec::new()] {
        let edit = combine_edit(Op::Union, objects);
        let error = apply(&mut document, &edit, Cancel::never()).expect_err("too few");
        assert_eq!(error, ApplyError::TooFew);
    }
}

#[test]
fn an_object_not_on_the_plate_is_named() {
    let mut document = two_cubes(5.0);
    let edit = combine_edit(Op::Union, vec![FIRST, ObjectId(9)]);

    let error = apply(&mut document, &edit, Cancel::never()).expect_err("no object 9");

    assert_eq!(error, ApplyError::NoObject(ObjectId(9)));
}

#[test]
fn a_stopped_run_is_cancelled_and_leaves_the_plate() {
    let mut document = two_cubes(-5.0);
    let stopped = || true;
    let edit = combine_edit(Op::Union, vec![FIRST, SECOND]);

    let error = apply(&mut document, &edit, Cancel::when(&stopped)).expect_err("stopped");

    assert_eq!(error, ApplyError::Cancelled);
    assert!(document.object(FIRST).is_some() && document.object(SECOND).is_some());
}

#[test]
fn a_sheet_is_not_a_solid_for_the_exact_cut() {
    let error = combined(
        &[
            sheet_of(SIDE_MM),
            cuboid(Vec3::splat(5.0), Vec3::splat(20.0)),
        ],
        Boolean::Union,
        Some(Vec3::Z),
        Cancel::never(),
        FIRST,
    )
    .expect_err("the first is a sheet");

    assert_eq!(error, ApplyError::NotSolid(FIRST));
}

#[test]
fn the_plugs_of_every_object_combined_go_with_it_and_are_listed() {
    const PLUG: ObjectId = ObjectId(3);
    for objects in [vec![SECOND, FIRST], vec![FIRST, SECOND]] {
        let mut document = Document::from_project(cubes_with_plug());
        let edit = combine_edit(Op::Union, objects.clone());

        let applied = apply(&mut document, &edit, Cancel::never()).expect("the cubes overlap");

        assert!(
            applied.removed.contains(&PLUG),
            "combining {objects:?} lists the plug of the second cube: {:?}",
            applied.removed
        );
        assert!(document.object(PLUG).is_none(), "combining {objects:?}");
    }
}

/// [`two_cubes`] overlapping by half, each hollowed to a 2 mm wall where `hollow` says, the
/// first's floor open where `open_floor`; with the first's cavity, mm³, where it is hollow.
fn two_hollowed(hollow: [bool; 2], open_floor: bool) -> (Document, Scalar) {
    let mut document = two_cubes(-5.0);
    for (id, hollow) in [FIRST, SECOND].into_iter().zip(hollow) {
        if hollow {
            let edit = hollowing(id, core_volume::HollowMode::Internal, open_floor);
            apply(&mut document, &edit, Cancel::never())
                .expect("a 10 mm cube has room for a 2 mm wall");
        }
    }
    let cavity_mm3 = cavity_mm3_of(&document, FIRST).unwrap_or(0.0);
    (document, cavity_mm3)
}

/// `op` over [`two_hollowed`]'s cubes: what became of the cavity, the result's id, and the
/// cavity it was left, mm³.
fn combined_hollowed(
    document: &mut Document,
    op: Op,
) -> (Option<CavityThrough>, ObjectId, Option<Scalar>) {
    let edit = combine_edit(op, vec![FIRST, SECOND]);
    let applied = apply(document, &edit, Cancel::never()).expect("the cubes overlap");
    let Report::Combined { cavity, .. } = applied.report else {
        panic!("a combination reports one, got {:?}", applied.report);
    };
    let [(id, Role::Combined)] = applied.added[..] else {
        panic!("one combined object, got {:?}", applied.added);
    };
    (cavity, id, cavity_mm3_of(document, id))
}

#[test]
fn a_solid_joined_to_a_hollow_model_keeps_the_half_of_its_cavity_it_leaves() {
    let (mut document, was_mm3) = two_hollowed([true, false], false);

    let (cavity, id, left_mm3) = combined_hollowed(&mut document, Op::Union);

    assert_eq!(cavity, Some(CavityThrough::Kept));
    let left_mm3 = left_mm3.expect("the result is hollow");
    // The second cube fills the cavity from x 5 mm on: half of it, the cavity being symmetric.
    assert!(
        (left_mm3 - was_mm3 / 2.0).abs() < 0.05 * was_mm3,
        "half of {was_mm3} mm³ is left, got {left_mm3}"
    );
    let (state, _) = document.object(id).expect("the result");
    assert!(
        state.own_hollow.is_some(),
        "the first cube's numbers come along"
    );
}

#[test]
fn two_hollow_models_joined_keep_both_cavities() {
    let (mut document, was_mm3) = two_hollowed([true, true], false);

    let (cavity, _, left_mm3) = combined_hollowed(&mut document, Op::Union);

    assert_eq!(cavity, Some(CavityThrough::Kept));
    let left_mm3 = left_mm3.expect("the result is hollow");
    // Of two 6 mm cavities 5 mm apart, 7 mm of 6 stay empty: the second's wall stands in the first's.
    let expected_mm3 = was_mm3 * 7.0 / 6.0;
    assert!(
        (left_mm3 - expected_mm3).abs() < 0.05 * expected_mm3,
        "{expected_mm3} mm³ is left, got {left_mm3}"
    );
}

#[test]
fn a_solid_taken_out_of_a_hollow_model_opens_its_cavity_with_no_skin() {
    let (mut document, _) = two_hollowed([true, false], false);

    let (cavity, id, left_mm3) = combined_hollowed(&mut document, Op::Difference);

    assert_eq!(cavity, Some(CavityThrough::Kept));
    assert!(left_mm3.is_some_and(|left| left > 0.0), "the cup is hollow");
    assert_eq!(
        cavity_faces_outside(&document, id),
        0,
        "nothing across the cut"
    );
}

#[test]
fn a_hollow_model_taken_out_of_a_solid_cuts_by_its_outside() {
    let (mut document, _) = two_hollowed([false, true], false);

    let (cavity, _, left_mm3) = combined_hollowed(&mut document, Op::Difference);

    assert_eq!((cavity, left_mm3), (None, None));
}

#[test]
fn a_hollow_open_through_its_floor_is_hollowed_again() {
    let (mut document, _) = two_hollowed([true, false], true);

    let (cavity, _, left_mm3) = combined_hollowed(&mut document, Op::Union);

    assert_eq!(cavity, Some(CavityThrough::CutAgain));
    assert!(
        left_mm3.is_some_and(|left| left > 0.0),
        "the union is hollow"
    );
}

#[test]
fn two_solid_models_joined_keep_the_first_ones_own_hollow_numbers() {
    let (mut document, _) = two_hollowed([false, false], false);
    let Edit::Hollow { settings, .. } = hollowing(FIRST, core_volume::HollowMode::Internal, false)
    else {
        unreachable!("hollowing is a hollow edit");
    };
    document.set_own_hollow(FIRST, Some(settings.clone()));

    let (cavity, id, _) = combined_hollowed(&mut document, Op::Union);

    assert_eq!(cavity, None, "neither was hollow");
    let (state, _) = document.object(id).expect("the result");
    assert_eq!(
        state.own_hollow,
        Some(settings),
        "the first cube's numbers come along"
    );
}
