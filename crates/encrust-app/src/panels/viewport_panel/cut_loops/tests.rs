use super::super::cut_parts;
use super::*;
use crate::camera::OrbitCamera;
use crate::cut::CutMode;
use crate::cut::parts::fixtures::{necked, scene_of};
use crate::panels::fixtures::Parts;
use crate::state::Doc;
use crate::status::Status;
use crate::workspace::Tool;

const VIEWPORT: egui::Rect = egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(800.0, 600.0));

/// The necked body painted into parts and its cuts found, at `step`, the camera on its neck.
fn painted_at(step: PartsStep) -> Parts {
    let mut doc = Doc::default();
    let (scene, id) = scene_of(necked());
    doc.scene = scene;
    let mut held = Parts::of(doc, Tool::Cut);
    held.view.camera = OrbitCamera {
        target: Vec3::new(18.0, 0.0, 8.0),
        distance_mm: 100.0,
        ..OrbitCamera::default()
    };
    let cut = &mut held.tools.cut;
    (cut.mode, cut.in_hand, cut.parts.step) = (CutMode::Parts, true, step);
    let object = held.doc.scene.get(id).expect("the body is on the plate");
    cut.parts.start_painting(object, cut.state.precision);
    while cut.poll(&mut held.doc.scene, &mut Status::default()) {
        std::thread::yield_now();
    }
    held
}

/// The middle on screen of the first piece of cut 0 that is seen there.
fn on_a_piece(window: &Window) -> egui::Pos2 {
    let on_screen = projector(&window.view.camera, VIEWPORT);
    let cut = window.tools.cut.parts.cuts.get(0).expect("a cut is found");
    pieces(cut)
        .filter_map(|[from, to]| {
            let middle = (from + to) / 2.0;
            let eye = window.view.camera.sight_to(middle);
            let is_hidden =
                crate::pick::occluded(&window.doc.scene, eye, middle * 0.99 + eye * 0.01);
            (!is_hidden).then(|| on_screen(middle))?
        })
        .next()
        .expect("a side of the loop faces the camera")
}

#[test]
fn a_click_on_a_cut_chooses_it_past_the_parts_step_and_leaves_the_view() {
    for step in [PartsStep::Cuts, PartsStep::Joints] {
        let mut held = painted_at(step);
        let mut window = held.window();
        let cursor = on_a_piece(&window);

        assert!(choose_under_cursor(&mut window, VIEWPORT, cursor));
        let parts = &mut window.tools.cut.parts;
        assert_eq!(parts.cuts.chosen, Some(0), "at {step:?}");
        assert!(parts.take_flight().is_none(), "the camera stays");
    }
    let mut held = painted_at(PartsStep::Parts);
    let mut window = held.window();
    let cursor = on_a_piece(&window);
    assert!(!choose_under_cursor(&mut window, VIEWPORT, cursor));
}

#[test]
fn a_click_off_every_cut_picks_the_part_and_marks_its_border() {
    let mut held = painted_at(PartsStep::Cuts);
    let mut window = held.window();
    let cursor = projector(&window.view.camera, VIEWPORT)(Vec3::new(8.0, 0.0, 8.0))
        .expect("in front of the camera");

    assert!(!choose_under_cursor(&mut window, VIEWPORT, cursor));
    assert!(cut_parts::picks_part(&window));
    assert!(cut_parts::pick_part_under_cursor(
        &mut window,
        VIEWPORT,
        cursor
    ));

    let label = *(window.tools.cut.parts.checked.first()).expect("a part is ticked");
    let (parts, object) = in_parts(&window).expect("the body is in the Parts mode");
    let border = parts.painting(object).expect("painted").border(label);
    assert!(!border.is_empty(), "it borders the neck");
    assert_eq!(marked(&window).edges[0].edges, border);
    let painted = cut_parts::painted(&window).expect("drawn in its parts");
    let selected = theme::scene().selected;
    let lit = (painted.patches.iter()).filter(|patch| patch.colour == selected);
    assert_eq!(lit.count(), 1, "the part picked alone");
}

#[test]
fn a_press_that_stays_put_on_a_point_leaves_the_cut_as_found() {
    let mut held = painted_at(PartsStep::Cuts);
    let mut window = held.window();
    window.tools.cut.parts.cuts.chosen = Some(0);
    let cut = (window.tools.cut.parts.cuts.get(0)).expect("a cut").clone();
    let cursor = on_a_piece(&window);
    window.tools.cut.parts.cuts.held = Some(0);

    let pointer = Pointer {
        position: Some(Vec2::new(cursor.x, cursor.y)),
        primary_down: true,
        over_viewport: true,
        ..Pointer::idle()
    };
    assert!(drag_cut_point(&mut window, VIEWPORT, &pointer));
    assert_eq!(window.tools.cut.parts.cuts.get(0), Some(&cut));

    let moved = Pointer {
        delta: Vec2::X,
        ..pointer
    };
    assert!(drag_cut_point(&mut window, VIEWPORT, &moved));
    assert_ne!(window.tools.cut.parts.cuts.get(0), Some(&cut));
}
