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
    let object = scene.get(id).expect("the body is on the plate");
    tool.set_precision(object, PartsPrecision::High);
    tool.poll(&mut scene, &mut Status::default());
    tool.cancel_painting(&mut Status::default());
    settle(&mut tool, &mut scene);

    assert_eq!(tool.state.precision, middle, "the precision stands");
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

    let object = scene.get(id).expect("the body is on the plate");
    tool.set_precision(object, PartsPrecision::High);
    settle(&mut tool, &mut scene);
    let object = scene.get(id).expect("the body is on the plate");
    let painting = tool.parts.painting(object).expect("painted");
    assert_eq!(painting.precision(), core_edit::PartsPrecision::High);

    assert_eq!(tool.state.precision, PartsPrecision::High, "the tool's too");
    tool.set_precision(object, PartsPrecision::Middle);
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
        tool.parts.line.add(object, point, Vec3::NEG_Z);
    }
    assert!(tool.parts.line.close());
    settle(&mut tool, &mut scene);
    assert_eq!(tool.parts.cuts.drawn_count(), 1, "the loop became a cut");
    assert!(tool.parts.line.is_empty(), "and left the line clear");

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

#[test]
fn a_line_drawn_in_the_line_mode_stays_there_and_is_no_cut_of_the_parts() {
    let (mut scene, id) = scene_of(cuboid(Vec3::ZERO, Vec3::splat(10.0)));
    let mut tool = in_parts();
    let object = scene.get(id).expect("the cube is on the plate");
    for corner in [[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]] {
        let point = Vec3::new(corner[0], corner[1], 7.0);
        tool.line.add(object, point, Vec3::NEG_Z);
    }
    assert!(tool.line.close());
    tool.parts.step = PartsStep::Cuts;
    paint(&mut tool, &mut scene, id);
    tool.parts.cuts.drawing = true;

    settle(&mut tool, &mut scene);

    assert_eq!(tool.parts.cuts.drawn_count(), 0, "nothing was drawn here");
    assert!(tool.line_in_hand().is_empty(), "nor is its line shown");
    assert!(tool.line.is_closed(), "the Line mode keeps it");
}

#[test]
fn a_found_cut_runs_round_the_neck_on_its_surface_and_again_once_a_point_moves() {
    let (mut scene, id) = scene_of(necked());
    let mut tool = in_parts();
    paint(&mut tool, &mut scene, id);
    let points = |tool: &CutTool| tool.parts.cuts.get(0).expect("a cut").points().len();
    let drawn = |tool: &CutTool| -> Vec<[Vec3; 2]> {
        (tool.parts.cuts.get(0).expect("a cut").pieces()).collect()
    };
    let on_surface = |scene: &Scene, [from, to]: [Vec3; 2]| {
        let middle = (from + to) / 2.0;
        let on = scene.get(id).expect("the body is on the plate");
        let off_mm = (on.bvh.closest(middle)).map(|at| at.point.distance(middle));
        off_mm.is_some_and(|off| off < 1e-3)
    };
    let walked = drawn(&tool);
    assert!(walked.len() > points(&tool), "through the edges it crosses");
    assert!(
        walked.iter().all(|piece| on_surface(&scene, *piece)),
        "0 mm off"
    );
    assert_eq!(walked[0][0], walked[walked.len() - 1][1], "closed");

    let at = walked[0][0] + Vec3::X * 0.2;
    tool.parts.cuts.held = Some(0);
    tool.parts.cuts.move_point((0, 0), at);
    let carried = drawn(&tool);
    let kept = carried
        .iter()
        .filter(|piece| walked.contains(piece))
        .count();
    assert_eq!(
        kept + 2,
        carried.len(),
        "as found but for the two runs beside the point, straight while carried"
    );
    tool.parts.cuts.held = None;
    settle(&mut tool, &mut scene);
    let let_go = drawn(&tool);
    assert!(let_go.len() > carried.len(), "walked once let go");
    assert!(let_go.iter().all(|piece| on_surface(&scene, *piece)));
}

