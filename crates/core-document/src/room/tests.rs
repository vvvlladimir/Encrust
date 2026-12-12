use core_edit::{Axis, Edit, ObjectId, Room};
use core_geometry::{Aabb, Scalar, transform_mesh};
use core_volume::Cancel;

use crate::apply::{Applied, Report, apply};
use crate::document::Document;
use crate::error::ApplyError;
use crate::fixtures::heap;

/// What a placed side may be off by, mm.
const TOL_MM: Scalar = 1e-3;

/// The usable area 150 × 80 mm from the origin, models 3 mm apart.
fn room() -> Room {
    Room {
        low_mm: [0.0, 0.0],
        plate_mm: [150.0, 80.0],
        clearance_mm: 3.0,
    }
}

fn applied(document: &mut Document, edit: &Edit) -> Applied {
    apply(document, edit, Cancel::never()).expect("a plate of cubes takes a placing edit")
}

fn bounds_of(document: &Document, id: ObjectId) -> Aabb {
    let (state, meshes) = document.object(id).expect("it is on the plate");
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
fn making_room_moves_only_the_objects_named() {
    let mut document = heap(2, 10.0);
    let before = bounds_of(&document, ObjectId(1));
    let objects = vec![ObjectId(2)];

    let report = applied(
        &mut document,
        &Edit::MakeRoom {
            objects,
            among: None,
            room: room(),
        },
    )
    .report;

    assert_eq!(bounds_of(&document, ObjectId(1)), before, "the first stays");
    let gap = apart_mm(&before, &bounds_of(&document, ObjectId(2)));
    assert!(gap >= 3.0 - TOL_MM, "the second keeps 3 mm, got {gap}");
    assert!(matches!(
        report,
        Report::MadeRoom {
            moved: 1,
            packed: false,
            ..
        }
    ));
}

#[test]
fn clearing_the_way_parts_two_cubes_that_meet() {
    let mut document = heap(2, 10.0);

    let report = applied(&mut document, &Edit::ClearTheWay { room: room() }).report;

    let gap = apart_mm(
        &bounds_of(&document, ObjectId(1)),
        &bounds_of(&document, ObjectId(2)),
    );
    assert!(gap >= 3.0 - TOL_MM, "the cubes stand 3 mm apart, got {gap}");
    assert!(matches!(
        report,
        Report::MadeRoom {
            moved: 1,
            packed: false,
            ..
        }
    ));
}

#[test]
fn clearing_a_plate_with_no_free_room_packs_it_whole() {
    // Two 40 mm cubes in the middle of a 100 mm plate leave 30 mm a side: only packing fits both.
    let mut document = heap(2, 40.0);
    for id in [1, 2] {
        let by_mm = core_geometry::Vec3::new(30.0, 0.0, 0.0);
        applied(
            &mut document,
            &Edit::Move {
                object: ObjectId(id),
                by_mm,
            },
        );
    }
    let tight = Room {
        plate_mm: [100.0, 45.0],
        ..room()
    };

    let report = applied(&mut document, &Edit::ClearTheWay { room: tight }).report;

    assert!(
        matches!(report, Report::MadeRoom { packed: true, .. }),
        "{report:?}"
    );
    let gap = apart_mm(
        &bounds_of(&document, ObjectId(1)),
        &bounds_of(&document, ObjectId(2)),
    );
    assert!(
        gap >= 3.0 - TOL_MM,
        "packed, the cubes stand 3 mm apart, got {gap}"
    );
}

#[test]
fn a_copy_stands_to_the_right_of_its_model_the_clearance_clear() {
    let mut document = heap(1, 10.0);
    let edit = Edit::Copy {
        object: ObjectId(1),
        mirror: Some(Axis::X),
        room: room(),
    };

    let added = applied(&mut document, &edit).added;

    let [(copy, _)] = added[..] else {
        panic!("one copy is added, got {added:?}");
    };
    let gap = bounds_of(&document, copy).mins.x - bounds_of(&document, ObjectId(1)).maxs.x;
    assert!(
        gap >= 3.0 - TOL_MM,
        "the copy stands right of the cube, 3 mm clear, got {gap}"
    );
    let (state, _) = document.object(copy).expect("the copy is on the plate");
    assert!(
        state.transform.scale.x < 0.0,
        "the copy is mirrored across X"
    );
}

#[test]
fn a_grid_that_fits_is_spread_evenly_over_the_middle_of_the_plate() {
    let mut document = heap(1, 20.0);
    let edit = Edit::Array {
        object: ObjectId(1),
        columns: 3,
        rows: 1,
        room: room(),
    };

    let added = applied(&mut document, &edit).added;

    assert_eq!(added.len(), 2, "three cells are the model and two copies");
    let mut xs: Vec<Scalar> = std::iter::once(ObjectId(1))
        .chain(added.iter().map(|(id, _)| *id))
        .map(|id| bounds_of(&document, id).mins.x)
        .collect();
    xs.sort_by(Scalar::total_cmp);
    // Three 20 mm cubes across 150 mm leave 90 mm: four gaps of 22.5 mm.
    for (at, x) in xs.iter().enumerate() {
        let expected = 22.5 + 42.5 * at as Scalar;
        assert!(
            (x - expected).abs() < TOL_MM,
            "cell {at} at {expected} mm, got {x}"
        );
    }
}

#[test]
fn a_copy_of_nothing_on_the_plate_is_refused() {
    let mut document = heap(1, 10.0);
    let edit = Edit::Copy {
        object: ObjectId(9),
        mirror: None,
        room: room(),
    };

    let refused = apply(&mut document, &edit, Cancel::never());

    assert!(matches!(refused, Err(ApplyError::NoObject(ObjectId(9)))));
}

#[test]
fn a_copy_of_an_object_with_no_surface_is_refused() {
    let mut project = crate::fixtures::cube();
    project.models[0].source = std::sync::Arc::new(core_geometry::Mesh::default());
    project.manifest.objects[0].supports.points.clear();
    let mut document = Document::from_project(project);
    let edit = Edit::Copy {
        object: ObjectId(1),
        mirror: None,
        room: room(),
    };

    let refused = apply(&mut document, &edit, Cancel::never());

    assert!(
        matches!(refused, Err(ApplyError::NoSurface(ObjectId(1)))),
        "{refused:?}"
    );
}

#[test]
fn only_what_reaches_past_the_usable_area_is_astray() {
    let mut document = heap(2, 10.0);
    let by_mm = core_geometry::Vec3::new(145.0, 0.0, 0.0);
    applied(
        &mut document,
        &Edit::Move {
            object: ObjectId(2),
            by_mm,
        },
    );

    let astray = super::astray_ids(&document, &room()).expect("cubes stand");

    assert_eq!(
        astray,
        vec![ObjectId(2)],
        "the cube at 145..155 mm runs past 150 mm"
    );
}

#[test]
fn making_room_among_some_leaves_the_rest_out_of_the_way() {
    // Three cubes at the origin: the second lands clear of the first alone, the third not yet
    // on the plate.
    let mut document = heap(3, 10.0);
    let edit = Edit::MakeRoom {
        objects: vec![ObjectId(2)],
        among: Some(vec![ObjectId(1)]),
        room: room(),
    };

    applied(&mut document, &edit);

    let third = bounds_of(&document, ObjectId(3));
    assert_eq!(
        third,
        bounds_of(&document, ObjectId(1)),
        "the third is not moved"
    );
    let gap = apart_mm(&third, &bounds_of(&document, ObjectId(2)));
    assert!(
        gap >= 3.0 - TOL_MM,
        "the second keeps 3 mm off the first, got {gap}"
    );
}
