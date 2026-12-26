//! Bodies the Parts mode's tests paint and cut.

use std::sync::Arc;

use core_geometry::{Mesh, Vec2, Vec3, cuboid, revolve, roughened, turns};
use core_joint::JointKind;

use super::PartsStep;
use crate::cut::{CutMode, CutTool};
use crate::job::{Paintable, paintable_of};
use crate::scene::{ImportSummary, Imported, ObjectId, Scene};
use crate::status::Status;

/// Two balls 16 mm across along X from the origin, joined by a neck 6 mm across from x = 15.5
/// to 20.5: a ring every half millimetre, roughened as a sculpt's so no ulp decides its paint.
pub fn necked() -> Mesh {
    let radius = |x: f32| match x {
        _ if x <= 16.0 => (64.0 - (x - 8.0).powi(2))
            .max(0.0)
            .sqrt()
            .max(NECK_RADIUS_MM),
        _ if x < 20.0 => NECK_RADIUS_MM,
        _ => (64.0 - (x - 28.0).powi(2))
            .max(0.0)
            .sqrt()
            .max(NECK_RADIUS_MM),
    };
    let rings: Vec<(f32, f32)> = (0..=72)
        .map(|step| step as f32 / 2.0)
        .map(|x| (x, radius(x)))
        .collect();
    let circle: Vec<Vec2> = turns(48).collect();
    roughened(
        revolve(Vec3::new(0.0, 0.0, 8.0), Vec3::X, &rings, &circle),
        0.05,
        1,
    )
}

/// The neck's radius: wide enough that its painted border is a loop a joint fits.
pub const NECK_RADIUS_MM: f32 = 3.0;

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

/// The Cut tool in hand in the Parts mode.
pub fn in_parts() -> CutTool {
    CutTool {
        mode: CutMode::Parts,
        in_hand: true,
        ..CutTool::default()
    }
}

/// Polls `tool` as the window's frames would until nothing is going.
pub fn settle(tool: &mut CutTool, scene: &mut Scene) -> Status {
    let mut status = Status::default();
    while tool.poll(scene, &mut status) {
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    status
}

/// The necked body painted into parts, at the Parts step: no cut's joint is read yet.
pub fn painted() -> (CutTool, Scene, ObjectId) {
    let (mut scene, id) = scene_of(necked());
    let mut tool = in_parts();
    let object = scene.get(id).expect("the body is on the plate");
    tool.parts.start_painting(object, tool.state.precision);
    tool.parts.step = PartsStep::Parts;
    settle(&mut tool, &mut scene);
    (tool, scene, id)
}

/// The same at the Joints step with dowels asked, and read, which is seconds of a test.
pub fn at_joints() -> (CutTool, Scene, ObjectId) {
    let (mut tool, mut scene, id) = painted();
    tool.state.joints.kind = Some(JointKind::Dowels);
    tool.parts.step = PartsStep::Joints;
    settle(&mut tool, &mut scene);
    (tool, scene, id)
}
