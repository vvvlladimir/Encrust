use super::*;

fn press(button: Drag, shift: bool) -> Pointer {
    Pointer {
        over_viewport: true,
        position: Some(Vec2::new(10.0, 10.0)),
        pressed: true,
        primary_down: button == Drag::Orbit || shift,
        pan_button_down: button == Drag::Pan && !shift,
        shift,
        ..Pointer::default()
    }
}

fn hold(pointer: &Pointer, delta: Vec2) -> Pointer {
    Pointer {
        pressed: false,
        delta,
        ..*pointer
    }
}

fn released() -> Pointer {
    Pointer::default()
}

#[test]
fn the_left_button_orbits_and_the_right_one_pans() {
    let mut input = ViewportInput::default();
    assert_eq!(
        input.update(&press(Drag::Orbit, false), false, false).drag,
        Drag::Orbit
    );

    let mut input = ViewportInput::default();
    assert_eq!(
        input.update(&press(Drag::Pan, false), false, false).drag,
        Drag::Pan
    );
}

#[test]
fn shift_turns_a_left_drag_into_a_pan() {
    let mut input = ViewportInput::default();
    assert_eq!(
        input.update(&press(Drag::Orbit, true), false, false).drag,
        Drag::Pan
    );
}

#[test]
fn a_press_on_a_gizmo_handle_never_moves_the_camera() {
    let mut input = ViewportInput::default();
    let pressed = press(Drag::Orbit, false);
    assert_eq!(input.update(&pressed, true, false).drag, Drag::None);

    // The handle stops being focused the moment the gizmo takes the drag, and the
    // camera must not pick it up on the next frame.
    let held = hold(&pressed, Vec2::new(20.0, 0.0));
    assert_eq!(input.update(&held, false, false).drag, Drag::None);
}

#[test]
fn a_drag_that_started_elsewhere_does_not_capture_the_camera() {
    let mut input = ViewportInput::default();
    let outside = Pointer {
        over_viewport: false,
        pressed: true,
        primary_down: true,
        ..Pointer::default()
    };
    assert_eq!(input.update(&outside, false, false).drag, Drag::None);

    let entering = Pointer {
        over_viewport: true,
        ..hold(&outside, Vec2::new(5.0, 5.0))
    };
    assert_eq!(input.update(&entering, false, false).drag, Drag::None);
}

#[test]
fn a_drag_survives_the_cursor_leaving_the_viewport() {
    let mut input = ViewportInput::default();
    let pressed = press(Drag::Orbit, false);
    input.update(&pressed, false, false);

    let outside = Pointer {
        over_viewport: false,
        ..hold(&pressed, Vec2::new(50.0, 0.0))
    };
    assert_eq!(input.update(&outside, false, false).drag, Drag::Orbit);
}

#[test]
fn a_press_and_release_on_the_spot_is_a_click() {
    let mut input = ViewportInput::default();
    input.update(&press(Drag::Orbit, false), false, false);
    let gesture = input.update(&released(), false, false);
    assert!(gesture.clicked);
    assert_eq!(gesture.drag, Drag::None);
}

#[test]
fn a_release_after_an_orbit_selects_nothing() {
    let mut input = ViewportInput::default();
    let pressed = press(Drag::Orbit, false);
    input.update(&pressed, false, false);
    input.update(&hold(&pressed, Vec2::new(30.0, 0.0)), false, false);
    assert!(!input.update(&released(), false, false).clicked);
}

#[test]
fn a_shift_press_released_on_the_spot_is_a_click_where_the_tool_reads_one() {
    let mut input = ViewportInput::default();
    input.update(&press(Drag::Orbit, true), false, true);
    assert!(input.update(&released(), false, true).clicked);
}

#[test]
fn a_shift_press_released_on_the_spot_is_no_click_where_the_tool_reads_none() {
    let mut input = ViewportInput::default();
    input.update(&press(Drag::Orbit, true), false, false);
    assert!(!input.update(&released(), false, false).clicked);
}

#[test]
fn a_shift_drag_pans_and_ends_in_no_click() {
    let mut input = ViewportInput::default();
    let pressed = press(Drag::Orbit, true);
    input.update(&pressed, false, false);
    input.update(&hold(&pressed, Vec2::new(30.0, 0.0)), false, false);
    assert!(!input.update(&released(), false, false).clicked);
}

#[test]
fn a_pan_never_ends_in_a_selection() {
    let mut input = ViewportInput::default();
    input.update(&press(Drag::Pan, false), false, false);
    assert!(!input.update(&released(), false, false).clicked);
}

fn fingers(delta: Vec2) -> Pointer {
    Pointer {
        over_viewport: true,
        position: Some(Vec2::new(60.0, 10.0)),
        delta,
        pinch: Some(1.0),
        ..Pointer::default()
    }
}

#[test]
fn a_second_finger_turns_an_orbit_into_a_pan_that_ends_in_no_click() {
    let mut input = ViewportInput::default();
    let pressed = press(Drag::Orbit, false);
    assert_eq!(input.update(&pressed, false, false).drag, Drag::Orbit);
    let both = fingers(Vec2::ZERO);
    assert_eq!(input.update(&both, false, false).drag, Drag::Pan);
    assert!(!input.update(&released(), false, false).clicked);
}

#[test]
fn two_fingers_down_at_once_pan() {
    let mut input = ViewportInput::default();
    let both = fingers(Vec2::new(5.0, 0.0));
    assert_eq!(input.update(&both, false, false).drag, Drag::Pan);
}

#[test]
fn lifting_one_of_two_fingers_leaves_the_camera_until_the_other_is_up() {
    let mut input = ViewportInput::default();
    input.update(&fingers(Vec2::ZERO), false, false);
    let pressed = press(Drag::Orbit, false);
    let one_left = hold(&pressed, Vec2::new(80.0, 0.0));
    assert_eq!(input.update(&one_left, false, false), Gesture::default());

    input.update(&released(), false, false);
    assert_eq!(input.update(&pressed, false, false).drag, Drag::Orbit);
}

#[test]
fn a_second_finger_never_takes_a_gesture_begun_on_a_panel_or_a_handle() {
    for (over_viewport, gizmo_focused) in [(false, false), (true, true)] {
        let mut input = ViewportInput::default();
        let elsewhere = Pointer {
            over_viewport,
            ..press(Drag::Orbit, false)
        };
        input.update(&elsewhere, gizmo_focused, false);
        let both = fingers(Vec2::new(9.0, 0.0));
        assert_eq!(input.update(&both, false, false).drag, Drag::None);
    }
}

/// BUG: a second finger slid the view from under a support or a cut point being carried.
#[test]
fn a_second_finger_never_takes_a_press_yielded_to_what_it_carries() {
    let mut input = ViewportInput::default();
    input.update(&press(Drag::Orbit, false), false, false);
    input.yield_press();
    let both = fingers(Vec2::new(9.0, 0.0));
    assert_eq!(input.update(&both, false, false).drag, Drag::None);
    input.update(&released(), false, false);
    assert_eq!(input.update(&both, false, false).drag, Drag::Pan);
}

#[test]
fn a_yielded_press_that_stays_put_is_still_a_click() {
    let mut input = ViewportInput::default();
    input.update(&press(Drag::Orbit, false), false, false);
    input.yield_press();
    assert!(input.update(&released(), false, false).clicked);
}

#[test]
fn a_release_without_a_press_reports_nothing() {
    let mut input = ViewportInput::default();
    assert_eq!(input.update(&released(), false, false), Gesture::default());
}
