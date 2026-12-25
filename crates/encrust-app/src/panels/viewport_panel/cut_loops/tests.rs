use super::super::cut_parts;
use super::super::overlays::GRAB_PX;
use super::*;
use crate::camera::OrbitCamera;
use crate::cut::CutMode;
use crate::cut::parts::fixtures::{necked, scene_of};
use crate::panels::fixtures::Parts;
use crate::state::Doc;
use crate::status::Status;
use crate::workspace::Tool;
use core_engine::project::PartsPrecision;

const VIEWPORT: egui::Rect = egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(800.0, 600.0));

/// The necked body painted into its two parts and the neck's cut found, at `step`, the camera
/// on its neck.
fn painted_at(step: PartsStep) -> Parts {
    let mut doc = Doc::default();
    let (scene, id) = scene_of(necked());
    doc.scene = scene;
    let mut held = Parts::of(doc, Tool::Cut);
    held.view.camera = OrbitCamera {
        target: Vec3::new(18.0, 0.0, 8.0),
        distance_mm: 50.0,
        ..OrbitCamera::default()
    };
    let cut = &mut held.tools.cut;
    (cut.mode, cut.in_hand, cut.parts.step) = (CutMode::Parts, true, step);
    cut.state.precision = PartsPrecision::Low;
    let object = held.doc.scene.get(id).expect("the body is on the plate");
    cut.parts.start_painting(object, cut.state.precision);
    while cut.poll(&mut held.doc.scene, &mut Status::default()) {
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    held
}

/// The middle on screen of the first piece of cut 0 that is seen there.
fn on_a_piece(window: &Window) -> egui::Pos2 {
    let on_screen = projector(&window.view.camera, VIEWPORT);
    let cut = window.tools.cut.parts.cuts.get(0).expect("a cut is found");
    cut.pieces()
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

        assert!(click(&mut window, VIEWPORT, cursor, false));
        let parts = &mut window.tools.cut.parts;
        assert_eq!(parts.cuts.chosen, Some(0), "at {step:?}");
        assert!(parts.take_flight().is_none(), "the camera stays");
    }
    let mut held = painted_at(PartsStep::Parts);
    let mut window = held.window();
    let cursor = on_a_piece(&window);
    assert!(!click(&mut window, VIEWPORT, cursor, false));
}

#[test]
fn a_click_off_every_cut_picks_the_part_and_marks_its_border_at_the_parts_step_alone() {
    let mut held = painted_at(PartsStep::Cuts);
    let mut window = held.window();
    let cursor = projector(&window.view.camera, VIEWPORT)(Vec3::new(8.0, 0.0, 8.0))
        .expect("in front of the camera");

    assert!(!click(&mut window, VIEWPORT, cursor, false));
    assert!(cut_parts::picks_part(&window));
    assert!(cut_parts::pick_part_under_cursor(
        &mut window,
        VIEWPORT,
        cursor
    ));

    let label = *(window.tools.cut.parts.checked.first()).expect("a part is ticked");
    let (parts, object) = in_parts(&window).expect("the body is in the Parts mode");
    let border = parts
        .painting(object)
        .expect("painted")
        .drawn()
        .border(label);
    assert!(!border.is_empty(), "it borders the neck");
    let cuts: Vec<[Vec3; 2]> = (parts.cuts.iter()).flat_map(PartCut::pieces).collect();
    assert_eq!(marked(&window).edges[0].edges, cuts, "the cuts alone");
    let border = border.to_vec();
    window.tools.cut.parts.step = PartsStep::Parts;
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

#[test]
fn a_click_on_the_chosen_cut_puts_a_point_there_and_alt_takes_it_away() {
    let mut held = painted_at(PartsStep::Cuts);
    let mut window = held.window();
    let on_screen = projector(&window.view.camera, VIEWPORT);
    let cut = |window: &Window| window.tools.cut.parts.cuts.get(0).expect("a cut").clone();
    let found = cut(&window);
    let clear = |at: egui::Pos2| {
        (found.points().iter().filter_map(|point| on_screen(*point)))
            .all(|point| point.distance(at) > GRAB_PX)
    };
    let eye = |at: Vec3| window.view.camera.sight_to(at);
    let cursor = (found.pieces().map(|[from, to]| (from + to) / 2.0))
        .filter(|at| {
            !crate::pick::occluded(&window.doc.scene, eye(*at), *at * 0.99 + eye(*at) * 0.01)
        })
        .filter_map(&on_screen)
        .find(|at| clear(*at))
        .expect("a place on the loop clear of its points");
    drop(on_screen);

    assert!(click(&mut window, VIEWPORT, cursor, false));
    assert_eq!(cut(&window), found, "the first click chooses it");
    assert!(click(&mut window, VIEWPORT, cursor, false));
    let more = cut(&window);
    assert_eq!(more.points().len(), found.points().len() + 1);
    let through = |cut: &PartCut| cut.pieces().map(|[from, _]| from).collect::<Vec<_>>();
    let (was, now) = (through(&found), through(&more));
    assert!(
        now.len() == was.len() + 1 && was.iter().all(|at| now.contains(at)),
        "it runs as it did, through the point put down"
    );
    assert!(click(&mut window, VIEWPORT, cursor, false));
    assert_eq!(cut(&window), more, "a click on a point puts none down");

    assert!(click(&mut window, VIEWPORT, cursor, true));
    assert_eq!(
        cut(&window).points(),
        found.points(),
        "Alt takes that one away"
    );
}

#[test]
fn a_cut_its_joint_leaves_plain_is_drawn_as_any_and_gone_to_from_its_notice() {
    let mut held = painted_at(PartsStep::Joints);
    let cut = &mut held.tools.cut;
    // A 2 mm neck takes no magnet.
    cut.state.joints.kind = Some(core_joint::JointKind::Magnets);
    while cut.poll(&mut held.doc.scene, &mut Status::default()) {
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    let plain: Vec<usize> = (cut.parts.fits().enumerate())
        .filter_map(|(index, read)| read.is_plain().then_some(index))
        .collect();
    assert!(!plain.is_empty(), "the neck's cut gets no magnet");
    {
        let window = held.window();
        let refused = theme::scene().refused;
        let highlight = marked(&window);
        assert!(highlight.edges.iter().all(|mark| mark.colour != refused));
        let faint = refused.gamma_multiply(super::super::GHOST_OPACITY);
        let ghosts = super::super::cut_joint::ghosts(&window);
        assert!(
            ghosts.iter().all(|ghost| ghost.colour != faint),
            "no red fixing"
        );
    }
    let parts = &mut held.tools.cut.parts;
    for want in plain.iter().chain(plain.first()) {
        parts.go_to_plain();
        assert_eq!(
            parts.cuts.chosen,
            Some(*want),
            "each in turn, then the first again"
        );
        assert_eq!(parts.joints_for, crate::cut::parts::JointsFor::Chosen);
        assert!(
            parts.take_flight().is_some(),
            "the camera comes round to it"
        );
    }
}
