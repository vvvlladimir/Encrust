use std::sync::Arc;

use core_edit::{Edit, ObjectId, Room};
use core_engine::project::ObjectSupportState;
use core_geometry::{Aabb, BoundingVolume, Mesh, Transform, Vec3, transform_mesh};
use core_volume::Cancel;

use super::*;
use crate::apply::{Applied, Report, apply};
use crate::fixtures::{cube, heap};

/// What a clearance of 2 mm may be short of, mm.
const GAP_TOL_MM: Scalar = 1e-3;

fn arrange_on(document: &mut Document, plate_mm: Scalar) -> Applied {
    let edit = Edit::Arrange {
        room: Room {
            clearance_mm: 2.0,
            ..Room::of([0.0, 0.0], [plate_mm, plate_mm])
        },
    };
    apply(document, &edit, Cancel::never()).expect("a plate of cubes arranges")
}

fn bounds_of(document: &Document, id: u64) -> Aabb {
    let (state, meshes) = document.object(ObjectId(id)).expect("it is on the plate");
    transform_mesh(&meshes.source, state.transform)
        .aabb()
        .expect("a cube has faces")
}

fn apart_mm(a: &Aabb, b: &Aabb) -> Scalar {
    let x = (a.mins.x - b.maxs.x).max(b.mins.x - a.maxs.x);
    let y = (a.mins.y - b.maxs.y).max(b.mins.y - a.maxs.y);
    x.max(y)
}

#[test]
fn four_stacked_cubes_are_spread_clear_of_each_other_inside_the_plate() {
    let mut document = heap(4, 10.0);

    let applied = arrange_on(&mut document, 100.0);

    assert_eq!(
        applied.report,
        Report::Arranged {
            placed: 4,
            left_out: Vec::new()
        }
    );
    let all: Vec<Aabb> = (1..=4).map(|id| bounds_of(&document, id)).collect();
    for (at, one) in all.iter().enumerate() {
        assert!(
            one.mins.truncate().min_element() >= 0.0 && one.maxs.truncate().max_element() <= 100.0,
            "cube {at} stays on the 100 mm plate: {one:?}"
        );
        for other in &all[at + 1..] {
            let gap = apart_mm(one, other);
            assert!(gap >= 2.0 - GAP_TOL_MM, "cubes keep 2 mm apart, got {gap}");
        }
    }
}

#[test]
fn five_cubes_too_big_to_share_the_plate_leave_some_out_by_id() {
    let mut document = heap(5, 50.0);

    let applied = arrange_on(&mut document, 100.0);

    let Report::Arranged { placed, left_out } = applied.report else {
        panic!("an arrange reports what it placed");
    };
    assert!(!left_out.is_empty(), "five 50 mm cubes do not fit 100 mm");
    assert_eq!(placed + left_out.len(), 5);
    assert!(left_out.iter().all(|id| (1..=5).contains(&id.0)));
}

#[test]
fn a_hidden_object_is_left_where_it_stands() {
    let mut project = cube();
    project.manifest.objects[0].visible = false;
    let mut document = Document::from_project(project);

    let applied = arrange_on(&mut document, 100.0);

    assert_eq!(
        applied.report,
        Report::Arranged {
            placed: 0,
            left_out: Vec::new()
        }
    );
}

#[test]
fn an_object_with_no_surface_is_refused_by_id() {
    let mut project = cube();
    project.models[0].source = Arc::new(Mesh::default());
    project.manifest.objects[0].supports = ObjectSupportState::default();
    let mut document = Document::from_project(project);

    let edit = Edit::Arrange {
        room: Room {
            clearance_mm: 2.0,
            ..Room::of([0.0, 0.0], [100.0, 100.0])
        },
    };
    let error = apply(&mut document, &edit, Cancel::never()).expect_err("nothing to pack");

    assert!(
        matches!(error, ApplyError::NoFootprint(ObjectId(1))),
        "{error:?}"
    );
}

