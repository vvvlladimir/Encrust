//! The supports drawn as the view tools set them, and tips alone from under the plate
//! (ADR 0503).

use super::*;
use crate::camera::OrbitCamera;
use crate::scene::fixtures::scene_of_boxes;

/// A 10 mm box standing 10 mm over the plate on one support under its middle.
fn a_box_on_a_support() -> Scene {
    let mut scene = scene_of_boxes(&[(Vec3::new(0.0, 0.0, 10.0), Vec3::new(10.0, 10.0, 20.0))]);
    let table = vec![printer_profiles::SupportProfile::default()];
    let object = &mut scene.objects_mut()[0];
    object
        .supports
        .add(Vec3::new(5.0, 5.0, 10.0), object.transform, 0);
    let (mesh, bvh) = (Arc::clone(&object.mesh), Arc::clone(&object.bvh));
    object
        .supports
        .refresh(&mesh, &bvh, object.transform, &table);
    scene
}

fn drawn_as(scene: &Scene, view: SupportsView) -> Draws {
    Draws::of(scene, &Shading::default(), view)
}

/// The lowest point of every support drawn, millimetres: all but the box's own mesh.
fn lowest_mm(scene: &Scene, draws: &Draws) -> f32 {
    let model = &scene.objects()[0].mesh;
    (draws.models.iter())
        .filter(|draw| !Arc::ptr_eq(&draw.mesh, model))
        .flat_map(|draw| draw.mesh.vertices.iter().map(|vertex| vertex.z))
        .fold(f32::INFINITY, f32::min)
}

#[test]
fn whole_supports_reach_the_plate_and_tips_stop_under_the_contact() {
    let scene = a_box_on_a_support();
    let whole = drawn_as(&scene, SupportsView::Whole);
    assert!(
        lowest_mm(&scene, &whole) < 1e-3,
        "whole, the support stands on the plate"
    );

    let tips = drawn_as(&scene, SupportsView::Tips);
    assert_eq!(tips.models.len(), 2, "the box and its one group of tips");
    assert_eq!(tips.solids.len(), 2, "the tip is capped like the box");
    let profile = printer_profiles::SupportProfile::default();
    let neck_mm = 10.0 - profile.top.length_mm;
    let lowest = lowest_mm(&scene, &tips);
    assert!(
        (lowest - neck_mm).abs() < profile.pillar_radius_mm() + 1e-3,
        "only the head from the contact at 10 mm down to its neck at {neck_mm} mm, got {lowest}"
    );
    assert!(tips.needles.is_empty(), "no line beside a tip");
}

#[test]
fn contacts_are_a_ball_each_and_a_line_out_to_the_neck() {
    let scene = a_box_on_a_support();
    let contacts = drawn_as(&scene, SupportsView::Contacts);
    assert_eq!(
        contacts.models.len(),
        2,
        "the box and its one group of balls"
    );
    let [from, to] = [contacts.needles[0].position, contacts.needles[1].position];
    assert_eq!(contacts.needles.len(), 2, "one line, two ends");
    assert!(
        Vec3::from(from).distance(Vec3::new(5.0, 5.0, 10.0)) < 0.5,
        "it leaves from the contact at (5, 5, 10), got {from:?}"
    );
    assert!(to[2] < from[2], "and runs down the way the tip leaves");
}

#[test]
fn from_under_the_plate_whole_supports_are_drawn_as_their_tips() {
    let at_pitch = |pitch_deg: f32| OrbitCamera {
        pitch_rad: pitch_deg.to_radians(),
        ..OrbitCamera::default()
    };
    assert_eq!(
        SupportsView::Whole.seen_by(&at_pitch(30.0)),
        SupportsView::Whole
    );
    assert_eq!(
        SupportsView::Whole.seen_by(&at_pitch(-30.0)),
        SupportsView::Tips
    );
    assert_eq!(
        SupportsView::Contacts.seen_by(&at_pitch(-30.0)),
        SupportsView::Contacts,
        "contacts stay contacts under the plate"
    );
}

/// BUG: the section cut the balls but not their lines, which hung over the cut models.
#[test]
fn a_section_under_the_contacts_cuts_their_lines_away() {
    let scene = a_box_on_a_support();
    let plate = BuildPlate::default();
    let thin_lines = |supports: SupportsView, section_mm: Option<Scalar>| {
        let view = ViewOptions {
            supports,
            ..ViewOptions::default()
        };
        let shading = Shading {
            section_mm,
            ..Shading::default()
        };
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(100.0, 100.0));
        let camera = OrbitCamera::framing_plate(&plate);
        ViewportCallback::new(&scene, &plate, &camera, view, shading, rect)
            .lines
            .thin
    };

    let added = |section_mm: Option<Scalar>| {
        let bare = thin_lines(SupportsView::Whole, section_mm).len();
        thin_lines(SupportsView::Contacts, section_mm).len() - bare
    };
    assert_eq!(added(None), 2, "uncut, one line from the contact at 10 mm");
    assert_eq!(added(Some(5.0)), 0, "cut at 5 mm, under the whole line");
    let bare = thin_lines(SupportsView::Whole, Some(8.5)).len();
    let cut = thin_lines(SupportsView::Contacts, Some(8.5));
    let top = (cut[bare..].iter())
        .map(|end| end.position[2])
        .fold(f32::MIN, f32::max);
    assert!(
        cut.len() == bare + 2 && top <= 8.5,
        "cut at 8.5 mm, the line stops there, got its top at {top}"
    );
}
