//! The camera's way back to the view the window opens with, asked for by a key.

use core_geometry::Vec3;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;

use super::SlicerApp;
use super::states::{SETTLE_FRAMES, app, area, drawn};
use crate::camera::OrbitCamera;
use crate::shortcuts::{Action, act, tooltip};
use crate::workspace::Mode;

/// The window looked at from behind and close by, without perspective.
fn looked_at_from_behind(mut app: SlicerApp) -> Harness<'static, SlicerApp> {
    app.view.options.started = true;
    app.view.camera = OrbitCamera {
        distance_mm: 40.0,
        orthographic: true,
        ..app.view.camera.seen_from(Vec3::Y)
    };
    drawn(Harness::builder().with_size(egui::vec2(1280.0, 900.0)), app)
}

fn opening_view(app: &SlicerApp) -> OrbitCamera {
    OrbitCamera {
        orthographic: true,
        ..OrbitCamera::framing_plate(&app.doc.plate)
    }
}

#[test]
fn the_home_key_swings_to_the_opening_view_and_keeps_the_projection() {
    let mut harness = looked_at_from_behind(app(true));
    let from = harness.state().view.camera;
    act(&mut harness.state_mut().window(), Action::HomeView);
    harness.run_steps(1);
    assert!(harness.state().view.turn.is_some(), "it swings, not cuts");
    harness.run_steps(SETTLE_FRAMES);

    let home = opening_view(harness.state());
    assert_ne!(from, home);
    assert_eq!(harness.state().view.camera, home);
}

#[test]
fn a_view_framed_while_the_camera_swings_home_is_kept() {
    for framing in [Action::FrameView, Action::AllPlates] {
        let mut harness = looked_at_from_behind(app(true));
        act(&mut harness.state_mut().window(), Action::HomeView);
        harness.run_steps(1);
        act(&mut harness.state_mut().window(), framing);
        let framed = harness.state().view.camera;
        harness.run_steps(SETTLE_FRAMES);
        assert_eq!(harness.state().view.camera, framed, "{framing:?}");
    }
}

#[test]
fn a_view_framed_in_the_frame_home_was_asked_for_is_kept() {
    for framing in [Action::FrameView, Action::AllPlates] {
        let mut harness = looked_at_from_behind(app(true));
        act(&mut harness.state_mut().window(), Action::HomeView);
        act(&mut harness.state_mut().window(), framing);
        let framed = harness.state().view.camera;
        harness.run_steps(SETTLE_FRAMES);
        assert_eq!(harness.state().view.camera, framed, "{framing:?}");
    }
}

#[test]
fn the_frame_button_pressed_while_the_camera_swings_home_is_obeyed() {
    let mut harness = looked_at_from_behind(app(true));
    act(&mut harness.state_mut().window(), Action::FrameView);
    let framed = harness.state().view.camera;
    act(&mut harness.state_mut().window(), Action::HomeView);
    harness.run_steps(1);
    harness.get_by_label(&tooltip(Action::FrameView)).click();
    harness.run_steps(SETTLE_FRAMES);
    let camera = harness.state().view.camera;
    assert!(harness.state().view.turn.is_none(), "the swing is over");
    assert_eq!(camera.target, framed.target);
    assert_ne!(camera, opening_view(harness.state()));
}

#[test]
fn the_button_under_the_cube_names_the_key_and_goes_the_same_way() {
    let mut harness = looked_at_from_behind(app(true));
    harness.hover_at(area(&harness, "view-cube").center());
    harness.run_steps(2);
    harness.get_by_label(&tooltip(Action::HomeView)).click();
    harness.run_steps(SETTLE_FRAMES);
    assert_eq!(harness.state().view.camera, opening_view(harness.state()));
}

/// Home waited for a viewport to be drawn, and then took the camera off what was framed since.
#[test]
fn home_asked_for_where_no_model_is_drawn_gives_way_to_a_later_view() {
    let start = app(false);
    let mut mask = app(true);
    mask.view.options.started = true;
    mask.view.options.mask_only = true;
    mask.mode = Mode::Preview;
    for mut app in [start, mask] {
        app.view.camera.distance_mm = 40.0;
        act(&mut app.window(), Action::HomeView);
        let home = OrbitCamera::framing_plate(&app.doc.plate);
        assert_eq!(app.view.camera, home, "there at once, with nothing to see");
        app.view.options.mask_only = false;
        app.mode = Mode::Prepare;
        let harness = looked_at_from_behind(app);
        let camera = harness.state().view.camera;
        assert_eq!(camera.distance_mm, 40.0, "the later view stays");
    }
}

#[test]
fn home_looks_on_the_plate_in_front_while_every_plate_is_shown() {
    let mut app = app(true);
    app.doc.scene.add_plate();
    assert_eq!(app.doc.scene.active_plate(), 1, "the second is in front");
    app.view.options.all_plates = true;
    let mut harness = looked_at_from_behind(app);
    act(&mut harness.state_mut().window(), Action::HomeView);
    harness.run_steps(SETTLE_FRAMES);

    let home = opening_view(harness.state());
    assert_eq!(harness.state().view.camera, home);
}
