//! Bodies the Parts mode's tests paint and cut.

use std::sync::Arc;

use core_geometry::{Mesh, Vec2, Vec3, cuboid, revolve, turns};

use crate::job::{Paintable, paintable_of};
use crate::scene::{ImportSummary, Imported, ObjectId, Scene};

/// Two balls 16 mm across, flattened 4 mm across where they end, along X from the origin and
/// joined by a neck 4 mm across and 4 mm long: one closed shell, a ring every half millimetre.
pub fn necked() -> Mesh {
    let radius = |x: f32| match x {
        _ if x <= 16.0 => (64.0 - (x - 8.0).powi(2)).max(0.0).sqrt().max(2.0),
        _ if x < 20.0 => 2.0,
        _ => (64.0 - (x - 28.0).powi(2)).max(0.0).sqrt().max(2.0),
    };
    let rings: Vec<(f32, f32)> = (0..=72)
        .map(|step| step as f32 / 2.0)
        .map(|x| (x, radius(x)))
        .collect();
    let circle: Vec<Vec2> = turns(48).collect();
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
    paintable_of(ObjectId(1), mesh.clone(), core_volume::Cancel::never())
        .expect("a body has faces to paint")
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
