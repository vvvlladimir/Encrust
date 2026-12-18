use super::*;
use core_geometry::Mat3;
use std::f32::consts::FRAC_PI_3;

#[test]
fn a_transform_survives_the_trip_through_the_gizmo() {
    let original = Transform {
        translation: Vec3::new(12.5, -3.25, 40.0),
        rotation: Quat::from_axis_angle(Vec3::new(1.0, 2.0, 3.0).normalize(), FRAC_PI_3),
        scale: Vec3::new(1.5, 2.0, 0.75),
        ..Transform::default()
    };
    let returned = from_gizmo(into_gizmo(original));

    assert!(returned.translation.abs_diff_eq(original.translation, 1e-5));
    assert!(returned.scale.abs_diff_eq(original.scale, 1e-5));
    assert!(
        returned.rotation.abs_diff_eq(original.rotation, 1e-5),
        "expected {:?}, got {:?}",
        original.rotation,
        returned.rotation
    );
}

#[test]
fn a_stretch_the_gizmo_cannot_see_turns_and_moves_with_the_model() {
    let was = Transform::from_scale_rotation_translation(
        Vec3::splat(2.0),
        Quat::from_rotation_x(0.6),
        Vec3::ONE,
    )
    .stretched(Vec3::new(1.0, 1.0, 1.5));
    let turn = Quat::from_rotation_z(FRAC_PI_3);
    let now = Transform::from_scale_rotation_translation(
        was.scale,
        turn * was.rotation,
        Vec3::new(4.0, 5.0, 6.0),
    );
    let placed = carried(was, from_gizmo(into_gizmo(now)));

    assert!(placed.translation.abs_diff_eq(now.translation, 1e-5));
    assert!(
        placed
            .linear()
            .abs_diff_eq(Mat3::from_quat(turn) * was.linear(), 1e-4),
        "the stretched body turned as it stood"
    );
}

#[test]
fn a_move_along_an_arrow_names_its_axis_and_signs_the_reading() {
    let result = GizmoResult::Translation {
        delta: DVec3::ZERO.into(),
        total: DVec3::new(0.0, -4.0, 0.0).into(),
    };
    let Some(GizmoDrag::Move {
        axis, reading_mm, ..
    }) = read(result, Vec3::ZERO, Vec3::new(0.0, -4.0, 0.0))
    else {
        panic!("a translation reads as a move");
    };
    assert_eq!(axis, Some(1));
    assert!(
        (reading_mm + 4.0).abs() < 1e-6,
        "expected -4 mm, got {reading_mm}"
    );
}

#[test]
fn a_move_off_every_axis_reads_its_length() {
    let result = GizmoResult::Translation {
        delta: DVec3::ZERO.into(),
        total: DVec3::new(3.0, 4.0, 0.0).into(),
    };
    let Some(GizmoDrag::Move {
        axis, reading_mm, ..
    }) = read(result, Vec3::ZERO, Vec3::new(3.0, 4.0, 0.0))
    else {
        panic!("a translation reads as a move");
    };
    assert_eq!(axis, None);
    assert!(
        (reading_mm - 5.0).abs() < 1e-6,
        "expected 5 mm, got {reading_mm}"
    );
}

#[test]
fn a_turn_reads_the_same_whichever_way_the_ring_faces() {
    let turn = |z: f64, total: f64| {
        let result = GizmoResult::Rotation {
            axis: DVec3::new(0.0, 0.0, z).into(),
            delta: 0.0,
            total,
            is_view_axis: false,
        };
        read(result, Vec3::ZERO, Vec3::ZERO)
    };
    assert_eq!(turn(1.0, -0.5), turn(-1.0, 0.5));
    assert_eq!(
        turn(1.0, -f64::from(FRAC_PI_3)),
        Some(GizmoDrag::Turn {
            axis: Some(2),
            by_deg: FRAC_PI_3.to_degrees(),
        }),
        "the crate turns the model by minus its total"
    );
}

#[test]
fn the_matrix_is_handed_over_row_by_row() {
    // Asymmetric on purpose: a transposed matrix would pass a symmetric one.
    let matrix = Mat4::from_translation(Vec3::new(1.0, 2.0, 3.0));
    let rows: mint::RowMatrix4<f64> = row_matrix(matrix);
    let round_trip = DMat4::from(rows);

    for (expected, actual) in matrix
        .to_cols_array()
        .iter()
        .zip(round_trip.to_cols_array())
    {
        assert!((f64::from(*expected) - actual).abs() < 1e-12);
    }
}

