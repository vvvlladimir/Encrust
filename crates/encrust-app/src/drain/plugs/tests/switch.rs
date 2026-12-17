use super::*;

/// Drills a hole at `x` as the Drain tool does with plugs `on` or off.
fn drill_with_plugs(scene: &mut Scene, id: ObjectId, tool: &DrainTool, x: Scalar, on: bool) {
    drill(scene, id, tool, &[x]);
    plug_last(scene.get_mut(id).expect("the block"), on);
}

#[test]
fn plugs_off_leave_new_holes_bare_and_keep_the_plugs_laid() {
    let (mut scene, id, mut tool) = a_block_with_holes(&[3.0]);
    let mut status = Status::default();
    lay(&mut tool, &mut scene, &mut status);
    let first = plugs_of(&scene, id)[0].id;

    drill_with_plugs(&mut scene, id, &tool, 7.0, false);
    lay(&mut tool, &mut scene, &mut status);
    let plugs: Vec<ObjectId> = plugs_of(&scene, id).iter().map(|plug| plug.id).collect();
    assert_eq!(
        plugs,
        [first],
        "the plug laid stays and the new hole gets none"
    );

    drill_with_plugs(&mut scene, id, &tool, 5.0, true);
    lay(&mut tool, &mut scene, &mut status);
    assert_eq!(
        plugs_of(&scene, id).len(),
        2,
        "a hole drilled with plugs on gets one, the bare one stays bare"
    );
}

#[test]
fn a_gap_changed_cuts_again_only_the_plugs_there_are() {
    let (mut scene, id, mut tool) = a_block_with_holes(&[3.0]);
    let mut status = Status::default();
    lay(&mut tool, &mut scene, &mut status);
    drill_with_plugs(&mut scene, id, &tool, 7.0, false);
    lay(&mut tool, &mut scene, &mut status);

    tool.state.plug_gap_mm = 0.3;
    lay(&mut tool, &mut scene, &mut status);
    assert_eq!(plugs_of(&scene, id).len(), 1, "the bare hole stays bare");
}

#[test]
fn a_hole_a_recipe_drills_while_plugs_are_off_still_gets_a_plug() {
    let (mut scene, id, mut tool) = a_block_with_holes(&[3.0]);
    let mut status = Status::default();
    lay(&mut tool, &mut scene, &mut status);

    tool.state.plugs = false;
    let block = scene.get_mut(id).expect("the block");
    crate::drain::drill_at_fractions(block, &[[0.7, 0.5, 1.0]], tool.size());
    lay(&mut tool, &mut scene, &mut status);
    assert_eq!(
        plugs_of(&scene, id).len(),
        2,
        "the switch decides only for the holes the Drain tool drills"
    );
}

#[test]
fn holes_a_recipe_leaves_unplugged_stay_bare_when_the_gap_changes() {
    let (mut scene, id, mut tool) = a_block_with_holes(&[3.0]);
    let mut status = Status::default();
    lay(&mut tool, &mut scene, &mut status);

    drill(&mut scene, id, &tool, &[7.0]);
    tool.leave_unplugged(&mut scene, id, 0.0);
    tool.state.plug_gap_mm = 0.3;
    lay(&mut tool, &mut scene, &mut status);
    assert_eq!(
        plugs_of(&scene, id).len(),
        1,
        "the recipe asked for no plug on its hole"
    );
}

/// `scene` written as a project and read back into an empty window, as Save then Open do.
fn reopened(scene: &Scene) -> Scene {
    use crate::project::state::{Captured, CapturedMut, apply, capture};
    let (slicing, tools) = (
        crate::slicing::Slicing::default(),
        crate::state::Tools::default(),
    );
    let project = capture(Captured {
        scene,
        slicing: &slicing,
        tools: &tools,
    });
    let mut bytes = std::io::Cursor::new(Vec::new());
    core_engine::project::write_to(&mut bytes, &project).expect("a project in memory writes");
    bytes.set_position(0);
    let read = core_engine::project::read_from(bytes).expect("what was just written reads");
    let mut back = Scene::default();
    apply(
        read,
        CapturedMut {
            scene: &mut back,
            slicing: &mut crate::slicing::Slicing::default(),
            tools: &mut crate::state::Tools::default(),
        },
    );
    back
}

#[test]
fn a_bare_hole_stays_bare_after_the_project_is_saved_and_opened() {
    let (mut scene, id, mut tool) = a_block_with_holes(&[3.0]);
    let mut status = Status::default();
    lay(&mut tool, &mut scene, &mut status);
    drill_with_plugs(&mut scene, id, &tool, 7.0, false);
    lay(&mut tool, &mut scene, &mut status);

    let mut back = reopened(&scene);
    let id = back.objects()[0].id;
    lay(&mut tool, &mut back, &mut status);
    tool.state.plug_gap_mm = 0.3;
    lay(&mut tool, &mut back, &mut status);
    assert_eq!(
        plugs_of(&back, id).len(),
        1,
        "the hole drilled without a plug is still without one"
    );
}

#[test]
fn a_copy_leaves_bare_the_holes_its_original_left_bare() {
    let (mut scene, id, mut tool) = a_block_with_holes(&[3.0]);
    let mut status = Status::default();
    lay(&mut tool, &mut scene, &mut status);
    drill_with_plugs(&mut scene, id, &tool, 7.0, false);
    lay(&mut tool, &mut scene, &mut status);

    let copy = (scene.duplicate(id, Vec3::new(30.0, 0.0, 0.0))).expect("the block copies");
    lay(&mut tool, &mut scene, &mut status);
    assert_eq!(
        plugs_of(&scene, copy).len(),
        1,
        "the copy plugs only the hole its original plugged"
    );
}
