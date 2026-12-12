use super::*;
use crate::scene::{ImportSummary, Imported};
use core_geometry::{Aabb, Mesh, Orientation, Transform, Vec3, diagnose};
use std::sync::Arc;

/// Axis-aligned box, twelve triangles, spanning 0..size on every axis.
fn cuboid(size: Vec3) -> Mesh {
    core_geometry::cuboid(Vec3::ZERO, size)
}

fn plate() -> BuildPlate {
    BuildPlate {
        name: None,
        x_mm: 150.0,
        y_mm: 80.0,
        z_mm: 165.0,
        ..BuildPlate::default()
    }
}

/// Three boxes stacked on the same spot, which is what dropping three files gives.
fn heap(count: usize) -> Scene {
    let mesh = Arc::new(cuboid(Vec3::new(20.0, 20.0, 10.0)));
    let mut scene = Scene::default();
    for index in 0..count {
        scene.insert(Imported::new(
            format!("box {index}"),
            Arc::clone(&mesh),
            Transform::default(),
            ImportSummary {
                vertices_merged: 0,
                faces_removed: 0,
                orientation: Orientation {
                    flipped_faces: 0,
                    inverted_shells: 0,
                    orientable: true,
                },
                diagnostics: diagnose(&mesh),
            },
        ));
    }
    scene
}

fn overlap(a: &Aabb, b: &Aabb) -> bool {
    a.mins.x < b.maxs.x && b.mins.x < a.maxs.x && a.mins.y < b.maxs.y && b.mins.y < a.maxs.y
}

#[test]
fn a_heap_of_models_is_spread_out_over_the_plate() {
    let mut scene = heap(3);
    let status = arrange_plate(&mut scene, &plate(), 3.0);
    assert!(!status.is_error());

    let bounds: Vec<Aabb> = scene
        .objects()
        .iter()
        .filter_map(|object| object.world_bounds())
        .collect();
    assert_eq!(bounds.len(), 3);
    for (index, first) in bounds.iter().enumerate() {
        for second in &bounds[index + 1..] {
            assert!(
                !overlap(first, second),
                "{first:?} still overlaps {second:?}"
            );
        }
    }
}

/// Where a mesh in plate coordinates stands across the plate, as an `Aabb`.
fn bounds_of(mesh: &Mesh) -> Aabb {
    let mut bounds = Aabb::new(Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY));
    for vertex in &mesh.vertices {
        bounds.mins = bounds.mins.min(*vertex);
        bounds.maxs = bounds.maxs.max(*vertex);
    }
    bounds
}

/// Builds every object's supports where it now stands.
fn rebuild(scene: &mut Scene) {
    let table = vec![printer_profiles::SupportProfile::default()];
    for object in scene.objects_mut() {
        let (mesh, bvh) = (Arc::clone(&object.mesh), Arc::clone(&object.bvh));
        object
            .supports
            .refresh(&mesh, &bvh, object.transform, &table);
    }
}

#[test]
fn a_support_pad_out_past_its_model_keeps_clear_of_the_next_model() {
    let mut scene = heap(3);
    for object in scene.objects_mut() {
        object.transform.translation.z = 10.0;
        let transform = object.transform;
        // Under the corner, so half the pad stands out past the box.
        object.supports.add(Vec3::new(0.5, 0.5, 10.0), transform, 0);
    }
    rebuild(&mut scene);
    arrange_plate(&mut scene, &plate(), 0.5);
    rebuild(&mut scene);

    let objects = scene.objects();
    for (index, object) in objects.iter().enumerate() {
        let pads: Vec<Aabb> = object
            .supports
            .drawn()
            .iter()
            .filter(|group| !group.mesh.is_empty())
            .map(|group| bounds_of(&group.mesh))
            .collect();
        assert!(!pads.is_empty(), "the support was built");
        for other in objects.iter().enumerate().filter(|(at, _)| *at != index) {
            let model = other.1.world_bounds().expect("a box has bounds");
            for pad in &pads {
                assert!(
                    !overlap(pad, &model),
                    "the support of {} at {pad:?} stands under {}",
                    object.name.title(),
                    other.1.name.title()
                );
            }
        }
    }
}

