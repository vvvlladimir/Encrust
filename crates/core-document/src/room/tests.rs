use core_edit::{Axis, Edit, ObjectId, Room};
use core_geometry::{Aabb, Scalar, transform_mesh};
use core_volume::Cancel;

use crate::apply::{Applied, Report, apply};
use crate::document::Document;
use crate::error::ApplyError;
use crate::fixtures::{cubes_on, heap};

/// What a placed side may be off by, mm.
const TOL_MM: Scalar = 1e-3;

/// The usable area 150 × 80 mm from the origin, models 3 mm apart.
fn room() -> Room {
    Room {
        clearance_mm: 3.0,
        ..Room::of([0.0, 0.0], [150.0, 80.0])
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
            unplaced: Vec::new(),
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
fn a_model_larger_than_a_stand_in_plate_stays_as_it_stands() {
    let mut document = heap(1, 100.0);
    let before = bounds_of(&document, ObjectId(1));
    let edit = Edit::MakeRoom {
        objects: vec![ObjectId(1)],
        unplaced: Vec::new(),
        room: Room::stand_in([0.0, 0.0], [120.0, 60.0]),
    };

    applied(&mut document, &edit);

    assert_eq!(
        bounds_of(&document, ObjectId(1)),
        before,
        "a plate nobody named neither turns a 100 mm cube nor sets it aside"
    );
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
fn a_grid_beside_another_model_stands_its_cells_the_clearance_apart() {
    let mut document = cubes_on(&[(0, 0.0), (0, 120.0)], 20.0);
    let edit = Edit::Array {
        object: ObjectId(1),
        columns: 3,
        rows: 1,
        room: room(),
    };

    let added = applied(&mut document, &edit).added;

    let mut xs: Vec<Scalar> = (added.iter())
        .map(|(id, _)| bounds_of(&document, *id).mins.x)
        .collect();
    xs.sort_by(Scalar::total_cmp);
    // Cells of a 20 mm cube 3 mm apart from the model at the origin: 23 and 46 mm.
    assert_eq!(xs.len(), 2, "three cells are the model and two copies");
    for (at, x) in xs.iter().enumerate() {
        let expected = 23.0 * (at + 1) as Scalar;
        assert!(
            (x - expected).abs() < TOL_MM,
            "copy {at} at {expected} mm, got {x}"
        );
    }
}

#[test]
fn a_grid_past_the_most_columns_or_rows_is_refused_before_a_copy_is_made() {
    for (columns, rows) in [(21, 1), (1, 100_000)] {
        let mut document = heap(1, 10.0);
        let edit = Edit::Array {
            object: ObjectId(1),
            columns,
            rows,
            room: room(),
        };
        let refused = crate::apply(&mut document, &edit, Cancel::never());
        assert_eq!(
            refused.err(),
            Some(ApplyError::GridTooLarge { columns, rows })
        );
        assert_eq!(document.ids(), [ObjectId(1)]);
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
fn only_what_reaches_past_the_usable_area_is_brought_back_on_every_plate() {
    // Plate 0 holds a cube inside and one at 145..155 mm; plate 1 one at 170..180 mm.
    let mut document = cubes_on(&[(0, 20.0), (0, 145.0), (1, 170.0)], 10.0);
    let inside = bounds_of(&document, ObjectId(1));

    let report = applied(&mut document, &Edit::OntoThePlate { room: room() }).report;

    assert_eq!(
        bounds_of(&document, ObjectId(1)),
        inside,
        "the cube inside stays"
    );
    for id in [ObjectId(2), ObjectId(3)] {
        let far = bounds_of(&document, id).maxs.x;
        assert!(
            far <= 150.0 + TOL_MM,
            "{id:?} comes back inside 150 mm, got {far}"
        );
    }
    assert!(
        matches!(report, Report::MadeRoom { moved: 2, .. }),
        "two moved: {report:?}"
    );
}

#[test]
fn making_room_leaves_what_is_not_on_the_plate_yet_out_of_the_way() {
    // Three cubes at the origin: the second lands clear of the first, the third not yet on the
    // plate.
    let mut document = heap(3, 10.0);
    let edit = Edit::MakeRoom {
        objects: vec![ObjectId(2)],
        unplaced: vec![ObjectId(3)],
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

/// Every placed object of `document`, as it stands.
fn every_bounds(document: &Document) -> Vec<Aabb> {
    (document.printable().into_iter())
        .map(|id| bounds_of(document, id))
        .collect()
}

fn none_meet(all: &[Aabb]) {
    for (index, one) in all.iter().enumerate() {
        for other in &all[index + 1..] {
            assert!(apart_mm(one, other) > 0.0, "{one:?} meets {other:?}");
        }
    }
}

#[test]
fn cells_with_no_room_on_the_plate_are_set_aside_past_it() {
    // Five 40 mm cubes 3 mm apart need 212 mm of a 150 mm plate: three fit.
    let mut document = heap(1, 40.0);
    let edit = Edit::Array {
        object: ObjectId(1),
        columns: 5,
        rows: 1,
        room: room(),
    };

    applied(&mut document, &edit);

    let all = every_bounds(&document);
    assert_eq!(all.len(), 5, "every cell is made");
    let on_the_plate = |one: &&Aabb| one.maxs.x <= 150.0 + TOL_MM && one.maxs.y <= 80.0 + TOL_MM;
    assert_eq!(
        all.iter().filter(on_the_plate).count(),
        3,
        "three fit: {all:?}"
    );
    for one in &all {
        assert!(
            one.mins.x >= 150.0 || on_the_plate(&one),
            "each is on the plate or past its right edge, got {one:?}"
        );
    }
    none_meet(&all);
}

#[test]
fn a_second_grid_never_lands_on_the_first() {
    let mut document = heap(1, 20.0);
    let edit = Edit::Array {
        object: ObjectId(1),
        columns: 5,
        rows: 2,
        room: room(),
    };

    applied(&mut document, &edit);
    applied(&mut document, &edit);

    let all = every_bounds(&document);
    assert_eq!(all.len(), 19, "ten cells, then nine more");
    none_meet(&all);
}

#[test]
fn a_model_lands_standing_on_the_plate_over_the_middle_of_the_usable_area() {
    let floating = Aabb::new(
        core_geometry::Vec3::new(10.0, 10.0, 5.0),
        core_geometry::Vec3::new(30.0, 20.0, 15.0),
    );

    let by_mm = super::landing_mm(&floating, super::area_of(&room()));

    let landed = Aabb::new(floating.mins + by_mm, floating.maxs + by_mm);
    let middle = (landed.mins + landed.maxs) / 2.0;
    assert!(
        (middle.x - 75.0).abs() < TOL_MM && (middle.y - 40.0).abs() < TOL_MM,
        "its middle is over (75, 40), the middle of 150 × 80 mm, got {middle}"
    );
    assert!(
        landed.mins.z.abs() < TOL_MM,
        "it stands at z = 0, got {}",
        landed.mins.z
    );
}

#[test]
fn a_copy_of_a_model_on_another_plate_finds_room_on_that_plate() {
    // Plate 0, edited, holds a cube at 20 mm; plate 1 one at 140..150 mm, its copy past the edge.
    let mut document = cubes_on(&[(0, 20.0), (1, 140.0)], 10.0);
    let edit = Edit::Copy {
        object: ObjectId(2),
        mirror: None,
        room: room(),
    };

    let added = applied(&mut document, &edit).added;

    let [(copy, _)] = added[..] else {
        panic!("one copy is added, got {added:?}");
    };
    let (state, _) = document.object(copy).expect("the copy is on a plate");
    assert_eq!(state.plate, 1, "the copy stands on its model's plate");
    let far = bounds_of(&document, copy).maxs.x;
    assert!(
        far <= 150.0 + TOL_MM,
        "the copy finds room inside 150 mm, got {far}"
    );
}
