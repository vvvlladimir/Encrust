use core_geometry::{Vec3, cuboid};

use super::fixtures::{necked, scene_of, two_cubes};
use super::*;
use crate::cut::{CutMode, CutTool};

/// The Cut tool in hand in the Parts mode.
fn in_parts() -> CutTool {
    CutTool {
        mode: CutMode::Parts,
        in_hand: true,
        ..CutTool::default()
    }
}

/// Polls `tool` as the window's frames would until nothing is going.
fn settle(tool: &mut CutTool, scene: &mut Scene) -> Status {
    let mut status = Status::default();
    while tool.poll(scene, &mut status) {
        std::thread::yield_now();
    }
    status
}

/// Asks for `id` to be painted into parts and waits for it.
fn paint(tool: &mut CutTool, scene: &mut Scene, id: ObjectId) {
    let object = scene.get(id).expect("the body is on the plate");
    tool.parts.start_painting(object, tool.state.precision);
    settle(tool, scene);
}

#[test]
fn a_model_is_painted_only_once_asked() {
    let (mut scene, id) = scene_of(necked());
    let mut tool = in_parts();

    settle(&mut tool, &mut scene);
    let object = scene.get(id).expect("the body is on the plate");
    assert!(tool.parts.painting(object).is_none() && !tool.parts.is_painting(object));

    tool.parts.start_painting(object, tool.state.precision);
    assert!(tool.parts.is_painting(object));
    assert!(tool.parts.painting_counted().is_some(), "its card shows");
}

#[test]
fn a_painting_asked_for_lands_with_the_tool_put_away_and_goes_with_its_model() {
    let (mut scene, id) = scene_of(necked());
    let mut tool = in_parts();
    let object = scene.get(id).expect("the body is on the plate");
    tool.parts.start_painting(object, tool.state.precision);
    tool.in_hand = false;

    settle(&mut tool, &mut scene);
    let object = scene.get_mut(id).expect("the body is on the plate");
    assert!(tool.parts.painting(object).is_some());
    assert!(tool.parts.painting_counted().is_none(), "its card goes");

    object.transform.translation.x += 1.0;
    settle(&mut tool, &mut scene);
    assert!(tool.parts.painting.is_none(), "it was of the model before");
}

#[test]
fn a_painting_given_up_leaves_the_model_as_it_was_painted() {
    let (mut scene, id) = scene_of(necked());
    let mut tool = in_parts();
    let object = scene.get(id).expect("the body is on the plate");
    tool.parts.start_painting(object, tool.state.precision);
    tool.cancel_painting(&mut Status::default());
    settle(&mut tool, &mut scene);
    let object = scene.get(id).expect("the body is on the plate");
    assert!(tool.parts.painting(object).is_none(), "nothing was painted");

    paint(&mut tool, &mut scene, id);
    let middle = tool.state.precision;
    tool.state.precision = PartsPrecision::High;
    tool.poll(&mut scene, &mut Status::default());
    tool.cancel_painting(&mut Status::default());
    settle(&mut tool, &mut scene);

    assert_eq!(tool.state.precision, middle, "the precision goes back");
    let object = scene.get(id).expect("the body is on the plate");
    let painting = tool.parts.painting(object).expect("still painted");
    assert_eq!(painting.precision(), middle);
}

#[test]
fn a_necked_body_is_painted_and_cut_into_its_parts_at_the_neck() {
    let (mut scene, id) = scene_of(necked());
    let mut tool = in_parts();

    paint(&mut tool, &mut scene, id);
    let object = scene.get(id).expect("the body is on the plate");
    let painted = tool
        .parts
        .painting(object)
        .expect("the body is painted")
        .count();
    assert!(
        painted >= 2,
        "the drums are parts of their own, got {painted} parts"
    );
    assert!(!tool.parts.cuts.is_empty(), "a cut runs round the neck");

    tool.parts
        .start(&scene, id, tool.state.joints.clone())
        .expect("there are cuts to make");
    let status = settle(&mut tool, &mut scene);

    assert!(matches!(status, Status::Info(_)), "{status:?}");
    assert!(scene.get(id).is_none(), "the body is replaced");
    assert!(scene.objects().len() >= 2, "by its parts");
}

