use std::sync::Arc;

use core_geometry::{Bvh, Transform, Vec3, cuboid, diagnose};
use core_volume::HoleSize;

use super::Drilling;
use crate::scene::fixtures::drained;
use crate::scene::{ImportSummary, Imported, ObjectId, Scene};
use crate::status::Status;

/// A 10 mm block on the plate with a hole of `size` into the middle of its top.
pub fn a_block_drilled_by(size: HoleSize) -> (Scene, ObjectId) {
    let mesh = cuboid(Vec3::ZERO, Vec3::splat(10.0));
    let mut scene = Scene::default();
    let id = scene.insert(Imported::new(
        "block".to_owned(),
        Arc::new(mesh.clone()),
        Transform::default(),
        ImportSummary::made(diagnose(&mesh)),
    ));
    let object = scene.get_mut(id).expect("the block is on the plate");
    let bvh = Bvh::build(&mesh);
    let at = Vec3::new(5.0, 5.0, 10.0);
    drained(
        &mut object.hollow,
        (&mesh, &bvh, Transform::default()),
        (at, Vec3::Z),
        size,
    );
    (scene, id)
}

/// Runs frames until no cut is being taken out, as the frames after an edit do.
pub fn settle(drilling: &mut Drilling, scene: &mut Scene, status: &mut Status) {
    for _ in 0..10_000 {
        drilling.start(scene, true);
        if !drilling.poll(scene, status) {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    panic!("the cuts were still being taken out after ten seconds");
}
