//! Splitting a model into its bodies and cutting off a part marked on it.

use super::*;

#[test]
fn splitting_a_cut_model_gives_a_part_each() {
    let mut both = cuboid(Vec3::splat(4.0));
    let away = cuboid(Vec3::splat(4.0));
    let offset = both.vertices.len() as u32;
    both.vertices
        .extend(away.vertices.iter().map(|v| *v + Vec3::new(20.0, 0.0, 0.0)));
    both.faces.extend(
        away.faces
            .iter()
            .map(|[a, b, c]| [a + offset, b + offset, c + offset]),
    );

    let (mut scene, id) = scene_with(both, Transform::default());
    let status = split_now(&mut scene, id);
    assert!(!status.is_error(), "got {status:?}");
    assert_eq!(scene.objects().len(), 2);
}

/// Splits `id` with a part marked at `at` on the plate, through to the end.
fn part_off_now(tool: &mut CutTool, scene: &mut Scene, id: ObjectId, at: Vec3) -> Status {
    let object = scene.get(id).expect("the model is on the plate");
    tool.mark_part(object, at);
    if let Err(error) = tool.start_split(scene, id) {
        return Status::Error(error.to_string());
    }
    let mut status = Status::default();
    while tool.poll(scene, &mut status) {
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    status
}

#[test]
fn a_part_marked_on_a_moved_dumbbell_is_cut_off_and_the_mark_is_spent() {
    let solid = |min: Vec3, max: Vec3| {
        core_csg::Solid::new(&core_geometry::cuboid(min, max)).expect("a box is a solid")
    };
    let dumbbell = solid(Vec3::ZERO, Vec3::splat(10.0))
        .union(&solid(Vec3::new(10.0, 4.0, 4.0), Vec3::new(20.0, 6.0, 6.0)))
        .and_then(|joined| joined.union(&solid(Vec3::new(20.0, 0.0, 0.0), Vec3::splat(30.0))))
        .expect("three boxes in a row join")
        .mesh();
    let moved = Transform::from_translation(Vec3::new(5.0, 0.0, 0.0));
    let (mut scene, id) = scene_with(dumbbell, moved);
    let mut tool = CutTool::default();
    let status = part_off_now(&mut tool, &mut scene, id, Vec3::new(5.0, 5.0, 5.0));
    assert!(!status.is_error(), "got {status:?}");
    assert!(
        tool.part_mark.is_none(),
        "the mark went with the model it was on"
    );
    let [part, rest] = scene.objects() else {
        panic!("the marked part and the rest replace the model");
    };
    let ends = |object: &SceneObject| object.world_bounds().expect("a side has faces");
    assert!(
        ends(part).maxs.x < 25.0 && ends(rest).mins.x > 15.0,
        "the part is the box the mark is on, cut across the bar 15 to 25 mm on the plate"
    );
}

#[test]
fn a_part_marked_on_a_box_has_no_neck_and_the_box_stays() {
    let (mut scene, id) = scene_with(cuboid(Vec3::splat(4.0)), Transform::default());
    let mut tool = CutTool::default();
    let status = part_off_now(&mut tool, &mut scene, id, Vec3::new(0.0, 2.0, 2.0));
    assert_eq!(status, Status::Error(tr!("cut-no-neck")));
    assert_eq!(scene.objects().len(), 1);
}

#[test]
fn splitting_one_solid_leaves_it_alone() {
    let (mut scene, id) = scene_with(cuboid(Vec3::splat(4.0)), Transform::default());
    let status = split_now(&mut scene, id);
    assert!(!status.is_error());
    assert_eq!(scene.objects().len(), 1);
    assert_eq!(scene.objects()[0].id, id, "the model is the same one");
}

#[test]
fn a_scrap_hanging_beside_a_model_is_dropped_and_the_model_kept_as_one() {
    let mut model = cuboid(Vec3::splat(4.0));
    let scrap = cuboid(Vec3::splat(0.5));
    let offset = model.vertices.len() as u32;
    model.vertices.extend(
        scrap
            .vertices
            .iter()
            .map(|v| *v + Vec3::new(10.0, 0.0, 0.0)),
    );
    model.faces.extend(
        scrap
            .faces
            .iter()
            .map(|[a, b, c]| [a + offset, b + offset, c + offset]),
    );
    let (mut scene, id) = scene_with(model, Transform::default());
    let status = split_now(&mut scene, id);
    let Status::Noted(_, notes) = &status else {
        panic!("a split that dropped a scrap notes it, got {status:?}");
    };
    let [object] = scene.objects() else {
        panic!("the scrap is no part of its own");
    };
    assert_eq!(object.name.source, "cube", "the model keeps its name");
    assert!(object.name.roles.is_empty(), "and adds no step to it");
    assert!((signed_volume(&object.mesh) - 64.0).abs() < 1e-3);
    assert_eq!(notes, &[tr!("cut-split-dropped", count = 1)]);
}

#[test]
fn a_part_marked_on_a_mesh_since_replaced_marks_nothing() {
    let (mut scene, id) = scene_with(cuboid(Vec3::splat(4.0)), Transform::default());
    let mut tool = CutTool::default();
    let object = scene.get(id).expect("the model is on the plate");
    tool.mark_part(object, Vec3::new(0.0, 2.0, 2.0));
    assert!(tool.marked_on(object).is_some());
    let replaced = crate::scene::Shaped::of(Arc::new(cuboid(Vec3::splat(6.0))));
    let object = scene.get_mut(id).expect("the model is on the plate");
    object.reshape(replaced);
    assert_eq!(
        tool.marked_on(object),
        None,
        "the mark was on the mesh that went"
    );
}
