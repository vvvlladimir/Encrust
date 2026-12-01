use core_geometry::{Transform, cuboid};

use core_joint::Refusal;

use super::*;
use crate::cut::tests::scene_with;
use crate::scene::{ObjectId, Scene};
use crate::status::Status;

/// A 20 mm cube on the plate, picked, and the tool in hand set to cut it across its middle and
/// join it by `kind`.
fn cube_and_tool(kind: JointKind) -> (Scene, ObjectId, CutTool) {
    let cube = cuboid(Vec3::ZERO, Vec3::splat(20.0));
    let (mut scene, id) = scene_with(cube, Transform::default());
    scene.select(Some(id));
    let mut tool = CutTool {
        in_hand: true,
        ..CutTool::default()
    };
    tool.state.height_mm = 10.0;
    tool.state.joints.kind = Some(kind);
    (scene, id, tool)
}

fn read(tool: &mut CutTool, scene: &mut Scene) {
    let mut status = Status::default();
    while tool.poll(scene, &mut status) {
        std::thread::yield_now();
    }
}

fn refusals(tool: &CutTool) -> Vec<Option<Refusal>> {
    let spots = tool.spots_read(2).expect("both are read");
    spots.iter().map(|spot| spot.refused).collect()
}

fn down(x: f32, y: f32) -> Ray {
    Ray::new(Vec3::new(x, y, 100.0), Vec3::NEG_Z)
}

#[test]
fn placing_by_hand_starts_where_the_fixings_were_spread() {
    let (mut scene, id, mut tool) = cube_and_tool(JointKind::Pins);
    read(&mut tool, &mut scene);
    let Some(FitRead::Fits(shown)) = tool.fit().cloned() else {
        panic!("a cube cut across is read");
    };
    let object = scene.get(id).expect("the cube is on the plate");
    tool.placing.start(object, Some(&shown.fit));
    let at = tool.joints_for(object).at;
    assert_eq!(at.len(), shown.fit.placed);
    for (at, spot) in at.iter().zip(&shown.fit.spots) {
        assert!(at.distance(spot.at_mm) < 1e-3, "{at} against {spot:?}");
    }
}

#[test]
fn a_fixing_put_down_on_the_seam_is_read_and_one_that_does_not_fit_says_why() {
    let (mut scene, id, mut tool) = cube_and_tool(JointKind::Pins);
    read(&mut tool, &mut scene);
    tool.placing.by_hand = true;
    for (x, y) in [(10.0, 10.0), (0.4, 10.0)] {
        let point = tool.seam_under(&down(x, y)).expect("the seam is under it");
        let object = scene.get(id).expect("the cube is on the plate");
        tool.placing.add(object, point);
    }
    read(&mut tool, &mut scene);
    assert_eq!(refusals(&tool), [None, Some(Refusal::AtEdge)]);

    let object = scene.get(id).expect("the cube is on the plate");
    tool.placing.move_to(1, object, Vec3::new(4.0, 4.0, 10.0));
    read(&mut tool, &mut scene);
    assert_eq!(refusals(&tool), [None, None], "carried off the edge");
    assert_eq!(tool.seam_under(&down(50.0, 10.0)), None);
}

#[test]
fn the_last_fixing_taken_away_spreads_them_again() {
    let (scene, id, mut tool) = cube_and_tool(JointKind::Pins);
    let object = scene.get(id).expect("the cube is on the plate");
    tool.placing.by_hand = true;
    tool.placing.add(object, Vec3::new(10.0, 10.0, 10.0));
    assert!(tool.places());
    tool.placing.remove(0);
    assert!(!tool.places());
    assert!(tool.joints_for(object).at.is_empty());
}

#[test]
fn a_key_and_parts_are_not_placed_by_hand() {
    let (scene, id, mut tool) = cube_and_tool(JointKind::Pins);
    let object = scene.get(id).expect("the cube is on the plate");
    tool.placing.by_hand = true;
    tool.placing.add(object, Vec3::new(10.0, 10.0, 10.0));
    tool.state.joints.kind = Some(JointKind::Key);
    assert!(tool.joints_for(object).at.is_empty());
    tool.state.joints.kind = Some(JointKind::Pins);
    tool.mode = CutMode::Parts;
    assert!(!tool.may_place());
}

#[test]
fn a_joint_is_asked_for_the_resin_in_hand() {
    let (scene, id, mut tool) = cube_and_tool(JointKind::Pins);
    tool.drift.fit_mm = 0.05;
    let object = scene.get(id).expect("the cube is on the plate");
    assert!((tool.joints_for(object).drift.fit_mm - 0.05).abs() < 1e-6);
    assert_eq!(
        tool.state.joints.drift,
        Drift::default(),
        "and not kept with the settings"
    );
}

#[test]
fn a_fit_gauge_is_built_off_the_drawing_thread_and_handed_over_once() {
    let (mut scene, _, mut tool) = cube_and_tool(JointKind::Pins);
    tool.start_gauge(tool.joints());
    let mut status = Status::default();
    let bytes = loop {
        tool.poll(&mut scene, &mut status);
        if let Some(bytes) = tool.take_gauge(&mut status) {
            break bytes;
        }
        std::thread::yield_now();
    };
    assert!(bytes.len() > 84, "an STL with faces in it");
    assert!(!tool.builds_gauge());
}

#[test]
fn a_joint_that_cannot_be_built_has_no_gauge_and_says_why() {
    let (_, _, mut tool) = cube_and_tool(JointKind::Frustum);
    tool.state.joints.frustum.taper_deg = 45.0;
    tool.state.joints.frustum.pegs.length_mm = 20.0;
    tool.start_gauge(tool.joints());
    let mut status = Status::default();
    while tool.builds_gauge() {
        assert!(tool.take_gauge(&mut status).is_none());
        std::thread::yield_now();
    }
    assert!(matches!(status, Status::Error(_)));
}