#[test]
fn another_precision_is_painted_off_the_drawing_thread_and_kept_to_go_back_to() {
    let (mut scene, id) = scene_of(necked());
    let mut tool = in_parts();
    paint(&mut tool, &mut scene, id);

    tool.state.precision = core_edit::PartsPrecision::High;
    settle(&mut tool, &mut scene);
    let object = scene.get(id).expect("the body is on the plate");
    let painting = tool.parts.painting(object).expect("painted");
    assert_eq!(painting.precision(), core_edit::PartsPrecision::High);

    tool.state.precision = core_edit::PartsPrecision::Middle;
    tool.poll(&mut scene, &mut Status::default());
    let object = scene.get(id).expect("the body is on the plate");
    let painting = tool.parts.painting(object).expect("painted");
    assert_eq!(
        painting.precision(),
        core_edit::PartsPrecision::Middle,
        "kept: painted at once"
    );
}

#[test]
fn removing_a_found_cut_merges_the_parts_it_ran_between() {
    let (mut scene, id) = scene_of(necked());
    let mut tool = in_parts();
    paint(&mut tool, &mut scene, id);
    let object = scene.get(id).expect("the body is on the plate");
    let before = tool.parts.painting(object).expect("painted").count();

    tool.parts.remove_cut(0);
    settle(&mut tool, &mut scene);

    let object = scene.get(id).expect("the body is on the plate");
    let after = tool.parts.painting(object).expect("painted").count();
    assert_eq!(after, before - 1, "two parts became one");
}

#[test]
fn bodies_no_part_of_which_borders_another_are_refused_before_the_cut() {
    let (mut scene, id) = scene_of(two_cubes());
    let mut tool = in_parts();
    paint(&mut tool, &mut scene, id);

    let refused = tool.parts.start(&scene, id, tool.state.joints.clone());

    assert_eq!(
        refused.map_err(|error| error.to_string()),
        Err(tr!("cut-parts-no-cuts"))
    );
    assert!(!tool.is_busy());
}

#[test]
fn a_cut_drawn_round_a_cube_takes_off_what_it_goes_round() {
    let (mut scene, id) = scene_of(cuboid(Vec3::ZERO, Vec3::splat(10.0)));
    let mut tool = in_parts();
    tool.parts.step = PartsStep::Cuts;
    paint(&mut tool, &mut scene, id);
    tool.parts.cuts.drawing = true;
    let object = scene.get(id).expect("the cube is on the plate");
    for corner in [[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]] {
        let point = Vec3::new(corner[0], corner[1], 7.0);
        tool.line.add(object, point, Vec3::NEG_Z);
    }
    assert!(tool.line.close());
    settle(&mut tool, &mut scene);
    assert_eq!(tool.parts.cuts.drawn_count(), 1, "the loop became a cut");
    assert!(tool.line.is_empty(), "and left the line clear");

    tool.parts
        .start(&scene, id, tool.state.joints.clone())
        .expect("one cut to make");
    let status = settle(&mut tool, &mut scene);

    assert!(matches!(status, Status::Info(_)), "{status:?}");
    assert_eq!(scene.objects().len(), 2, "the top and the rest");
}

#[test]
fn a_stroke_with_no_part_picked_paints_with_the_part_it_starts_on() {
    let (mut scene, id) = scene_of(two_cubes());
    let mut tool = in_parts();
    paint(&mut tool, &mut scene, id);
    let parts = &mut tool.parts;
    let start = Vec3::new(10.0, 10.0, 10.0);

    assert!(parts.active.is_none(), "nothing is picked in the list");
    assert!(
        !parts.brush(start, 1.0, false, false),
        "a stroke going paints with no part"
    );
    parts.brush(start, 1.0, false, true);

    let object = scene.objects().first().expect("the cubes are on the plate");
    let first = (parts.painting(object)).and_then(|painting| painting.part_at(start));
    assert_eq!(parts.active, first, "the first cube's part is taken");
    assert!(parts.brush(Vec3::new(20.0, 0.0, 0.0), 1.0, false, false));
}

#[test]
fn parts_left_where_they_were_cut_do_not_meet_until_one_is_moved() {
    use crate::meeting::Meeting;

    let (mut scene, id) = scene_of(necked());
    let mut tool = in_parts();
    paint(&mut tool, &mut scene, id);
    (tool.parts.start(&scene, id, tool.state.joints.clone())).expect("there are cuts to make");
    settle(&mut tool, &mut scene);

    let mut meeting = Meeting::default();
    meeting.settle(&scene);
    assert!(scene.objects().len() >= 2, "cut into parts");
    assert_eq!(meeting.pairs(&scene).len(), 0, "what they share is the cut");

    let part = &mut scene.objects_mut()[0];
    let inward = if part.center_of_mass.x < 18.0 {
        1.0
    } else {
        -1.0
    };
    part.transform.translation.x += inward;
    meeting.settle(&scene);
    assert!(
        !meeting.pairs(&scene).is_empty(),
        "pushed 1 mm into the rest"
    );
}
