use super::*;
use crate::scene::{ImportSummary, Imported};
use core_geometry::{
    Mended, Mesh, MeshDiagnostics, Orientation, Transform, Vec3, cuboid, diagnose,
};

/// What the fields a test does not set read as: a plain repair, not wrapped.
fn mended_alone() -> Repaired {
    Repaired {
        id: ObjectId(0),
        name: String::new(),
        shaped: crate::scene::Shaped::of(Arc::new(Mesh::default())),
        mended: Mended::default(),
        method: RepairMethod::default(),
        wrapped: false,
    }
}

fn settle(repairs: &mut Repairs, scene: &mut Scene) -> Status {
    let mut status = Status::default();
    while repairs.poll(scene, &mut SupportTool::default(), &mut status) {
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    status
}

fn object(scene: &mut Scene, boundary_edges: usize) -> ObjectId {
    let mesh = Mesh::new(vec![Vec3::ZERO, Vec3::X, Vec3::Y], vec![[0, 1, 2]]);
    let mesh = Arc::new(mesh);
    scene.insert(Imported::new(
        "model.stl".to_owned(),
        Arc::clone(&mesh),
        Transform::default(),
        ImportSummary {
            vertices_merged: 0,
            faces_removed: 0,
            seams_stitched: 0,
            orientation: Orientation {
                flipped_faces: 0,
                inverted_shells: 0,
                orientable: true,
            },
            diagnostics: MeshDiagnostics {
                boundary_edges,
                unbalanced_edges: boundary_edges,
                ..diagnose(&mesh)
            },
        },
    ))
}

#[test]
fn repair_is_offered_for_a_broken_model_and_not_a_sound_one() {
    let mut scene = Scene::default();
    let broken = object(&mut scene, 3);
    object(&mut scene, 0);
    let repairs = Repairs::default();

    let offered: Vec<ObjectId> = repairs.offered(&scene).map(|object| object.id).collect();
    assert_eq!(offered, vec![broken]);
}

#[test]
fn a_model_kept_as_it_is_is_no_longer_offered() {
    let mut scene = Scene::default();
    let id = object(&mut scene, 3);
    let mut repairs = Repairs::default();
    repairs.keep_as_it_is(id);

    assert_eq!(repairs.offered(&scene).count(), 0);
    assert_eq!(broken_on_the_plate(&scene), 1, "it is still broken");
}

#[test]
fn a_repair_that_could_not_mend_a_model_is_not_offered_again() {
    let mut scene = Scene::default();
    // A lone triangle would be closed by its own reverse and cancel away, so it is kept.
    let id = object(&mut scene, 3);
    let mut repairs = Repairs::default();
    repairs.start(&scene, id, RepairState::default());
    settle(&mut repairs, &mut scene);

    assert!(!scene.get(id).expect("still there").summary.is_sound());
    assert_eq!(repairs.offered(&scene).count(), 0);
}

#[test]
fn a_model_under_repair_is_no_longer_offered() {
    let mut scene = Scene::default();
    let id = open_box(&mut scene);
    let mut repairs = Repairs::default();
    repairs.start(&scene, id, RepairState::default());

    assert_eq!(repairs.offered(&scene).count(), 0);
}

#[test]
fn a_broken_model_on_the_plate_is_counted_before_slicing() {
    let mut scene = Scene::default();
    object(&mut scene, 3);
    object(&mut scene, 0);

    assert_eq!(broken_on_the_plate(&scene), 1);
}

/// A box with the two triangles of its top missing, diagnosed for real, which is a
/// model the window calls broken.
fn open_box(scene: &mut Scene) -> ObjectId {
    let mesh = Arc::new(Mesh::new(
        vec![
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(1.0, 1.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 1.0),
            Vec3::new(1.0, 1.0, 1.0),
            Vec3::new(0.0, 1.0, 1.0),
        ],
        vec![
            [0, 2, 1],
            [0, 3, 2],
            [0, 1, 5],
            [0, 5, 4],
            [1, 2, 6],
            [1, 6, 5],
            [2, 3, 7],
            [2, 7, 6],
            [3, 0, 4],
            [3, 4, 7],
        ],
    ));
    scene.insert(Imported::new(
        "open.stl".to_owned(),
        Arc::clone(&mesh),
        Transform::default(),
        ImportSummary {
            vertices_merged: 0,
            faces_removed: 0,
            seams_stitched: 0,
            orientation: Orientation {
                flipped_faces: 0,
                inverted_shells: 0,
                orientable: true,
            },
            diagnostics: diagnose(&mesh),
        },
    ))
}

#[test]
fn a_model_that_came_back_closed_is_no_longer_called_broken() {
    let mut scene = Scene::default();
    let id = open_box(&mut scene);
    assert_eq!(broken_on_the_plate(&scene), 1);

    let mut mesh = (*scene.get(id).expect("the box is there").mesh).clone();
    let filled = core_geometry::fill_holes(&mut mesh);
    let orientation = core_geometry::orient_outward(&mut mesh);
    let (status, _) = apply(
        &mut scene,
        &mut SupportTool::default(),
        &Repaired {
            id,
            name: "open.stl".to_owned(),
            shaped: crate::scene::Shaped::of(Arc::new(mesh)),
            mended: Mended {
                stitched: core_geometry::Stitched::default(),
                shells_dropped: 0,
                filled,
                duplicates_removed: 0,
                orientation: Some(orientation),
                kept_as_found: false,
            },
            ..mended_alone()
        },
    );

    assert!(!status.is_error());
    let object = scene.get(id).expect("the box is still there");
    assert!(object.summary.is_sound());
    assert!(object.summary.defects().is_empty(), "the mark goes with it");
    assert_eq!(broken_on_the_plate(&scene), 0);
}

#[test]
fn a_repair_of_a_model_that_has_been_deleted_is_reported_rather_than_applied() {
    let mut scene = Scene::default();
    let id = object(&mut scene, 3);
    let mesh = Arc::clone(&scene.get(id).expect("inserted").mesh);
    scene.remove(id);

    let (status, _) = apply(
        &mut scene,
        &mut SupportTool::default(),
        &Repaired {
            id,
            name: "model.stl".to_owned(),
            shaped: crate::scene::Shaped::of(mesh),
            mended: Mended {
                stitched: core_geometry::Stitched::default(),
                shells_dropped: 0,
                filled: core_geometry::Filled::default(),
                duplicates_removed: 0,
                orientation: None,
                kept_as_found: false,
            },
            ..mended_alone()
        },
    );
    assert!(status.is_error());
}

#[test]
fn a_repair_that_would_worsen_the_model_leaves_it_as_it_came() {
    let mut scene = Scene::default();
    let id = open_box(&mut scene);
    let before = Arc::clone(&scene.get(id).expect("the box is there").mesh);

    let (status, _) = apply(
        &mut scene,
        &mut SupportTool::default(),
        &Repaired {
            id,
            name: "open.stl".to_owned(),
            shaped: crate::scene::Shaped::of(Arc::new(Mesh::default())),
            mended: Mended {
                stitched: core_geometry::Stitched::default(),
                shells_dropped: 0,
                filled: core_geometry::Filled::default(),
                duplicates_removed: 0,
                orientation: None,
                kept_as_found: true,
            },
            ..mended_alone()
        },
    );

    assert!(status.is_error(), "the user is told nothing was changed");
    let object = scene.get(id).expect("the box is still there");
    assert!(
        Arc::ptr_eq(&object.mesh, &before),
        "the mesh is the one it had"
    );
}

/// An open box with a speck 5 mm under it, which a repair drops, and a support under each.
fn supported_box_with_speck(scene: &mut Scene) -> ObjectId {
    let id = open_box(scene);
    let object = scene.get_mut(id).expect("the box is there");
    let mut mesh = (*object.mesh).clone();
    let first = mesh.vertices.len() as u32;
    let corner = Vec3::new(0.0, 0.0, -5.0);
    (mesh.vertices).extend([corner, corner + Vec3::Y * 0.2, corner + Vec3::X * 0.2]);
    mesh.faces.push([first, first + 1, first + 2]);
    object.reshape(crate::scene::Shaped::of(Arc::new(mesh)));
    let transform = object.transform;
    for contact in [Vec3::new(0.5, 0.5, 0.0), corner] {
        object.supports.add(contact, transform, 0);
    }
    id
}

#[test]
fn a_repair_keeps_the_support_whose_surface_stays_and_tells_of_the_one_it_removed() {
    let mut scene = Scene::default();
    open_box(&mut scene);
    assert_eq!(removes_supports(repaired_next(&scene)), None);
    let id = supported_box_with_speck(&mut scene);
    assert_eq!(
        removes_supports(repaired_next(&scene)),
        Some(tr!("repair-may-remove-supports"))
    );

    let mut repairs = Repairs::default();
    repairs.start(&scene, id, RepairState::default());
    let status = settle(&mut repairs, &mut scene);

    let object = scene.get(id).expect("the box is there");
    assert_eq!(object.supports.point_count(), 1, "the one under the box");
    assert!(
        status.text().ends_with("removed 1 support"),
        "got {}",
        status.text()
    );
}

#[test]
fn a_repair_that_closed_nothing_and_took_the_supports_is_still_an_error() {
    let mut scene = Scene::default();
    let id = open_box(&mut scene);
    let object = scene.get_mut(id).expect("the box is there");
    let transform = object.transform;
    (object.supports).add(Vec3::new(0.5, 0.5, 0.0), transform, 0);
    let elsewhere = Arc::new(cuboid(Vec3::splat(5.0), Vec3::splat(6.0)));

    let (status, _) = apply(
        &mut scene,
        &mut SupportTool::default(),
        &Repaired {
            id,
            shaped: crate::scene::Shaped::of(elsewhere),
            mended: Mended {
                filled: core_geometry::Filled {
                    loops_left: 1,
                    ..core_geometry::Filled::default()
                },
                ..Mended::default()
            },
            ..mended_alone()
        },
    );

    assert!(status.is_error(), "got {}", status.text());
    assert!(
        status.text().ends_with("; 1 support was removed") && !status.text().contains("Repaired"),
        "got {}",
        status.text()
    );
}

fn repaired_next(scene: &Scene) -> impl Iterator<Item = &SceneObject> {
    scene.printable(scene.active_plate())
}

#[test]
fn a_repair_that_only_stitched_seams_says_so() {
    let mut scene = Scene::default();
    let id = open_box(&mut scene);
    let mesh = Arc::clone(&scene.get(id).expect("the box is there").mesh);

    let (status, _) = apply(
        &mut scene,
        &mut SupportTool::default(),
        &Repaired {
            id,
            name: "seamed.stl".to_owned(),
            shaped: crate::scene::Shaped::of(mesh),
            mended: Mended {
                stitched: core_geometry::Stitched {
                    edges_split: 4,
                    vertices_inserted: 4,
                },
                shells_dropped: 0,
                filled: core_geometry::Filled::default(),
                duplicates_removed: 0,
                orientation: None,
                kept_as_found: false,
            },
            ..mended_alone()
        },
    );

    assert!(!status.is_error());
    assert!(
        status.text().contains("stitched 4 seams"),
        "got {}",
        status.text()
    );
}

#[test]
fn a_wrap_stands_even_where_the_repair_under_it_was_kept_as_found() {
    let mut scene = Scene::default();
    let id = open_box(&mut scene);
    let wrapped = Arc::new(cuboid(Vec3::ZERO, Vec3::ONE));

    let (status, _) = apply(
        &mut scene,
        &mut SupportTool::default(),
        &Repaired {
            id,
            name: "open.stl".to_owned(),
            shaped: crate::scene::Shaped::of(Arc::clone(&wrapped)),
            mended: Mended {
                kept_as_found: true,
                ..Mended::default()
            },
            method: RepairMethod::Wrap,
            wrapped: true,
        },
    );

    assert!(!status.is_error(), "{status:?}");
    assert!(
        status.text().contains(&tr!("repair-wrapped")),
        "got {}",
        status.text()
    );
    let object = scene.get(id).expect("the box is still there");
    assert!(
        Arc::ptr_eq(&object.mesh, &wrapped),
        "the wrap's surface stands"
    );
}

#[test]
fn a_wrap_left_out_says_so() {
    let mut scene = Scene::default();
    let id = open_box(&mut scene);
    let mesh = Arc::clone(&scene.get(id).expect("the box is there").mesh);

    let (status, _) = apply(
        &mut scene,
        &mut SupportTool::default(),
        &Repaired {
            id,
            name: "open.stl".to_owned(),
            shaped: crate::scene::Shaped::of(mesh),
            method: RepairMethod::Wrap,
            ..mended_alone()
        },
    );

    assert_eq!(
        status,
        Status::Info(tr!(
            "repair-done",
            name = "open.stl",
            what = tr!("repair-not-wrapped")
        ))
    );
}

#[test]
fn close_small_holes_leaves_a_hole_of_two_faces_open() {
    let mut scene = Scene::default();
    let id = open_box(&mut scene);
    let mut repairs = Repairs::default();
    let state = RepairState {
        method: RepairMethod::Mend(MendMethod::CloseSmallHoles),
        ..RepairState::default()
    };
    repairs.start(&scene, id, state);
    settle(&mut repairs, &mut scene);

    let object = scene.get(id).expect("the box is still there");
    assert_eq!(
        object.summary.diagnostics.holes, 1,
        "the square hole is open"
    );
}

#[test]
fn a_cancelled_repair_leaves_the_model_as_it_was() {
    let mut scene = Scene::default();
    let id = open_box(&mut scene);
    let before = Arc::clone(&scene.get(id).expect("the box is there").mesh);
    let mut repairs = Repairs::default();
    repairs.start(&scene, id, RepairState::default());

    let mut status = Status::default();
    repairs.cancel(&mut status);

    assert_eq!(status, Status::Info(tr!("repair-cancelled")));
    assert!(!repairs.is_busy());
    assert!(!settle(&mut repairs, &mut scene).is_error());
    let object = scene.get(id).expect("the box is still there");
    assert!(
        Arc::ptr_eq(&object.mesh, &before),
        "the mesh is the one it had"
    );
}

#[test]
fn the_last_of_several_repairs_tells_of_the_supports_all_of_them_removed() {
    let mut scene = Scene::default();
    let (supported, bare) = supported_and_bare(&mut scene);
    let mut repairs = Repairs::default();
    repairs.start(&scene, supported, RepairState::default());
    repairs.start(&scene, bare, RepairState::default());

    let status = settle(&mut repairs, &mut scene);
    assert!(
        status
            .text()
            .contains("Repaired 2 of 2 models, removed 1 support"),
        "got {}",
        status.text()
    );

    repairs.start(&scene, supported, RepairState::default());
    repairs.start(&scene, bare, RepairState::default());
    let status = settle(&mut repairs, &mut scene);
    assert!(
        !status.text().contains("removed"),
        "a later run counts its own supports, got {}",
        status.text()
    );
}

/// Two open boxes, the first on two supports of which a repair takes one.
fn supported_and_bare(scene: &mut Scene) -> (ObjectId, ObjectId) {
    (supported_box_with_speck(scene), open_box(scene))
}

#[test]
fn a_run_that_left_a_model_broken_counts_it_out_whichever_came_last() {
    let small_holes = RepairState {
        method: RepairMethod::Mend(MendMethod::CloseSmallHoles),
        ..RepairState::default()
    };
    for last_is_broken in [false, true] {
        let mut scene = Scene::default();
        let (supported, bare) = supported_and_bare(&mut scene);
        let mut repairs = Repairs::default();
        if last_is_broken {
            repairs.start(&scene, supported, RepairState::default());
            repairs.start(&scene, bare, small_holes);
        } else {
            repairs.start(&scene, bare, small_holes);
            repairs.start(&scene, supported, RepairState::default());
        }

        let status = settle(&mut repairs, &mut scene);
        assert!(status.is_error(), "got {}", status.text());
        assert_eq!(
            status.text(),
            "Repaired 1 of 2 models, removed 1 support",
            "last is broken: {last_is_broken}"
        );
    }
}

#[test]
fn a_run_cancelled_halfway_tells_of_the_supports_already_removed() {
    let mut scene = Scene::default();
    let (supported, bare) = supported_and_bare(&mut scene);
    let mut repairs = Repairs::default();
    repairs.start(&scene, supported, RepairState::default());
    settle(&mut repairs, &mut scene);
    // As the run stands with its first repair landed and its second still going.
    let removed = repairs.supports;
    repairs.start(&scene, bare, RepairState::default());
    repairs.supports = removed;

    let mut status = Status::default();
    repairs.cancel(&mut status);
    assert_eq!(status.text(), "Repair cancelled; 1 support was removed");
}

#[test]
fn a_sound_model_that_lost_its_supports_is_not_called_repaired() {
    let mut scene = Scene::default();
    let (id, _) = supported_and_bare(&mut scene);
    let elsewhere = Arc::new(cuboid(Vec3::splat(5.0), Vec3::splat(6.0)));
    let (status, _) = apply(
        &mut scene,
        &mut SupportTool::default(),
        &Repaired {
            id,
            name: "Bust".to_owned(),
            shaped: crate::scene::Shaped::of(elsewhere),
            ..mended_alone()
        },
    );
    assert_eq!(
        status,
        Status::Info("Bust had nothing left to repair; 2 supports were removed".to_owned())
    );
}

#[test]
fn a_support_shaped_by_hand_that_was_regrown_is_told_of() {
    let supports = Resurfaced {
        removed: 1,
        regrown: 2,
    };
    assert_eq!(
        and_supports("Dropped 1 shell of Bust".to_owned(), supports),
        "Dropped 1 shell of Bust; 1 support was removed; 2 supports edited by hand were regrown"
    );

    let run = Repairs {
        started: 2,
        mended: 2,
        supports: Resurfaced {
            removed: 0,
            regrown: 1,
        },
        ..Repairs::default()
    };
    assert_eq!(
        run.summed_up().text(),
        "Repaired 2 of 2 models; 1 support edited by hand was regrown"
    );
}

#[test]
fn repairs_started_together_are_one_run_and_the_next_starts_afresh() {
    let mut scene = Scene::default();
    let (one, other) = (open_box(&mut scene), open_box(&mut scene));
    let mut repairs = Repairs::default();
    repairs.start(&scene, one, RepairState::default());
    repairs.start(&scene, other, RepairState::default());
    assert_eq!(repairs.started, 2);
    settle(&mut repairs, &mut scene);

    repairs.start(&scene, one, RepairState::default());
    assert_eq!(
        repairs.started, 1,
        "a run begun with none going counts from one"
    );
}