#[test]
fn a_cube_longer_than_the_plate_across_is_turned_onto_it() {
    let mut project = cube();
    project.models[0].source = Arc::new(core_geometry::cuboid(
        Vec3::ZERO,
        Vec3::new(120.0, 20.0, 10.0),
    ));
    let mut document = Document::from_project(project);

    let edit = Edit::Arrange {
        room: Room {
            clearance_mm: 2.0,
            ..Room::of([0.0, 0.0], [100.0, 140.0])
        },
    };
    apply(&mut document, &edit, Cancel::never()).expect("it can be turned to fit");

    let bounds = bounds_of(&document, 1);
    assert!(
        bounds.maxs.x - bounds.mins.x <= 100.0,
        "a 120 mm bar across a 100 mm plate is turned, got {bounds:?}"
    );
}

#[test]
fn lifted_cubes_keep_clear_of_each_other_and_of_the_others_supports() {
    lifted_cubes_keep_clear(false);
}

#[test]
fn lifted_cubes_on_frozen_trees_keep_clear_of_the_others_supports() {
    lifted_cubes_keep_clear(true);
}

/// Arranges two supported cubes, their trees `frozen` as a merge leaves them, and checks the gaps.
fn lifted_cubes_keep_clear(frozen: bool) {
    let mut document = heap(2, 10.0);
    for id in 1..=2 {
        let lifted = document
            .object(ObjectId(id))
            .expect("on the plate")
            .0
            .transform;
        document.set_transform(ObjectId(id), crate::moved(lifted, Vec3::new(0.0, 0.0, 5.0)));
        let supports = Edit::Supports {
            object: ObjectId(id),
            profile: Some("medium".into()),
            at_mm: Vec::new(),
            only_at: false,
            cavity: false,
            shown_at: Vec::new(),
            clean_surface: false,
            anew: false,
        };
        apply(&mut document, &supports, Cancel::never()).expect("a lifted cube is supported");
    }
    if frozen {
        let mut project = document.into_project();
        for object in &mut project.manifest.objects {
            let held = &mut object.supports;
            held.frozen = std::mem::take(&mut held.grown);
            held.points.clear();
        }
        document = Document::from_project(project);
    }

    arrange_on(&mut document, 100.0);

    // Supports may overlap supports (ADR 0488); a cube keeps clear of the other cube and of
    // everything under it.
    let (cubes, standing): (Vec<Aabb>, Vec<Aabb>) = (1..=2)
        .map(|id| {
            let cube = bounds_of(&document, id);
            let stood = crate::supports::standing_meshes(&document, ObjectId(id));
            assert!(!stood.is_empty(), "cube {id} stands on supports");
            let all = (stood.iter())
                .filter_map(|mesh| core_geometry::placed_aabb(mesh, Transform::default()))
                .fold(cube, |all, one| all.merged(&one));
            (cube, all)
        })
        .unzip();
    for (cube, other) in [(0, 1), (1, 0)] {
        let gap = apart_mm(&cubes[cube], &standing[other]);
        assert!(
            gap >= 2.0 - GAP_TOL_MM,
            "cube {cube} keeps 2 mm off the other and its supports within 1e-3, got {gap}"
        );
    }
}

#[test]
fn cubes_stay_inside_an_area_that_starts_off_the_corner() {
    let mut document = heap(2, 10.0);
    let edit = Edit::Arrange {
        room: Room {
            clearance_mm: 2.0,
            ..Room::of([60.0, 20.0], [30.0, 50.0])
        },
    };
    apply(&mut document, &edit, Cancel::never()).expect("a plate of cubes arranges");

    for id in 1..=2 {
        let b = bounds_of(&document, id);
        assert!(
            b.mins.x >= 60.0 - GAP_TOL_MM && b.maxs.x <= 90.0 + GAP_TOL_MM,
            "x within 60..90, got {b:?}"
        );
        assert!(
            b.mins.y >= 20.0 - GAP_TOL_MM && b.maxs.y <= 70.0 + GAP_TOL_MM,
            "y within 20..70, got {b:?}"
        );
    }
}