#[test]
fn arranging_leaves_the_models_standing_at_the_height_they_were() {
    let mut scene = heap(2);
    scene.objects_mut()[0].transform.translation.z = 5.0;
    arrange_plate(&mut scene, &plate(), 3.0);
    assert_eq!(scene.objects()[0].transform.translation.z, 5.0);
}

#[test]
fn an_empty_plate_is_not_a_failure() {
    let mut scene = Scene::default();
    let status = arrange_plate(&mut scene, &plate(), 3.0);
    assert!(!status.is_error());
}

#[test]
fn a_model_too_big_for_the_plate_is_reported_and_set_aside_past_it() {
    let mut scene = Scene::default();
    let mesh = Arc::new(cuboid(Vec3::new(300.0, 20.0, 10.0)));
    scene.insert(Imported::new(
        "slab".to_owned(),
        Arc::clone(&mesh),
        Transform::default(),
        ImportSummary {
            vertices_merged: 0,
            faces_removed: 0,
            orientation: Orientation {
                flipped_faces: 0,
                inverted_shells: 0,
                orientable: true,
            },
            diagnostics: diagnose(&mesh),
        },
    ));

    let status = arrange_plate(&mut scene, &plate(), 3.0);
    assert!(!status.is_error(), "not fitting is news, not a failure");
    let bounds = scene.objects()[0]
        .world_bounds()
        .expect("a slab has bounds");
    assert!(
        bounds.mins.x >= 150.0,
        "past the 150 mm plate's right edge, got {bounds:?}"
    );
}

#[test]
fn clearing_the_way_moves_what_is_past_the_plate_and_leaves_the_rest() {
    let mut scene = crate::scene::fixtures::scene_of_boxes(&[
        (Vec3::new(20.0, 20.0, 0.0), Vec3::new(40.0, 40.0, 10.0)),
        (Vec3::new(140.0, 20.0, 0.0), Vec3::new(160.0, 40.0, 10.0)),
    ]);
    let plate = BuildPlate {
        name: Some("a printer".to_owned()),
        ..BuildPlate::default()
    };
    let status = clear_the_way(&mut scene, &plate, Some(Vec::new()), 3.0);
    assert!(!status.is_error());
    let bounds: Vec<Aabb> = scene
        .objects()
        .iter()
        .filter_map(|object| object.world_bounds())
        .collect();
    assert!(
        (bounds[0].mins.x - 20.0).abs() < 1e-3,
        "the model inside the plate stays at x = 20 mm, got {}",
        bounds[0].mins.x
    );
    assert!(
        (bounds[1].maxs.x - 148.0).abs() < 1e-3,
        "the far edge comes back to the 150 mm plate less its 2 mm margin, got {}",
        bounds[1].maxs.x
    );
}

#[test]
fn clearing_the_way_parts_a_meeting_by_moving_one_model() {
    let mut scene = crate::scene::fixtures::scene_of_boxes(&[
        (Vec3::new(20.0, 20.0, 0.0), Vec3::new(50.0, 50.0, 10.0)),
        (Vec3::new(45.0, 25.0, 0.0), Vec3::new(55.0, 35.0, 10.0)),
    ]);
    let ids: Vec<ObjectId> = scene.objects().iter().map(|object| object.id).collect();
    clear_the_way(
        &mut scene,
        &BuildPlate::default(),
        Some(vec![[ids[0], ids[1]]]),
        3.0,
    );
    let bounds: Vec<Aabb> = scene
        .objects()
        .iter()
        .filter_map(|object| object.world_bounds())
        .collect();
    assert!(
        (bounds[0].mins.x - 20.0).abs() < 1e-3,
        "the larger box stays"
    );
    assert!(
        bounds[1].mins.x >= bounds[0].maxs.x + 3.0 - 1e-3
            || bounds[1].mins.y >= bounds[0].maxs.y + 3.0 - 1e-3,
        "the smaller stands 3 mm clear, got {:?}",
        bounds[1]
    );
}

