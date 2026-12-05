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
fn framing_an_empty_scene_falls_back_to_the_plate() {
    let plate = BuildPlate::default();
    let mut camera = OrbitCamera::default();
    frame_view(&Scene::default(), &plate, &mut camera);
    assert_eq!(camera.target, plate.center());
}

fn viewport() -> egui::Rect {
    egui::Rect::from_min_size(egui::pos2(100.0, 50.0), egui::vec2(400.0, 300.0))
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