/// The pivot dragged by the circle at its middle from where it stands on screen to where
/// `to` stands, seen by `camera`, the button still down; where the pivot ends.
fn slide_circle(gizmo: &mut TransformGizmo, camera: OrbitCamera, from: Vec3, to: Vec3) -> Vec3 {
    let mut placed = vec![Transform {
        translation: from,
        ..Transform::default()
    }];
    drag(camera, from, to, |ui, viewport| {
        if let Some(now) = gizmo.show(ui, viewport, &camera, &placed) {
            placed = now;
        }
    });
    placed[0].translation
}

/// Draws `show` while the cursor, seen by `camera`, presses at `from` and goes to `to`, plate
/// mm, the button still down.
fn drag(camera: OrbitCamera, from: Vec3, to: Vec3, mut show: impl FnMut(&egui::Ui, egui::Rect)) {
    let viewport = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0));
    let on_screen = |point: Vec3| {
        let ndc = camera.view_projection(800.0 / 600.0).project_point3(point);
        egui::pos2((ndc.x + 1.0) * 400.0, (1.0 - ndc.y) * 300.0)
    };
    let (grab, release) = (on_screen(from), on_screen(to));
    let button = |pressed| egui::Event::PointerButton {
        pos: grab,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    let frames = [
        vec![egui::Event::PointerMoved(grab)],
        vec![egui::Event::PointerMoved(grab)],
        vec![button(true)],
        vec![egui::Event::PointerMoved(release)],
        vec![egui::Event::PointerMoved(release)],
    ];
    let context = egui::Context::default();
    for events in frames {
        let input = egui::RawInput {
            screen_rect: Some(viewport),
            events,
            ..egui::RawInput::default()
        };
        let mut output = context.run_ui(input, |ui| show(ui, viewport));
        output.textures_delta.clear();
    }
}

/// BUG #320: the circle moved the model in the screen's plane, so up or down as well.
#[test]
fn the_circle_slides_the_model_across_the_plate_under_the_cursor_at_its_height() {
    let from = Vec3::new(0.0, 0.0, 10.0);
    let to = Vec3::new(20.0, 15.0, 10.0);
    let ended = slide_circle(
        &mut TransformGizmo::default(),
        OrbitCamera::default(),
        from,
        to,
    );
    assert!(
        ended.abs_diff_eq(to, 0.05),
        "expected the pivot at {to}, 10 mm up as it started, got {ended}"
    );
}

#[test]
fn seen_along_the_plate_the_circle_still_slides_sideways_at_its_height() {
    let level = OrbitCamera {
        pitch_rad: 0.0,
        ..OrbitCamera::default()
    };
    let from = Vec3::new(0.0, 0.0, 10.0);
    let to = Vec3::new(20.0, 0.0, 10.0);
    let ended = slide_circle(&mut TransformGizmo::default(), level, from, to);
    assert!(
        ended.abs_diff_eq(to, 0.05),
        "expected the pivot at {to}, 10 mm up as it started, got {ended}"
    );
}

#[test]
fn a_slide_drops_its_height_and_holds_whole_steps_with_shift() {
    let total = Vec3::new(2.4, -1.6, 7.0);
    assert_eq!(across_plate(total, false), Vec3::new(2.4, -1.6, 0.0));
    assert_eq!(
        across_plate(total, true),
        Vec3::new(2.0, -2.0, 0.0),
        "expected 1 mm steps across the plate"
    );
}

/// BUG: a model slid onto another plate left nothing picked, so the handles were no longer
/// shown, and the slide they last held kept the camera and every click from the plate.
#[test]
fn handles_put_away_mid_drag_give_the_pointer_back_to_the_plate() {
    let mut gizmo = TransformGizmo::default();
    let to = Vec3::new(20.0, 0.0, 0.0);
    slide_circle(&mut gizmo, OrbitCamera::default(), Vec3::ZERO, to);
    assert!(gizmo.is_focused(), "a slide under way holds the pointer");

    gizmo.put_away();
    assert!(!gizmo.is_focused(), "handles not shown hold nothing");
    assert_eq!(gizmo.drag(), None);
}

/// BUG: a drag that ended on a frame the handles were not shown stayed in `drag` and
/// kept the gizmo hidden.
#[test]
fn a_drag_left_over_from_a_frame_without_handles_is_dropped_once_the_button_is_up() {
    let mut gizmo = TransformGizmo {
        drag: Some(GizmoDrag::Turn {
            axis: Some(2),
            by_deg: 10.0,
        }),
        ..TransformGizmo::default()
    };
    let camera = OrbitCamera::default();
    let mut output = egui::Context::default().run_ui(egui::RawInput::default(), |ui| {
        gizmo.show(ui, egui::Rect::NOTHING, &camera, &[]);
    });
    output.textures_delta.clear();
    assert_eq!(gizmo.drag(), None, "no button is down, so no drag stands");
}