/// A plate a printer named, so what stands past it counts as in the way.
fn printer_plate() -> BuildPlate {
    BuildPlate {
        name: Some("a printer".to_owned()),
        ..BuildPlate::default()
    }
}

fn inside_the_plate(bounds: &Aabb, plate: &BuildPlate) -> bool {
    bounds.mins.x >= -1e-3
        && bounds.mins.y >= -1e-3
        && bounds.maxs.x <= plate.x_mm + 1e-3
        && bounds.maxs.y <= plate.y_mm + 1e-3
}

#[test]
fn clearing_the_way_turns_a_model_deeper_than_the_plate_onto_it() {
    // 100 mm deep on an 80 mm deep plate: no slide fits it, a turn about the vertical does.
    let mut scene = crate::scene::fixtures::scene_of_boxes(&[(
        Vec3::new(20.0, -10.0, 0.0),
        Vec3::new(40.0, 90.0, 10.0),
    )]);
    let plate = printer_plate();
    let status = clear_the_way(&mut scene, &plate, Some(Vec::new()), 3.0);
    let object = &scene.objects()[0];
    let bounds = object.world_bounds().expect("a box has bounds");
    assert!(inside_the_plate(&bounds, &plate), "got {bounds:?}");
    assert!(
        (bounds.mins.z).abs() < 1e-3 && (bounds.maxs.z - 10.0).abs() < 1e-3,
        "turned about the vertical alone, 0 to 10 mm high, got {bounds:?}"
    );
    assert!(
        matches!(status, Status::Noted(..)),
        "the turn is told, got {status:?}"
    );
}

#[test]
fn arranging_turns_a_model_deeper_than_the_plate_onto_it() {
    let mut scene = crate::scene::fixtures::scene_of_boxes(&[(
        Vec3::new(20.0, -10.0, 0.0),
        Vec3::new(40.0, 90.0, 10.0),
    )]);
    arrange_plate(&mut scene, &plate(), 3.0);
    let bounds = scene.objects()[0].world_bounds().expect("a box has bounds");
    assert!(inside_the_plate(&bounds, &plate()), "got {bounds:?}");
}

#[test]
fn clearing_the_way_lays_out_the_plate_where_no_clear_place_is_left() {
    // Neither side of the 70 mm box in the middle holds another 70 mm box; side by side,
    // 70 + 3 + 70 mm, both fit the 150 mm plate less its 2 mm margins.
    let mut scene = crate::scene::fixtures::scene_of_boxes(&[
        (Vec3::new(40.0, 5.0, 0.0), Vec3::new(110.0, 75.0, 10.0)),
        (Vec3::new(140.0, 5.0, 0.0), Vec3::new(210.0, 75.0, 10.0)),
    ]);
    let plate = printer_plate();
    clear_the_way(&mut scene, &plate, Some(Vec::new()), 3.0);
    let bounds: Vec<Aabb> = scene
        .objects()
        .iter()
        .filter_map(|object| object.world_bounds())
        .collect();
    assert!(
        bounds.iter().all(|one| inside_the_plate(one, &plate)),
        "got {bounds:?}"
    );
    assert!(!overlap(&bounds[0], &bounds[1]), "got {bounds:?}");
}

#[test]
fn a_smaller_plate_moves_only_what_it_no_longer_holds() {
    // #295: the first box fits the 150 by 80 mm plate where it is, the second stands past it.
    let mut scene = crate::scene::fixtures::scene_of_boxes(&[
        (Vec3::new(20.0, 20.0, 0.0), Vec3::new(40.0, 40.0, 10.0)),
        (Vec3::new(170.0, 20.0, 0.0), Vec3::new(190.0, 40.0, 10.0)),
    ]);
    let plate = printer_plate();
    onto_the_plate(&mut scene, &plate).expect("boxes have footprints");
    let bounds: Vec<Aabb> = (scene.objects().iter())
        .filter_map(|object| object.world_bounds())
        .collect();
    assert_eq!(
        bounds[0].mins,
        Vec3::new(20.0, 20.0, 0.0),
        "the first stays put"
    );
    assert!(inside_the_plate(&bounds[1], &plate), "got {:?}", bounds[1]);
    assert!(
        (bounds[1].maxs.x - 148.0).abs() <= 1.0,
        "the second comes in only to the 2 mm margin, got {}",
        bounds[1].maxs.x
    );
}

