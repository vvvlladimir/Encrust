//! What of a joint fits, read before the cut and noted after it.

use super::*;

/// The tool in hand, set to a magnet `diameter_mm` wide across the middle of a 10 mm cube.
fn magnet_tool(diameter_mm: f32) -> CutTool {
    let mut tool = at(Axis::Z, 5.0, Keep::Both);
    tool.in_hand = true;
    tool.state.joints.kind = Some(JointKind::Magnets);
    tool.state.joints.magnets.per_piece = 1;
    tool.state.joints.magnets.diameter_mm = diameter_mm;
    tool
}

fn read(tool: &mut CutTool, scene: &mut Scene) {
    let mut status = Status::default();
    while tool.poll(scene, &mut status) {
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
}

#[test]
fn what_fits_is_read_before_the_cut_and_again_as_a_size_changes() {
    let (mut scene, id) = scene_with(cuboid(Vec3::splat(10.0)), Transform::default());
    scene.select(Some(id));
    let mut tool = magnet_tool(20.0);
    read(&mut tool, &mut scene);
    let Some(FitRead::Fits(shown)) = tool.fit().cloned() else {
        panic!("a cube cut across is read");
    };
    assert_eq!(shown.fit.placed, 0);
    assert!(shown.stands.is_none() && shown.refused.is_some());

    for most in &shown.fit.most {
        *most.size.held(&mut tool.state.joints) = most.mm;
    }
    read(&mut tool, &mut scene);
    let Some(FitRead::Fits(again)) = tool.fit() else {
        panic!("and read again");
    };
    assert_eq!(again.fit.placed, 1, "what was offered fits");
    assert!(again.stands.is_some() && again.refused.is_none());
    assert!(
        Arc::ptr_eq(&shown.held, &again.held),
        "the cut is not made again for another joint on it"
    );
    assert_eq!(scene.objects().len(), 1, "and the model is not cut");
}

#[test]
fn what_fits_is_forgotten_with_the_joint_or_the_tool_put_away() {
    let (mut scene, id) = scene_with(cuboid(Vec3::splat(10.0)), Transform::default());
    scene.select(Some(id));
    let mut tool = magnet_tool(3.0);
    read(&mut tool, &mut scene);
    assert!(tool.fit().is_some());
    tool.in_hand = false;
    read(&mut tool, &mut scene);
    assert!(tool.fit().is_none(), "another tool is in hand");

    tool.in_hand = true;
    tool.state.keep = Keep::Above;
    read(&mut tool, &mut scene);
    assert!(tool.fit().is_none(), "a half alone has nothing to join");
}

#[test]
fn a_moved_plane_is_read_anew() {
    let (mut scene, id) = scene_with(cuboid(Vec3::splat(10.0)), Transform::default());
    scene.select(Some(id));
    let mut tool = magnet_tool(3.0);
    read(&mut tool, &mut scene);
    tool.state.height_mm = 9.5;
    read(&mut tool, &mut scene);
    let Some(FitRead::Fits(shown)) = tool.fit() else {
        panic!("the plane still crosses the cube");
    };
    assert_eq!(shown.fit.placed, 0, "half a millimetre holds no magnet");
}

#[test]
fn a_seam_that_comes_apart_no_one_way_is_said_before_the_cut() {
    let (mut scene, id) = scene_with(cuboid(Vec3::splat(10.0)), Transform::default());
    scene.select(Some(id));
    let mut tool = magnet_tool(3.0);
    tool.mode = CutMode::Line;
    // Strokes every way along x and y: no way across has the line all ahead of it.
    let line = [
        (-1.0, 5.0),
        (4.0, 5.0),
        (4.0, 2.0),
        (8.0, 2.0),
        (8.0, 8.0),
        (6.0, 8.0),
        (6.0, 11.0),
    ];
    for (x, y) in line {
        let object = scene.get(id).expect("the cube is on the plate");
        tool.line.add(object, Vec3::new(x, y, 10.0), Vec3::NEG_Z);
    }
    read(&mut tool, &mut scene);
    assert!(
        matches!(
            tool.fit(),
            Some(FitRead::Unjoined(core_joint::JointError::NotRelief))
        ),
        "got {:?}",
        tool.fit()
    );
}

#[test]
fn a_joint_built_smaller_is_noted_after_the_cut() {
    let (mut scene, id) = scene_with(cuboid(Vec3::splat(10.0)), Transform::default());
    let mut tool = at(Axis::Z, 5.0, Keep::Both);
    tool.state.joints.kind = Some(JointKind::Key);
    tool.state.joints.key.width_mm = 10.0;
    let Status::Noted(_, notes) = cut_now(tool, &mut scene, id) else {
        panic!("the cut has something to note");
    };
    let width = crate::cut::joint_notes::size_label(core_joint::Size::KeyWidth);
    assert!(
        notes.iter().any(|note| note.starts_with(&width)),
        "the narrower key is named: {notes:?}"
    );
}
