use super::*;

#[test]
fn a_shift_click_is_a_click_where_it_lays_a_line_or_a_rod() {
    let tools = Tools::default();
    assert!(reads_shift_click(Tool::Paint, &tools), "a line of supports");
    assert!(reads_shift_click(Tool::Hollow, &tools), "a rod of blockers");
    assert!(!reads_shift_click(Tool::Position, &tools), "shift pans");
}

#[test]
fn the_handles_are_put_away_while_the_brush_paints_what_shows() {
    let mut orient = crate::orient::OrientTool::default();
    assert!(handles_out(&orient));
    orient.settings.clean_surface = true;
    orient.shown_brush.brushing = true;
    assert!(
        !handles_out(&orient),
        "a press on the handles paints instead"
    );
}

#[test]
fn a_pinch_zooms_by_its_own_ratio_and_only_a_view_it_has_hold_of() {
    let spread = Pointer {
        over_viewport: true,
        pinch: Some(2.0),
        ..Pointer::idle()
    };
    for invert in [false, true] {
        let factor = zoom_factor(&spread, Drag::Pan, invert).expect("the fingers spread");
        assert!(
            (factor - 0.5).abs() < 1e-6,
            "half as far away, got {factor}"
        );
    }
    assert_eq!(zoom_factor(&spread, Drag::None, false), None, "a panel's");
}

#[test]
fn framing_an_empty_scene_falls_back_to_the_plate() {
    let plate = BuildPlate::default();
    let mut camera = OrbitCamera::default();
    frame_camera(&Scene::default(), &plate, &mut camera);
    assert_eq!(camera.target, plate.center());
}

fn viewport() -> egui::Rect {
    egui::Rect::from_min_size(egui::pos2(100.0, 50.0), egui::vec2(400.0, 300.0))
}

/// BUG #287: with nothing picked, a click in Supports picked nothing, so Grow ran on the plate.
#[test]
fn a_click_in_supports_picks_a_model_only_while_nothing_is_picked() {
    let (scene, [first, _]) = crate::supports::tests::two_cubes_one_supported();
    let doc = crate::state::Doc {
        scene,
        ..crate::state::Doc::default()
    };
    let mut parts = crate::panels::fixtures::Parts::of(doc, Tool::Supports);
    let off_every_support = egui::pos2(110.0, 60.0);
    assert!(
        picks_the_model(&parts.window(), viewport(), off_every_support),
        "nothing is picked, so the click picks"
    );
    parts.window().doc.scene.select(Some(first));
    assert!(
        !picks_the_model(&parts.window(), viewport(), off_every_support),
        "a pick is in hand, so the click is the tool's"
    );
}

#[test]
fn the_plate_is_under_the_pointer_only_where_nothing_is_drawn_over_it() {
    let stage = egui::LayerId::background();
    let card = egui::LayerId::new(egui::Order::Middle, egui::Id::new("a card"));
    let inside = Some(egui::pos2(200.0, 100.0));

    assert!(over_the_model(viewport(), inside, Some(stage), stage));
    assert!(
        over_the_model(viewport(), inside, None, stage),
        "a point with no layer at all is the plate"
    );
    assert!(
        !over_the_model(viewport(), inside, Some(card), stage),
        "a card over the plate owns the pointer"
    );
    assert!(
        !over_the_model(viewport(), Some(egui::pos2(10.0, 10.0)), Some(stage), stage),
        "a panel beside the viewport is not the viewport"
    );
    assert!(!over_the_model(viewport(), None, None, stage));
}

#[test]
fn a_press_that_stays_put_near_a_point_of_the_line_leaves_it_where_it_was() {
    use core_geometry::cuboid;

    use crate::cut::parts::fixtures::scene_of;
    use crate::panels::fixtures::Parts;
    use crate::state::Doc;

    let (scene, id) = scene_of(cuboid(Vec3::ZERO, Vec3::splat(20.0)));
    let mut held = Parts::of(
        Doc {
            scene,
            ..Doc::default()
        },
        Tool::Cut,
    );
    held.view.camera = OrbitCamera {
        target: Vec3::new(10.0, 10.0, 10.0),
        distance_mm: 100.0,
        ..OrbitCamera::default()
    };
    held.tools.cut.mode = CutMode::Line;
    let object = held
        .doc
        .scene
        .get(id)
        .expect("the cube is on the plate")
        .clone();
    let point = Vec3::new(10.0, 10.0, 20.0);
    let line = held.tools.cut.edit_line();
    line.add(&object, point, -Vec3::Z);
    line.add(&object, Vec3::new(4.0, 10.0, 20.0), -Vec3::Z);
    line.held = Some(0);
    let mut window = held.window();
    let camera = window.view.camera;
    let on_screen = overlays::projector(&camera, viewport());
    let cursor = on_screen(point).expect("in front of the camera") + egui::vec2(5.0, 0.0);
    let pointer = Pointer {
        position: Some(Vec2::new(cursor.x, cursor.y)),
        primary_down: true,
        over_viewport: true,
        ..Pointer::idle()
    };
    assert!(cut_line::drag_line_point(&mut window, viewport(), &pointer));
    let points = |window: &Window| window.tools.cut.line_in_hand().points_on(&object);
    assert_eq!(
        points(&window)[0],
        point,
        "a press that stays put moves nothing"
    );

    let moved = Pointer {
        delta: Vec2::X,
        ..pointer
    };
    assert!(cut_line::drag_line_point(&mut window, viewport(), &moved));
    assert_ne!(points(&window)[0], point, "a drag carries it");
}
