use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use core_geometry::Vec3;
use printer_profiles::{Catalogue, MaterialProfile, PrinterTuning};

use super::*;
use crate::scene::fixtures::scene_of_boxes;
use crate::status::Status;

const MARS: &str = "elegoo-mars-3-pro";
const SATURN: &str = "elegoo-saturn-4-ultra";

/// A catalogue of its own with the Saturn and the Mars 3 Pro among the user's machines and
/// one resin measured on both.
fn both_machines() -> Catalogue {
    static RUN: AtomicU32 = AtomicU32::new(0);
    let run = RUN.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("encrust-plates-{}-{run}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut catalogue = Catalogue::with_root(&dir).expect("a missing directory reads as empty");
    let mut resin = MaterialProfile {
        name: "Grey".to_owned(),
        ..MaterialProfile::default()
    };
    for (id, exposure_s) in [(MARS, 3.2), (SATURN, 2.3)] {
        let profile = catalogue.printer(id).expect("ships").profile.clone();
        catalogue
            .save_printer(id, &profile)
            .expect("the directory is writable");
        let tuning = PrinterTuning {
            exposure_s: Some(exposure_s),
            ..PrinterTuning::default()
        };
        resin.printers.insert(id.to_owned(), tuning);
    }
    catalogue
        .save_resin("grey", &resin)
        .expect("the directory is writable");
    catalogue
}

/// A box on each of two plates, the first on the Saturn and the second on the Mars.
fn two_plates() -> Scene {
    let mut scene = scene_of_boxes(&[(Vec3::ZERO, Vec3::splat(5.0))]);
    let first = scene.objects()[0].clone();
    scene.set_plate_machine(0, on(SATURN));
    scene.add_plate();
    scene.set_plate_machine(1, on(MARS));
    let copy = scene.insert(crate::scene::Imported::new(
        "copy".to_owned(),
        Arc::clone(&first.mesh),
        first.transform,
        first.summary.clone(),
    ));
    scene.move_to_plate(copy, 1);
    scene
}

fn on(printer: &str) -> MachineIds {
    (Some(printer.to_owned()), Some("grey".to_owned()))
}

fn slicing() -> Slicing {
    Slicing {
        catalogue: both_machines(),
        ..Slicing::default()
    }
}

fn plate(scene: &Scene, index: u32) -> ScenePlate {
    scene.plates()[index as usize].clone()
}

#[test]
fn a_plate_brought_to_the_front_brings_its_printer_and_resin() {
    let (scene, mut slicing) = (two_plates(), slicing());
    slicing.follow(&plate(&scene, 0));
    let saturn_exposure_s = slicing.material.exposure_s;

    let followed = slicing.follow(&plate(&scene, 1));

    assert!(followed.taken, "the plate under it is drawn again");
    assert_eq!(followed.named, None, "the plate names what is in hand");
    assert_eq!(slicing.printer_id.as_deref(), Some(MARS));
    assert!(
        slicing.material.exposure_s > saturn_exposure_s,
        "the resin is retuned to the Mars: 3.2 s against 2.3 s"
    );
}

#[test]
fn a_plate_left_keeps_its_print_settings_until_it_is_back() {
    let (scene, mut slicing) = (two_plates(), slicing());
    slicing.follow(&plate(&scene, 0));
    slicing.material.exposure_s = 9.0;

    slicing.follow(&plate(&scene, 1));
    assert_ne!(
        slicing.material.exposure_s, 9.0,
        "the Mars plate has its own"
    );
    slicing.follow(&plate(&scene, 0));

    assert_eq!(
        slicing.material.exposure_s, 9.0,
        "the Saturn plate's edit is back"
    );
}

#[test]
fn a_printer_picked_becomes_the_plates() {
    let (scene, mut slicing) = (two_plates(), slicing());
    slicing.follow(&plate(&scene, 0));
    let mars = slicing
        .catalogue
        .printer(MARS)
        .expect("added")
        .profile
        .clone();
    slicing.set_printer(mars, Some(MARS.to_owned()));

    let followed = slicing.follow(&plate(&scene, 0));

    assert_eq!(followed.named, Some(on(MARS)));
    assert!(!followed.taken, "what is in hand stays in hand");
}

#[test]
fn a_plate_on_a_printer_not_here_keeps_the_one_in_hand() {
    let (mut scene, mut slicing) = (two_plates(), slicing());
    slicing.follow(&plate(&scene, 0));
    scene.set_plate_machine(1, on("someone-elses-0a1b2c3d"));

    let followed = slicing.follow(&plate(&scene, 1));

    assert_eq!(slicing.printer_id.as_deref(), Some(SATURN));
    assert_eq!(
        followed.named,
        Some(on(SATURN)),
        "the plate takes the one in hand"
    );
}

#[test]
fn every_plate_is_cut_on_its_own_printer_into_its_container() {
    let (scene, mut slicing) = (two_plates(), slicing());
    slicing.follow(&plate(&scene, 0));
    let dir = std::env::temp_dir().join(format!("encrust-plates-out-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("the temporary directory is writable");
    let mut status = Status::default();

    let queued = slicing.start_all(&scene, &dir.join("run.goo"), None, &mut status);

    assert_eq!(queued, 2, "{status:?}");
    let waiting: Vec<(u32, PathBuf)> = (slicing.queued.iter())
        .map(|queued| (queued.plate, queued.output.clone()))
        .collect();
    assert_eq!(
        waiting,
        [(1, dir.join("run-plate-2.ctb"))],
        "the Mars plate waits, in the Mars 3 Pro's container"
    );
    assert!(slicing.start_queued(&scene, &mut status), "{status:?}");
    assert_eq!(
        slicing.printer_id.as_deref(),
        Some(SATURN),
        "the plate in front keeps its printer"
    );
}

/// BUG: Slice all filled `{printer}` with the printer in hand, so the Mars plate's file was
/// named after the Saturn.
#[test]
fn each_plates_file_is_named_after_its_own_printer() {
    let (scene, mut slicing) = (two_plates(), slicing());
    slicing.follow(&plate(&scene, 0));

    let stems = crate::file_name::plate_stems(&scene, &mut slicing, "{printer}");

    let name = |id: &str| {
        slicing
            .catalogue
            .printer(id)
            .expect("ships")
            .profile
            .name
            .clone()
    };
    assert_eq!(stems, [name(SATURN), name(MARS)]);
    assert_eq!(
        slicing.printer_id.as_deref(),
        Some(SATURN),
        "the hand is put back"
    );
}

#[test]
fn a_plate_whose_printer_is_not_here_holds_every_plate_back_before_any_is_cut() {
    let (mut scene, mut slicing) = (two_plates(), slicing());
    slicing.follow(&plate(&scene, 0));
    scene.set_plate_machine(1, on("someone-elses-0a1b2c3d"));

    let blocker = slicing
        .every_plate_blocker(&scene)
        .expect("plate 2 cannot be cut");

    assert!(
        blocker.contains('2'),
        "the plate is named by its number: {blocker}"
    );
}

#[test]
fn plates_on_printers_of_other_containers_share_no_extension() {
    let (scene, mut slicing) = (two_plates(), slicing());
    slicing.follow(&plate(&scene, 0));
    assert_eq!(
        slicing.every_plate_extension(&scene),
        None,
        "the Mars plate is a .ctb"
    );
}

#[test]
fn a_plate_left_on_a_container_picked_for_it_is_written_into_it() {
    let (scene, mut slicing) = (two_plates(), slicing());
    slicing.follow(&plate(&scene, 1));
    let picked = SlicedFormat::choices_for(slicing.printer.as_ref().expect("the Mars"))
        .find(|format| format.extension() != "ctb")
        .expect("the Mars 3 Pro reads more than one container");
    slicing.set_format(picked);
    slicing.follow(&plate(&scene, 0));

    assert_eq!(
        slicing.extension_of(&plate(&scene, 1)),
        Some(picked.extension())
    );
}

/// BUG: a plate on the printer in hand took the container in hand, not the one picked for it.
#[test]
fn a_plate_on_the_printer_in_hand_keeps_the_container_picked_for_it() {
    let (mut scene, mut slicing) = (two_plates(), slicing());
    scene.set_plate_machine(0, on(MARS));
    slicing.follow(&plate(&scene, 1));
    let in_hand = slicing.format;
    let picked = SlicedFormat::choices_for(slicing.printer.as_ref().expect("the Mars"))
        .find(|format| *format != in_hand)
        .expect("the Mars 3 Pro reads more than one container");
    slicing.set_format(picked);
    slicing.follow(&plate(&scene, 0));

    assert_eq!(
        slicing.extension_of(&plate(&scene, 1)),
        Some(picked.extension())
    );
}

/// BUG: a plate out of sight was cut without its own machine's checks, layers its firmware
/// cannot step by included.
#[test]
fn a_plate_its_own_printer_cannot_read_holds_every_plate_back_before_any_is_cut() {
    let (scene, mut slicing) = (two_plates(), slicing());
    slicing.follow(&plate(&scene, 1));
    slicing.adaptive = Some(core_slicer::AdaptiveSettings::default());
    slicing.follow(&plate(&scene, 0));
    let mut status = Status::default();

    let queued = slicing.start_all(&scene, &PathBuf::from("/tmp/run.goo"), None, &mut status);

    assert_eq!(queued, 0, "nothing is cut");
    assert!(
        matches!(&status, Status::Error(why) if why.contains('2')),
        "plate 2 is named: {status:?}"
    );
}

/// A run over both plates into `name`, its first held back for want of memory.
fn held_back_run(name: &str) -> (Scene, Slicing, Status) {
    let (scene, mut slicing) = (two_plates(), slicing());
    slicing.follow(&plate(&scene, 0));
    let output = std::env::temp_dir().join(format!("encrust-{}-{name}.goo", std::process::id()));
    let mut status = Status::Idle;
    slicing.start_all(&scene, &output, None, &mut status);
    slicing.job.take().expect("the first plate is being cut");
    slicing.hold_back(core_engine::Shortage {
        needs_bytes: 900 << 20,
        free_bytes: 500 << 20,
    });
    (scene, slicing, status)
}

#[test]
fn a_run_held_back_goes_on_from_the_same_plate_when_asked_all_the_same() {
    let (scene, mut slicing, mut status) = held_back_run("held-on");
    let held = slicing.held_back().expect("it waits for an answer");
    let figures = held.figures();
    assert!(
        figures.contains("900") && figures.contains("500"),
        "{figures}"
    );
    assert!(slicing.queued.is_empty(), "the rest waits with it");

    slicing.slice_anyway(&scene, &mut status);
    assert!(slicing.job.take().is_some(), "{status:?}");
    assert!(slicing.held_back().is_none());
    let left: Vec<u32> = slicing.queued.iter().map(|queued| queued.plate).collect();
    assert_eq!(left, [1], "the second plate follows the first");
}

#[test]
fn a_run_held_back_and_put_away_cuts_nothing_more() {
    let (scene, mut slicing, mut status) = held_back_run("held-off");
    slicing.put_held_back_away();
    slicing.slice_anyway(&scene, &mut status);
    assert!(slicing.job.is_none() && slicing.queued.is_empty());
}

#[test]
fn a_new_slice_takes_the_place_of_one_held_back() {
    let (scene, mut slicing, _) = held_back_run("held-over");
    let output = std::env::temp_dir().join(format!("encrust-{}-over.goo", std::process::id()));
    slicing.start(&scene, 0, output).expect("the plate is cut");
    assert!(slicing.held_back().is_none());
    assert!(slicing.queued.is_empty(), "the old run does not follow it");
}
