use std::sync::Arc;

use core_geometry::Vec3;

use super::{Way, routes, run_blocker};
use crate::i18n::tr;
use crate::network::SendSheet;
use crate::panels::fixtures::Parts;
use crate::scene::fixtures::scene_of_boxes;
use crate::state::Doc;
use crate::workspace::Tool;

/// Speaks SDCP and lists no printer on the network.
const SATURN: &str = "elegoo-saturn-4-ultra";
/// Takes its files on a drive only.
const MARS: &str = "elegoo-mars-3-pro";

/// A box on the Saturn's plate in front and one on the Mars's plate beside it.
fn two_printers() -> Parts {
    let mut scene = scene_of_boxes(&[(Vec3::ZERO, Vec3::splat(5.0))]);
    scene.set_plate_machine(0, (Some(SATURN.to_owned()), None));
    let first = scene.objects()[0].clone();
    scene.add_plate();
    scene.set_plate_machine(1, (Some(MARS.to_owned()), None));
    let copy = scene.insert(crate::scene::Imported::new(
        "copy".to_owned(),
        Arc::clone(&first.mesh),
        first.transform,
        first.summary.clone(),
    ));
    scene.move_to_plate(copy, 1);
    scene.show_plate(0);
    let doc = Doc {
        scene,
        ..Doc::default()
    };
    let mut parts = Parts::of(doc, Tool::Supports);
    let slicing = &mut parts.machine.slicing;
    let saturn = slicing
        .catalogue
        .printer(SATURN)
        .expect("ships")
        .profile
        .clone();
    (slicing.printer, slicing.printer_id) = (Some(saturn), Some(SATURN.to_owned()));
    parts
}

#[test]
fn a_plate_on_a_printer_with_no_network_is_left_to_a_file_and_holds_nothing_back() {
    let mut parts = two_printers();
    let window = parts.window();
    let routes = routes(&window, &SendSheet::default());
    assert!(
        matches!(routes[0].1, Way::Cannot(_)),
        "the Saturn lists no printer"
    );
    assert!(
        matches!(routes[1].1, Way::NoNetwork),
        "the Mars takes a drive"
    );
    let blocker = run_blocker(&window, &routes).expect("plate 1 cannot go");
    assert!(blocker.contains('1'), "{blocker}");
}

#[test]
fn a_plate_switched_off_is_not_sent_and_none_left_is_said() {
    let mut parts = two_printers();
    let key = parts.doc.scene.plates()[0].key;
    let window = parts.window();
    let sheet = SendSheet {
        skipped: [key].into_iter().collect(),
    };
    let routes = routes(&window, &sheet);
    assert!(matches!(routes[0].1, Way::Off));
    assert_eq!(run_blocker(&window, &routes), Some(tr!("send-plates-none")));
}
