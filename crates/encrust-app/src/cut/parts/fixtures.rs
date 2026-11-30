//! Bodies the Parts mode's tests paint and cut.

use std::sync::Arc;

use core_geometry::{Mesh, Vec2, Vec3, cuboid, revolve, turns};

use crate::job::{Paintable, paintable_of};
use crate::scene::{ImportSummary, Imported, ObjectId, Scene};

/// Two drums 16 mm across and 12 mm long, along X from the origin, joined by a neck 4 mm across:
/// one closed shell, a ring a millimetre as a sculpt's faces run.
pub fn necked() -> Mesh {
    let rings: Vec<(f32, f32)> = (0..=30)
        .map(|mm| (mm as f32, if (13..=17).contains(&mm) { 2.0 } else { 8.0 }))
        .collect();
    let circle: Vec<Vec2> = turns(32).collect();
    revolve(Vec3::new(0.0, 0.0, 8.0), Vec3::X, &rings, &circle)
}

/// Two 10 mm cubes 10 mm apart along X, as one mesh.
pub fn two_cubes() -> Mesh {
    let mut mesh = cuboid(Vec3::ZERO, Vec3::splat(10.0));
    mesh.append(&cuboid(
        Vec3::new(20.0, 0.0, 0.0),
        Vec3::new(30.0, 10.0, 10.0),
    ));
    mesh
}

pub fn paintable(mesh: &Mesh) -> Paintable {
    paintable_of(mesh.clone()).expect("a body has faces to paint")
}

/// A scene holding `mesh` where it was made, selected.
pub fn scene_of(mesh: Mesh) -> (Scene, ObjectId) {
    let mesh = Arc::new(mesh);
    let mut scene = Scene::default();
    let id = scene.insert(Imported::new(
        "figure".to_owned(),
        Arc::clone(&mesh),
        core_geometry::Transform::default(),
        ImportSummary::made(core_geometry::diagnose(&mesh)),
    ));
    scene.select(Some(id));
    (scene, id)
}
