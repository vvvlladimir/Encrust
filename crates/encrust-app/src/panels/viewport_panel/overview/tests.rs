use super::*;
use crate::panels::fixtures::Parts;
use crate::panels::viewport_panel::overlays::projector;
use crate::scene::fixtures::scene_of_boxes;

/// A 10 mm box on the first of two plates, the overview on.
fn two_plates() -> Parts {
    let mut scene = scene_of_boxes(&[(Vec3::new(10.0, 10.0, 0.0), Vec3::new(20.0, 20.0, 10.0))]);
    scene.add_plate();
    scene.show_plate(0);
    let doc = crate::state::Doc {
        scene,
        ..crate::state::Doc::default()
    };
    let mut parts = Parts::of(doc, Tool::Position);
    toggle_all_plates(&mut parts.window());
    parts
}

fn viewport() -> egui::Rect {
    egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(800.0, 500.0))
}

fn moved_by(parts: &mut Parts, x_mm: f32) -> ObjectId {
    let id = parts.doc.scene.objects()[0].id;
    parts.doc.scene.select(Some(id));
    if let Some(object) = parts.doc.scene.get_mut(id) {
        object.transform.translation.x += x_mm;
    }
    id
}

#[test]
fn the_overview_lays_the_second_plate_beside_the_first() {
    let mut parts = two_plates();
    let laid = beside(&parts.window());
    let width_mm = parts.doc.plate.x_mm;
    assert_eq!(laid.len(), 1);
    assert!(
        laid[0].offset.x > width_mm,
        "past the first plate's {width_mm} mm: {}",
        laid[0].offset.x
    );
}

#[test]
fn a_model_moved_over_the_plate_beside_is_set_down_on_it() {
    let mut parts = two_plates();
    let offset = beside(&parts.window())[0].offset;
    let id = moved_by(&mut parts, offset.x + 30.0);

    set_down(&mut parts.window());

    let object = parts.doc.scene.get(id).expect("still in the project");
    assert_eq!(object.plate, 1);
    assert_eq!(
        object.transform.translation.x, 30.0,
        "standing as far into the second plate as it was dropped"
    );
}

#[test]
fn a_model_left_between_the_plates_stays_where_it_was_put() {
    let mut parts = two_plates();
    let gap_mm = beside(&parts.window())[0].offset.x - parts.doc.plate.x_mm;
    let x_mm = parts.doc.plate.x_mm + gap_mm / 2.0 - 15.0;
    let id = moved_by(&mut parts, x_mm);

    set_down(&mut parts.window());

    assert_eq!(parts.doc.scene.get(id).map(|object| object.plate), Some(0));
}

#[test]
fn a_click_on_the_plate_beside_brings_it_to_the_front_with_the_view_held() {
    let mut parts = two_plates();
    let laid = beside(&parts.window());
    let middle = laid[0].bounds().center().truncate().extend(0.0);
    let cursor = projector(&parts.view.camera, viewport())(middle).expect("in view");
    let target = parts.view.camera.target;

    assert!(click(&mut parts.window(), viewport(), cursor));

    assert_eq!(parts.doc.scene.active_plate(), 1);
    assert_eq!(parts.view.camera.target, target - laid[0].offset);
}

#[test]
fn with_the_overview_off_a_click_is_the_tools() {
    let mut parts = two_plates();
    toggle_all_plates(&mut parts.window());
    let cursor = egui::pos2(700.0, 250.0);
    assert!(!click(&mut parts.window(), viewport(), cursor));
    assert_eq!(parts.doc.scene.active_plate(), 0);
}

#[test]
fn a_plate_brought_up_from_the_bar_is_flown_to_from_the_view_held() {
    let mut parts = two_plates();
    let offset = beside(&parts.window())[0].offset;
    let target = parts.view.camera.target;
    parts.doc.scene.show_plate(1);

    let (held, to) = flight_to_front(&parts.window(), 0).expect("the overview is on");

    assert_eq!(
        held.target,
        target - offset,
        "the first plate stays where it was seen"
    );
    assert_eq!(
        to.target,
        parts.doc.plate.center(),
        "over the middle of the second"
    );
    assert_eq!(to.distance_mm, held.distance_mm, "as near as it was");
}

#[test]
fn with_the_overview_off_the_bar_leaves_the_camera_be() {
    let mut parts = two_plates();
    toggle_all_plates(&mut parts.window());
    parts.doc.scene.show_plate(1);
    assert_eq!(flight_to_front(&parts.window(), 0), None);
}