#[test]
fn taking_the_printer_away_leaves_every_model_where_it_stands() {
    // The stand-in plate is 150 by 80 mm: the box past it stays, as nothing is astray of it.
    let mut scene = crate::scene::fixtures::scene_of_boxes(&[(
        Vec3::new(170.0, 20.0, 0.0),
        Vec3::new(190.0, 40.0, 10.0),
    )]);
    onto_the_plate(&mut scene, &BuildPlate::default()).expect("boxes have footprints");
    let bounds = scene.objects()[0]
        .world_bounds()
        .expect("the box has bounds");
    assert_eq!(bounds.mins, Vec3::new(170.0, 20.0, 0.0), "got {bounds:?}");
}

#[test]
fn a_model_landing_on_another_moves_to_free_room_and_the_other_stays() {
    let mut scene = crate::scene::fixtures::scene_of_boxes(&[
        (Vec3::new(65.0, 30.0, 0.0), Vec3::new(85.0, 50.0, 10.0)),
        (Vec3::new(65.0, 30.0, 0.0), Vec3::new(85.0, 50.0, 10.0)),
    ]);
    let ids: Vec<ObjectId> = scene.objects().iter().map(|object| object.id).collect();
    make_room_for(&mut scene, &plate(), &ids[1..]).expect("boxes have footprints");
    let bounds: Vec<Aabb> = (scene.objects().iter())
        .filter_map(|object| object.world_bounds())
        .collect();
    assert_eq!(
        bounds[0].mins,
        Vec3::new(65.0, 30.0, 0.0),
        "what stood there stays"
    );
    assert!(!overlap(&bounds[0], &bounds[1]), "got {bounds:?}");
    let moved = bounds[1].mins - Vec3::new(65.0, 30.0, 0.0);
    assert!(
        moved.length() <= 24.0,
        "beside it, 20 mm and 3 mm off with a cell for rounding, moved {moved}"
    );
}

#[test]
fn a_clearing_in_a_named_room_moves_what_is_past_even_the_stand_in_plate() {
    // The agents' edit names its room, so a plate with no printer behind it still counts.
    let boxes = [
        (Vec3::new(20.0, 20.0, 0.0), Vec3::new(40.0, 40.0, 10.0)),
        (Vec3::new(140.0, 20.0, 0.0), Vec3::new(160.0, 40.0, 10.0)),
    ];
    let mut by_button = crate::scene::fixtures::scene_of_boxes(&boxes);
    let mut by_edit = crate::scene::fixtures::scene_of_boxes(&boxes);
    let plate = BuildPlate::default();
    clear_the_way(&mut by_button, &plate, Some(Vec::new()), 3.0);
    let edit = core_edit::Edit::ClearTheWay {
        room: Room {
            stand_in: false,
            ..room_of(&plate, 3.0)
        },
    };
    let cleared = core_document::place_by(&mut ScenePlate::active(&mut by_edit), &edit);
    assert!(matches!(cleared, Some(Ok(_))), "{cleared:?}");
    let far_edge = |scene: &Scene| (scene.objects()[1].world_bounds()).map(|bounds| bounds.maxs.x);
    assert_eq!(far_edge(&by_button), Some(160.0), "the button leaves it");
    let moved = far_edge(&by_edit).expect("the box has bounds");
    assert!(
        (moved - 148.0).abs() < 1e-3,
        "the edit brings it to the 150 mm plate less its 2 mm margin, got {moved}"
    );
}