/// A view in which no axis is seen near its end nor two over each other.
const ASLANT: OrbitCamera = OrbitCamera {
    target: Vec3::ZERO,
    yaw_rad: -0.9,
    pitch_rad: 0.6,
    distance_mm: 300.0,
    fov_y_rad: 0.8,
    orthographic: false,
};

/// How far the steps' handles at `at` go when dragged from `from` by `by`, plate mm, `rises`
/// turning over once the drag is under way.
fn drag_steps(at: Vec3, from: Vec3, by: Vec3, rises: bool) -> Option<Vec3> {
    let mut gizmo = TransformGizmo::default();
    let camera = ASLANT;
    let mut gone = None;
    drag(camera, from, from + by, |ui, viewport| {
        let rises = rises != gizmo.drag().is_some();
        gone = gizmo.show_steps(ui, viewport, &camera, at, rises).or(gone);
    });
    gone
}

/// How long the arrows are at `at`, plate mm: they keep their size on screen.
fn arrow_mm(at: Vec3) -> f32 {
    let camera = ASLANT;
    let seen = seen(
        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0)),
        &camera,
        false,
        1.0,
    );
    let clip = camera.view_projection(800.0 / 600.0) * at.extend(1.0);
    let wide = DMat4::from(seen.projection_matrix).x_axis.x as f32;
    steps::STEP_SIZE * clip.w / wide / 800.0 * 2.0
}

#[test]
fn an_arrow_steps_along_its_axis_alone_wherever_the_cursor_goes() {
    let at = Vec3::new(0.0, 0.0, 10.0);
    for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
        let from = at + axis * arrow_mm(at) * 0.7;
        let gone = drag_steps(at, from, axis * 8.0, true).expect("the arrow takes the press");
        assert!(
            gone.abs_diff_eq(axis * 8.0, 0.05),
            "expected 8 mm along {axis}, got {gone}"
        );
    }
}

#[test]
fn a_square_steps_in_its_plane_alone() {
    let at = Vec3::new(0.0, 0.0, 10.0);
    let from = at + Vec3::new(0.5, 0.5, 0.0) * arrow_mm(at);
    let by = Vec3::new(6.0, -4.0, 0.0);
    let gone = drag_steps(at, from, by, false).expect("the square takes the press");
    assert!(gone.abs_diff_eq(by, 0.05), "expected {by}, got {gone}");
}

#[test]
fn what_does_not_rise_has_no_arrow_up() {
    let at = Vec3::new(0.0, 0.0, 10.0);
    let from = at + Vec3::Z * arrow_mm(at) * 0.7;
    assert_eq!(drag_steps(at, from, Vec3::Z * 8.0, false), None);
}

/// The handles of one kind must not keep the pointer once the other kind is shown.
#[test]
fn the_steps_shown_let_go_of_the_circle_a_model_was_slid_by() {
    let mut gizmo = TransformGizmo::default();
    let camera = OrbitCamera::default();
    slide_circle(&mut gizmo, camera, Vec3::ZERO, Vec3::X * 20.0);
    let mut output = egui::Context::default().run_ui(egui::RawInput::default(), |ui| {
        let viewport = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0));
        gizmo.show_steps(ui, viewport, &camera, Vec3::ZERO, true);
    });
    output.textures_delta.clear();
    assert!(
        !gizmo.is_focused(),
        "no button is down and no cursor is near"
    );
    assert_eq!(gizmo.drag(), None);
}

/// A key that opens another tool mid-drag shows a model's handles with the button still down.
#[test]
fn a_models_handles_do_not_take_over_a_drag_of_the_steps() {
    let mut gizmo = TransformGizmo::default();
    let camera = ASLANT;
    let at = Vec3::new(0.0, 0.0, 10.0);
    let from = at + Vec3::X * arrow_mm(at) * 0.7;
    let model = [Transform::default()];
    let mut stepped = false;
    drag(camera, from, from + Vec3::X * 8.0, |ui, viewport| {
        if stepped {
            gizmo.show(ui, viewport, &camera, &model);
        } else {
            gizmo.show_steps(ui, viewport, &camera, at, true);
            stepped = gizmo.drag().is_some();
        }
    });
    assert!(stepped, "the arrow takes the press");
    assert_eq!(gizmo.drag(), None, "the models were never dragged");
}
