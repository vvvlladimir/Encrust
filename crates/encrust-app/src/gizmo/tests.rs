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
    let mut placed = vec![Transform {
        translation: from,
        ..Transform::default()
    }];
    for events in frames {
        let input = egui::RawInput {
            screen_rect: Some(viewport),
            events,
            ..egui::RawInput::default()
        };
        let mut output = context.run_ui(input, |ui| {
            if let Some(now) = gizmo.show(ui, viewport, &camera, &placed) {
                placed = now;
            }
        });
        output.textures_delta.clear();
    }
    placed[0].translation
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
