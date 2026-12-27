use std::sync::Arc;

use core_geometry::{Transform, Vec3, cuboid, diagnose, signed_volume};

use super::*;
use crate::scene::{ImportSummary, Imported, ObjectId};

fn cube_at(scene: &mut Scene, name: &str, at: Vec3) -> ObjectId {
    let mesh = cuboid(Vec3::ZERO, Vec3::splat(20.0));
    scene.insert(Imported::new(
        name.to_owned(),
        Arc::new(mesh.clone()),
        Transform {
            translation: at,
            ..Transform::default()
        },
        ImportSummary::made(diagnose(&mesh)),
    ))
}

/// Two 20 mm cubes overlapping in a 10 mm cube, both picked, the first one first.
fn two_picked() -> (Scene, ObjectId, ObjectId) {
    let mut scene = Scene::default();
    let first = cube_at(&mut scene, "first", Vec3::ZERO);
    let second = cube_at(&mut scene, "second", Vec3::splat(10.0));
    scene.select_many(&[first, second]);
    (scene, first, second)
}

fn run(tool: &mut BooleanTool, scene: &mut Scene) -> Status {
    tool.start(scene).expect("two models are picked");
    let mut status = Status::default();
    while tool.poll(scene, &mut status) {
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    status
}

#[test]
fn a_difference_replaces_the_picked_models_with_the_first_less_the_second() {
    let (mut scene, first, second) = two_picked();
    let mut tool = BooleanTool {
        op: Boolean::Difference,
        ..BooleanTool::default()
    };
    let status = run(&mut tool, &mut scene);
    assert!(matches!(status, Status::Info(_)), "{status:?}");
    assert!(scene.get(first).is_none() && scene.get(second).is_none());
    let [combined] = scene.objects() else {
        panic!("one model is left on the plate");
    };
    let kept = &combined.name.source;
    assert_eq!(kept, "first", "it is named after what it kept");
    let volume = signed_volume(&transform_mesh(&combined.mesh, combined.transform));
    assert!(
        (volume - 7_000.0).abs() < 1e-1,
        "8000 mm³ less the 1000 shared; got {volume}"
    );
}

#[test]
fn hollow_models_combined_keep_their_cavities_and_their_own_wall() {
    let (mut scene, first, second) = two_picked();
    let mut status = Status::default();
    let mut hollow = crate::hollow::HollowTool::default();
    hollow.start(&scene).expect("two models are picked");
    while hollow.poll(&mut scene, &mut status) {
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    let own = core_engine::project::HollowState::default();
    for id in [first, second] {
        let object = scene.get_mut(id).expect("a cube");
        assert!(object.hollow.is_hollow(), "{status:?}");
        object.own.hollow = Some(own.clone());
    }
    let mut tool = BooleanTool::default();

    let status = run(&mut tool, &mut scene);

    let [combined] = scene.objects() else {
        panic!("one model is left on the plate: {status:?}");
    };
    assert!(
        combined.hollow.is_hollow(),
        "the union keeps the cavities: {status:?}"
    );
    assert_eq!(
        combined.own.hollow,
        Some(own),
        "the first cube's own wall comes with it"
    );
    assert!(
        tool.take_reshelled(),
        "the drainage check is told the cavity moved"
    );
}

#[test]
fn one_picked_model_is_not_enough_to_combine() {
    let (mut scene, first, _) = two_picked();
    scene.select(Some(first));
    let tool = BooleanTool::default();
    assert_eq!(tool.blocker(&scene), Some(tr!("boolean-pick-two")));
}

#[test]
fn models_that_share_nothing_intersect_in_an_error_and_stay_on_the_plate() {
    let mut scene = Scene::default();
    let first = cube_at(&mut scene, "first", Vec3::ZERO);
    let second = cube_at(&mut scene, "second", Vec3::splat(50.0));
    scene.select_many(&[first, second]);
    let mut tool = BooleanTool {
        op: Boolean::Intersection,
        ..BooleanTool::default()
    };
    let status = run(&mut tool, &mut scene);
    assert_eq!(status, Status::Error(tr!("boolean-nothing-left")));
    assert_eq!(scene.objects().len(), 2, "nothing was replaced");
}

#[test]
fn a_model_moved_while_it_was_combined_keeps_its_place_and_the_result_is_dropped() {
    let (mut scene, first, second) = two_picked();
    let mut tool = BooleanTool::default();
    tool.start(&scene).expect("two models are picked");
    scene
        .get_mut(first)
        .expect("the first cube is on the plate")
        .transform
        .translation = Vec3::splat(100.0);
    let mut status = Status::default();
    while tool.poll(&mut scene, &mut status) {
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    assert_eq!(
        status,
        Status::Error(tr!("job-model-changed", name = "first"))
    );
    assert!(scene.get(first).is_some() && scene.get(second).is_some());
    assert_eq!(scene.objects().len(), 2, "nothing was replaced");
}

#[test]
fn a_combination_lands_on_the_plate_it_was_taken_from_while_another_is_open() {
    let (mut scene, _, _) = two_picked();
    let mut tool = BooleanTool::default();
    tool.start(&scene).expect("two models are picked");
    let other = scene.add_plate();
    let mut status = Status::default();
    while tool.poll(&mut scene, &mut status) {
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    assert!(matches!(status, Status::Info(_)), "{status:?}");
    assert_eq!(
        scene.on_plate(other).count(),
        0,
        "nothing lands on the plate opened"
    );
    assert_eq!(
        scene.on_plate(0).count(),
        1,
        "the union replaces the two it took"
    );
}

/// The lowest point of the union of two cubes, `low` and `high` mm up on rafts lifting them so.
fn united_lowest_mm(low: (f32, f32), high: (f32, f32)) -> f32 {
    let mut scene = Scene::default();
    let first = cube_at(&mut scene, "first", Vec3::new(0.0, 0.0, high.0));
    let second = cube_at(&mut scene, "second", Vec3::new(10.0, 10.0, low.0));
    for (id, raft_mm) in [(first, high.1), (second, low.1)] {
        let object = scene.get_mut(id).expect("a cube");
        object.supports.set_raft_lift_mm(raft_mm);
    }
    scene.select_many(&[first, second]);
    let status = run(&mut BooleanTool::default(), &mut scene);
    assert!(matches!(status, Status::Info(_)), "{status:?}");
    let [combined] = scene.objects() else {
        panic!("one model is left on the plate");
    };
    let bounds = combined.world_bounds().expect("the union has faces");
    bounds.mins.z
}

#[test]
fn a_combination_of_lifted_models_keeps_their_height() {
    let lowest = united_lowest_mm((5.0, 0.0), (5.0, 0.0));
    assert!(
        (lowest - 5.0).abs() < 1e-4,
        "both cubes stood 5 mm up, so their union does; got {lowest}"
    );
}

#[test]
fn a_combination_comes_down_off_the_raft_of_its_lowest_model() {
    let off = united_lowest_mm((7.0, 2.0), (9.0, 0.0));
    assert!(
        (off - 5.0).abs() < 1e-4,
        "the lowest stood at 7 mm, 2 of them its raft's; got {off}"
    );
    let kept = united_lowest_mm((4.0, 0.0), (7.0, 2.0));
    assert!(
        (kept - 4.0).abs() < 1e-4,
        "the lowest stood at 4 mm on no raft; got {kept}"
    );
}
