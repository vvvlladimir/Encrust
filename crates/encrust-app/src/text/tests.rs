use core_geometry::{Transform, Vec3, cuboid, diagnose, signed_volume};

use super::*;
use crate::scene::{ImportSummary, Imported};

/// A 40 mm cube on the plate, and a click on the middle of its top face.
fn cube() -> (Scene, ObjectId, PlacedHit) {
    let mesh = cuboid(Vec3::ZERO, Vec3::splat(40.0));
    let mut scene = Scene::default();
    let id = scene.insert(Imported::new(
        "Cube".to_owned(),
        Arc::new(mesh.clone()),
        Transform::default(),
        ImportSummary::made(diagnose(&mesh)),
    ));
    let hit = PlacedHit {
        point: Vec3::new(20.0, 20.0, 40.0),
        normal: Vec3::Z,
        distance: 0.0,
        face: 0,
    };
    (scene, id, hit)
}

fn stamped(raised: bool) -> (Status, f32) {
    let (mut scene, id, hit) = cube();
    let mut tool = TextTool::default();
    tool.state.raised = raised;
    tool.stamp(&scene, id, &hit)
        .expect("the text stands on the cube");
    let mut status = Status::default();
    while tool.poll(&mut scene, &mut status) && tool.is_busy() {
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    let [object] = scene.objects() else {
        panic!("the cube is replaced by one model");
    };
    (status, signed_volume(&object.mesh))
}

#[test]
fn raised_text_adds_to_the_model_and_sunk_text_takes_from_it() {
    let (status, raised) = stamped(true);
    assert!(matches!(status, Status::Info(_)), "{status:?}");
    assert!(
        raised > 64_000.0,
        "raised letters add to the 64000 mm³ cube; got {raised}"
    );
    let (status, sunk) = stamped(false);
    assert!(matches!(status, Status::Info(_)), "{status:?}");
    assert!(sunk < 64_000.0, "sunk letters take from it; got {sunk}");
}

#[test]
fn letters_on_a_closed_model_are_cut_exactly() {
    let (scene, id, hit) = cube();
    let object = scene.get(id).expect("the cube");
    for follow_surface in [false, true] {
        let mut tool = TextTool::default();
        tool.state.follow_surface = follow_surface;
        let label = tool
            .label_at(object, &hit)
            .expect("the text stands on the cube");
        let mut models = vec![transform_mesh(&object.mesh, object.transform)];
        models.extend(label.prisms);
        let combined = core_volume::combine(
            &models,
            core_volume::Boolean::Union,
            core_volume::Cancel::never(),
        )
        .expect("the letters combine with the cube");
        assert_eq!(
            combined.voxel_mm, None,
            "following the surface {follow_surface}: every letter is a closed solid"
        );
    }
}

#[test]
fn text_on_a_model_no_patch_can_close_is_refused_and_leaves_it_be() {
    let (mut scene, id, hit) = cube();
    let mut open = scene.get(id).expect("the cube").mesh.as_ref().clone();
    // The top alone: a sheet that holds nothing, however its edges are closed over.
    let vertices = open.vertices.clone();
    open.faces
        .retain(|face| face.iter().all(|at| vertices[*at as usize].z == 40.0));
    let before = open.clone();
    scene
        .get_mut(id)
        .expect("the cube")
        .reshape(crate::scene::Shaped::of(Arc::new(open)));
    let mut tool = TextTool::default();
    tool.stamp(&scene, id, &hit)
        .expect("the text stands on what is left");
    let mut status = Status::default();
    while tool.poll(&mut scene, &mut status) && tool.is_busy() {
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    assert_eq!(status, Status::Error(tr!("boolean-not-solid")));
    assert_eq!(
        *scene.get(id).expect("still there").mesh,
        before,
        "never remeshed"
    );
}

#[test]
fn a_click_beside_the_model_writes_nothing() {
    let (scene, id, mut hit) = cube();
    hit.point = Vec3::new(500.0, 500.0, 40.0);
    let mut tool = TextTool::default();
    assert!(tool.stamp(&scene, id, &hit).is_err());
    assert!(!tool.is_busy());
}

#[test]
fn text_on_a_hollow_model_keeps_its_cavity_and_its_own_wall() {
    let (mut scene, id, hit) = cube();
    let mut status = Status::default();
    let mut hollow = crate::hollow::HollowTool::default();
    hollow.start(&scene).expect("a model is on the plate");
    while hollow.poll(&mut scene, &mut status) {
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    let own = core_engine::project::HollowState::default();
    let object = scene.get_mut(id).expect("the cube");
    assert!(object.hollow.is_hollow(), "{status:?}");
    object.own.hollow = Some(own.clone());
    let mut tool = TextTool::default();

    tool.stamp(&scene, id, &hit)
        .expect("the text stands on the cube");
    while tool.poll(&mut scene, &mut status) && tool.is_busy() {
        std::thread::sleep(std::time::Duration::from_millis(1));
    }

    let [object] = scene.objects() else {
        panic!("the cube is replaced by one model");
    };
    assert!(
        object.hollow.is_hollow(),
        "raised letters keep the cavity: {status:?}"
    );
    assert_eq!(
        object.own.hollow,
        Some(own),
        "the cube's own wall comes with it"
    );
    assert!(
        tool.take_reshelled(),
        "the drainage check is told the cavity moved"
    );
    assert_eq!(
        status,
        Status::Noted(tr!("text-done", name = "Cube"), vec![tr!("cavity-kept")]),
        "the notice says the cavity was kept"
    );
}

#[test]
fn text_on_a_lifted_model_keeps_its_height_and_comes_off_its_raft() {
    let (mut scene, id, mut hit) = cube();
    let object = scene.get_mut(id).expect("the cube");
    object.transform.translation.z = 7.0;
    object.supports.set_raft_lift_mm(2.0);
    hit.point.z += 7.0;
    let mut tool = TextTool::default();

    tool.stamp(&scene, id, &hit)
        .expect("the text stands on the cube");
    let mut status = Status::default();
    while tool.poll(&mut scene, &mut status) && tool.is_busy() {
        std::thread::sleep(std::time::Duration::from_millis(1));
    }

    assert!(matches!(status, Status::Info(_)), "{status:?}");
    let [object] = scene.objects() else {
        panic!("the cube is replaced by one model");
    };
    let lowest = object.world_bounds().expect("the cube has faces").mins.z;
    assert!(
        (lowest - 5.0).abs() < 1e-4,
        "5 mm of lift is kept and the raft's 2 mm go; got {lowest}"
    );
}