/// The parts of the faces whose middle `is` true of, plate coordinates.
fn parts_where(tool: &CutTool, scene: &Scene, is: impl Fn(Vec3) -> bool) -> Vec<u32> {
    let object = scene.objects().first().expect("the body is on the plate");
    let painting = tool.parts.painting(object).expect("painted");
    let mesh = &painting.paintable.mesh;
    let middle = |face: &[u32; 3]| {
        let [a, b, c] = face.map(|corner| mesh.vertices[corner as usize]);
        (a + b + c) / 3.0
    };
    let faces = mesh.faces.iter().zip(painting.part_of_face());
    let mut parts: Vec<u32> = (faces.filter(|(face, _)| is(middle(face))))
        .map(|(_, part)| *part)
        .collect();
    parts.sort_unstable();
    parts.dedup();
    parts
}

#[test]
fn the_paint_follows_a_cut_moved_and_the_cut_stays_where_it_was_put() {
    let (mut scene, id) = scene_of(necked());
    let mut tool = in_parts();
    paint(&mut tool, &mut scene, id);
    // Each ball is found in two halves: one part a ball leaves the cut at the neck alone.
    for _ in 0..2 {
        tool.parts.remove_cut(0);
        settle(&mut tool, &mut scene);
    }
    assert_eq!(tool.parts.cuts.len(), 1, "the neck's");
    let [ball, other] =
        [4.0, 32.0].map(|x| parts_where(&tool, &scene, |at| (at.x - x).abs() < 1.0));
    let ring = tool.parts.cuts.get(0).expect("a cut").clone();
    assert!(
        ring.points().iter().all(|at| (at.x - 16.0).abs() < 1e-3),
        "at the neck's end"
    );
    for (point, was) in ring.points().iter().enumerate() {
        let round = Vec3::new(0.0, was.y, was.z - 8.0).normalize() * 2.0;
        let at = Vec3::new(18.25, round.y, 8.0 + round.z);
        tool.parts.cuts.move_point((0, point), at);
    }
    let put = tool.parts.cuts.get(0).expect("a cut").points().to_vec();

    settle(&mut tool, &mut scene);

    // A ring of faces, 0.5 mm along, is crossed and may go to either side.
    let before = parts_where(&tool, &scene, |at| at.x < 17.5);
    assert_eq!(before, ball, "what the line passed over changes part");
    let beyond = parts_where(&tool, &scene, |at| at.x > 19.0);
    assert_eq!(beyond, other, "and nothing past it does");
    let cut = tool.parts.cuts.get(0).expect("a cut");
    assert_eq!(cut.points(), put, "not found again along the paint");
    assert_eq!(cut.parts, ring.parts);
}

#[test]
fn a_cut_keeps_the_points_a_loop_needs() {
    let (mut scene, id) = scene_of(necked());
    let mut tool = in_parts();
    paint(&mut tool, &mut scene, id);
    let count = tool.parts.cuts.get(0).expect("a cut").points().len();
    for _ in 0..count {
        tool.parts.cuts.remove_point((0, 0));
    }
    let left = tool.parts.cuts.get(0).expect("a cut").points().len();
    assert_eq!(left, crate::cut::CLOSED_POINTS);
}

#[test]
fn a_point_put_down_on_a_cut_leaves_the_paint_and_stays_once_the_loops_are_found() {
    let (mut scene, id) = scene_of(necked());
    let mut tool = in_parts();
    paint(&mut tool, &mut scene, id);
    let painted = |tool: &CutTool, scene: &Scene| {
        let object = scene.get(id).expect("the body is on the plate");
        tool.parts.painting(object).expect("painted").painted()
    };
    let before = painted(&tool, &scene);
    let cut = tool.parts.cuts.get(0).expect("a cut").clone();
    let [from, to] = cut.pieces().next().expect("a piece");
    tool.parts.cuts.insert_point(0, 0, (from + to) / 2.0);
    settle(&mut tool, &mut scene);

    assert_eq!(painted(&tool, &scene), before, "it runs as it did");
    let after = tool.parts.cuts.get(0).expect("a cut");
    assert_eq!(after.points().len(), cut.points().len() + 1);
    assert_eq!(after.points()[1], (from + to) / 2.0);
}

#[test]
fn parts_ticked_with_nothing_painted_stay_ticked() {
    let mut tool = PartsTool {
        checked: vec![1, 2],
        ..PartsTool::default()
    };
    assert!(!tool.merge_checked(), "there is no painting to merge in");
    assert_eq!(tool.checked, [1, 2]);
}
