use core_geometry::{LineShape, signed_volume};

use super::*;
use crate::cut::{CutTool, Keep};
use crate::scene::fixtures::scene_of_boxes;
use crate::status::Status;

/// A plate with one 10 mm cube from the origin.
fn cube() -> Scene {
    scene_of_boxes(&[(Vec3::ZERO, Vec3::splat(10.0))])
}

/// A straight knife across the cube's top at x = 4, drawn looking down.
fn knife_across(line: &mut DrawnLine, object: &SceneObject) {
    line.add(object, Vec3::new(4.0, 0.0, 10.0), Vec3::NEG_Z);
    line.add(object, Vec3::new(4.0, 10.0, 10.0), Vec3::NEG_Z);
}

/// Runs whatever `tool` has started on `scene` through to the end, as the window's frames
/// would.
fn finish(tool: &mut CutTool, scene: &mut Scene) -> Status {
    let mut status = Status::default();
    while tool.poll(scene, &mut status) {
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    status
}

#[test]
fn the_points_move_with_the_model_they_are_drawn_on() {
    let mut scene = cube();
    let mut line = DrawnLine::default();
    knife_across(&mut line, &scene.objects()[0]);
    let object = &mut scene.objects_mut()[0];
    object.transform = Transform::from_translation(Vec3::new(5.0, 0.0, 0.0));
    let points = line.points_on(object);
    assert_eq!(
        points.first().copied(),
        Some(Vec3::new(9.0, 0.0, 10.0)),
        "moved 5 mm along x with it"
    );
}

#[test]
fn a_line_closes_on_three_points_and_takes_back_its_close_before_a_point() {
    let scene = cube();
    let object = &scene.objects()[0];
    let mut line = DrawnLine::default();
    knife_across(&mut line, object);
    assert!(!line.close(), "two points are no loop");
    line.add(object, Vec3::new(8.0, 5.0, 10.0), Vec3::NEG_Z);
    assert!(line.close(), "three points close");
    assert!(line.take_back(), "the close is taken back first");
    assert!(!line.is_closed());
    assert_eq!(line.len(), 3, "with every point still down");
    assert!(line.take_back());
    assert_eq!(line.len(), 2, "then the last point");
}

#[test]
fn a_point_on_another_model_starts_a_new_line() {
    let scene = scene_of_boxes(&[
        (Vec3::ZERO, Vec3::splat(10.0)),
        (Vec3::new(20.0, 0.0, 0.0), Vec3::new(30.0, 10.0, 10.0)),
    ]);
    let [first, second] = [&scene.objects()[0], &scene.objects()[1]];
    let mut line = DrawnLine::default();
    knife_across(&mut line, first);
    line.add(second, Vec3::new(25.0, 0.0, 10.0), Vec3::NEG_Z);
    assert!(line.points_on(first).is_empty(), "the first line is gone");
    assert_eq!(line.points_on(second).len(), 1);
}

#[test]
fn an_open_line_cuts_as_a_knife_along_its_view_and_a_closed_one_as_set() {
    let scene = cube();
    let object = &scene.objects()[0];
    let mut line = DrawnLine::default();
    let settings = LineSettings::default();
    line.add(object, Vec3::new(4.0, 0.0, 10.0), Vec3::NEG_Z);
    assert!(
        line.cut_line(object, &settings).is_none(),
        "one point cuts nothing"
    );
    line.add(object, Vec3::new(4.0, 10.0, 10.0), Vec3::NEG_Z);
    let knife = line.cut_line(object, &settings).expect("two points cut");
    assert_eq!(
        knife.shape,
        LineShape::Knife {
            toward: Vec3::NEG_Z
        }
    );
    line.add(object, Vec3::new(8.0, 5.0, 10.0), Vec3::NEG_Z);
    line.close();
    let looped = line.cut_line(object, &settings).expect("a loop cuts");
    assert_eq!(looped.shape, LineShape::Loop);
}

#[test]
fn a_knife_drawn_across_the_cube_shows_the_side_past_it_and_cuts_it_off() {
    let mut scene = cube();
    let id = scene.objects()[0].id;
    let mut tool = CutTool::default();
    knife_across(&mut tool.line, &scene.objects()[0]);
    finish(&mut tool, &mut scene);
    let Some(Preview::Shown(shown)) = tool.line.shown(&scene.objects()[0]) else {
        panic!(
            "the knife is read, got {:?}",
            tool.line.shown(&scene.objects()[0])
        );
    };
    assert!(
        shown.part.is_some() && shown.rest.is_some(),
        "both sides show"
    );
    assert!(shown.film.is_none(), "a knife spans no film");

    tool.start_line(&scene, id).expect("the line is ready");
    let status = finish(&mut tool, &mut scene);
    assert!(!status.is_error(), "{status:?}");
    let mut volumes: Vec<f32> = (scene.objects().iter())
        .map(|object| signed_volume(&object.mesh))
        .collect();
    volumes.sort_by(f32::total_cmp);
    assert_eq!(volumes.len(), 2, "two models replace the cube");
    assert!(
        (volumes[0] - 400.0).abs() < 0.1 && (volumes[1] - 600.0).abs() < 0.1,
        "400 mm³ left of x = 4 and 600 mm³ right of it, got {volumes:?}"
    );
}

#[test]
fn a_line_too_short_to_cut_is_refused_before_it_starts() {
    let scene = cube();
    let id = scene.objects()[0].id;
    let mut tool = CutTool {
        state: core_engine::project::CutState {
            keep: Keep::Both,
            ..Default::default()
        },
        ..CutTool::default()
    };
    tool.line
        .add(&scene.objects()[0], Vec3::new(4.0, 0.0, 10.0), Vec3::NEG_Z);
    let error = tool.start_line(&scene, id).expect_err("one point");
    assert_eq!(error.to_string(), tr!("cut-line-unfinished"));
    assert!(!tool.is_busy());
}

#[test]
fn a_bow_tie_loop_is_refused_by_its_preview_for_the_area_it_cancels() {
    let mut scene = cube();
    let mut tool = CutTool::default();
    let object = &scene.objects()[0];
    for (x, y) in [(2.0, 2.0), (8.0, 8.0), (8.0, 2.0), (2.0, 8.0)] {
        tool.line.add(object, Vec3::new(x, y, 10.0), Vec3::NEG_Z);
    }
    tool.line.close();
    finish(&mut tool, &mut scene);
    let shown = tool.line.shown(&scene.objects()[0]);
    assert!(
        matches!(shown, Some(Preview::Refused(why)) if *why == tr!("cut-line-flat")),
        "a bow tie's two halves wind opposite ways and cancel, got {shown:?}"
    );
}

#[test]
fn a_point_goes_in_where_it_is_put_and_a_loop_left_with_two_opens() {
    let scene = cube();
    let object = &scene.objects()[0];
    let mut line = DrawnLine::default();
    let at = |x: f32, y: f32| Vec3::new(x, y, 10.0);
    for point in [at(2.0, 2.0), at(8.0, 2.0), at(8.0, 8.0)] {
        line.add(object, point, Vec3::NEG_Z);
    }
    assert!(line.close());

    line.insert(1, object, at(5.0, 2.0));
    let expected = [at(2.0, 2.0), at(5.0, 2.0), at(8.0, 2.0), at(8.0, 8.0)];
    let points = line.points_on(object);
    for (point, expected) in points.iter().zip(expected) {
        assert!(point.distance(expected) < 1e-4, "{expected}, got {point}");
    }
    assert_eq!(points.len(), 4);

    line.remove(0);
    assert!(line.is_closed(), "three points still close");
    line.remove(0);
    assert!(!line.is_closed() && line.len() == 2, "two do not");
}
