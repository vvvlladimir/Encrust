//! Pieces of a model that stood on a raft, which come down off it as the supports go.

use super::*;

const LIFT_MM: Scalar = 5.0;
const RAFT_MM: Scalar = 2.0;

/// `mesh` standing 5 mm over a 2 mm raft.
fn on_a_raft(mesh: Mesh) -> (Scene, ObjectId) {
    let up = Transform::from_translation(Vec3::Z * (LIFT_MM + RAFT_MM));
    let (mut scene, id) = scene_with(mesh, up);
    let object = scene.get_mut(id).expect("the model is on the plate");
    object.supports.set_raft_lift_mm(RAFT_MM);
    (scene, id)
}

fn lowest_mm(scene: &Scene) -> Vec<Scalar> {
    (scene.objects().iter())
        .map(|object| object.world_bounds().expect("a piece has faces").mins.z)
        .collect()
}

#[test]
fn halves_of_a_model_on_a_raft_come_down_by_its_thickness() {
    let (mut scene, id) = on_a_raft(cuboid(Vec3::splat(10.0)));

    let status = cut_now(at(Axis::X, 0.0, Keep::Both), &mut scene, id);

    assert!(!status.is_error(), "got {status:?}");
    let lowest = lowest_mm(&scene);
    assert_eq!(lowest.len(), 2);
    assert!(
        lowest.iter().all(|z| (z - LIFT_MM).abs() < 1e-4),
        "each half stands at the 5 mm lift, off the raft, got {lowest:?}"
    );
}

#[test]
fn bodies_split_from_a_model_on_a_raft_come_down_by_its_thickness() {
    let mut both = cuboid(Vec3::splat(4.0));
    both.append(&core_geometry::cuboid(
        Vec3::new(20.0, 0.0, 0.0),
        Vec3::new(24.0, 4.0, 4.0),
    ));
    let (mut scene, id) = on_a_raft(both);

    let status = split_now(&mut scene, id);

    assert!(!status.is_error(), "got {status:?}");
    let lowest = lowest_mm(&scene);
    assert_eq!(lowest.len(), 2);
    assert!(
        lowest.iter().all(|z| (z - LIFT_MM).abs() < 1e-4),
        "each body stands at the 5 mm lift, off the raft, got {lowest:?}"
    );
}

#[test]
fn halves_of_a_model_lowered_into_its_raft_come_down_together() {
    let (mut scene, id) = on_a_raft(cuboid(Vec3::splat(10.0)));
    let object = scene.get_mut(id).expect("the model is on the plate");
    object.transform.translation.z -= LIFT_MM + 1.5;
    let bounds = object.world_bounds().expect("a cube has faces");
    let middle_mm = (bounds.mins.z + bounds.maxs.z) / 2.0;

    let status = cut_now(at(Axis::Z, middle_mm, Keep::Both), &mut scene, id);

    assert!(!status.is_error(), "got {status:?}");
    let mut lowest = lowest_mm(&scene);
    lowest.sort_by(f32::total_cmp);
    let cut_mm = middle_mm - bounds.mins.z;
    assert_eq!(lowest.len(), 2);
    assert!(
        lowest[0].abs() < 1e-4 && (lowest[1] - cut_mm).abs() < 1e-4,
        "the lower half on the plate and the upper right on it at {cut_mm}, got {lowest:?}"
    );
}
