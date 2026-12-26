use std::io::Cursor;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use printer_profiles::Catalogue;

use super::*;
use crate::panels::fixtures::Parts;
use crate::plate::BuildPlate;
use crate::scene::fixtures::scene_of_boxes;
use crate::state::Doc;
use crate::workspace::Tool;
use core_geometry::Vec3;

const SATURN: &str = "elegoo-saturn-4-ultra";
const MARS: &str = "elegoo-mars-4-ultra";

/// The shipped catalogue over a profile directory of its own, with the machines `ids` added
/// to the user's, as Machine and resin adds them.
pub(super) fn with_machines(ids: &[&str]) -> Catalogue {
    static RUN: AtomicU32 = AtomicU32::new(0);
    let run = RUN.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("encrust-project-{}-{run}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut catalogue = Catalogue::with_root(&dir).expect("a missing directory reads as empty");
    for id in ids {
        let profile = catalogue.printer(id).expect("ships").profile.clone();
        catalogue
            .save_printer(id, &profile)
            .expect("the directory is writable");
    }
    catalogue
}

fn stand_on(window: &mut Window, id: &str) {
    let profile = window
        .machine
        .slicing
        .catalogue
        .printer(id)
        .expect("the printer ships")
        .profile
        .clone();
    crate::profiles::apply_printer(window, profile, Some(id.to_owned()));
}

/// The plate as a project file handed over in memory, as a drop or a browser hands it.
fn saved(window: &Window) -> Handed {
    let mut bytes = Cursor::new(Vec::new());
    core_engine::project::write_to(&mut bytes, &captured(window))
        .expect("a project in memory writes");
    Handed::bytes("saved.encrust", Arc::from(bytes.into_inner()))
}

/// A project saved on `saved_on`, opened by a user who has `yours` and works on `working_on`.
fn opened(saved_on: &str, yours: &[&str], working_on: &str) -> Parts {
    let mut parts = Parts::of(Doc::default(), Tool::Supports);
    parts.machine.slicing.catalogue = with_machines(&[saved_on]);
    let file = saved(&{
        let mut window = parts.window();
        stand_on(&mut window, saved_on);
        window
    });
    parts.machine.slicing.catalogue = with_machines(yours);
    let mut window = parts.window();
    stand_on(&mut window, working_on);
    open(&mut window, &file);
    parts
}

fn plate_of(id: &str) -> BuildPlate {
    let catalogue = Catalogue::bundled().expect("the shipped profiles read");
    BuildPlate::from_profile(&catalogue.printer(id).expect("ships").profile)
}

#[test]
fn a_project_saved_on_another_machine_of_the_users_stands_the_plate_under_it() {
    let parts = opened(SATURN, &[SATURN, MARS], MARS);

    assert_eq!(parts.machine.slicing.printer_id.as_deref(), Some(SATURN));
    assert_eq!(
        parts.doc.plate,
        plate_of(SATURN),
        "the plate is the {SATURN}'s, the one its layers are cut for"
    );
}

#[test]
fn a_project_from_a_machine_the_user_does_not_have_opens_on_the_one_in_hand() {
    let parts = opened(SATURN, &[MARS], MARS);

    assert_eq!(parts.machine.slicing.printer_id.as_deref(), Some(MARS));
    assert_eq!(parts.doc.plate, plate_of(MARS), "the {MARS}'s plate stays");
}

#[test]
fn a_project_dropped_over_unsaved_models_asks_before_it_replaces_them() {
    let mut parts = opened(SATURN, &[SATURN], SATURN);
    let file = saved(&parts.window());
    parts.doc.scene = scene_of_boxes(&[(Vec3::ZERO, Vec3::ONE)]);
    let mut window = parts.window();

    open(&mut window, &file);

    assert_eq!(window.doc.scene.objects().len(), 1, "the models stay");
    let Some(asking @ Asking::Open(_)) = window.doc.project.asking.take() else {
        panic!("the window asks before opening");
    };
    go_on(&egui::Context::default(), &mut window, asking);
    assert!(window.doc.scene.is_empty(), "opened without saving");
}

#[test]
fn a_project_dropped_on_a_plate_without_models_opens_at_once() {
    let mut parts = opened(SATURN, &[SATURN, MARS], MARS);
    let file = saved(&parts.window());
    let mut window = parts.window();
    stand_on(&mut window, SATURN);

    open(&mut window, &file);

    assert!(
        window.doc.project.asking.is_none(),
        "nothing to lose, nothing asked"
    );
}

fn plate_of_one_box() -> Parts {
    let mut parts = Parts::of(Doc::default(), Tool::Supports);
    parts.doc.scene = scene_of_boxes(&[(Vec3::ZERO, Vec3::ONE)]);
    parts
}

#[test]
fn a_recovered_plate_is_unsaved_under_the_file_it_belonged_to() {
    let copy = std::env::temp_dir().join(format!("encrust-recover-{}.encrust", std::process::id()));
    core_engine::project::save(&copy, &captured(&plate_of_one_box().window()))
        .expect("the temporary folder is writable");
    let mut parts = Parts::of(Doc::default(), Tool::Supports);
    let mut window = parts.window();
    let belonged = PathBuf::from("ring.encrust");

    assert!(recover(&mut window, &copy, Some(belonged.clone())));

    assert_eq!(window.doc.scene.objects().len(), 1, "the box comes back");
    assert_eq!(
        window.doc.project.path,
        Some(belonged),
        "Save writes to its file"
    );
    assert!(unsaved(&window).is_some(), "closing still asks");
    assert!(
        window
            .machine
            .recent
            .files()
            .iter()
            .all(|file| file.path != copy),
        "the copy is not a file the user opened"
    );
    let _ = std::fs::remove_file(copy);
}

#[test]
fn a_plate_that_matches_its_file_or_holds_nothing_has_nothing_to_copy() {
    let mut parts = Parts::of(Doc::default(), Tool::Supports);
    assert!(unsaved(&parts.window()).is_none(), "an empty plate");

    let mut parts = plate_of_one_box();
    let mut window = parts.window();
    assert!(unsaved(&window).is_some(), "a box never saved");
    mark_saved(&mut window);
    assert!(unsaved(&window).is_none(), "a box as it was saved");
}

#[test]
fn only_work_not_saved_holds_the_window_open() {
    let mut parts = plate_of_one_box();
    let mut window = parts.window();
    mark_saved(&mut window);
    assert!(!hold_open(&mut window), "a box as it was saved");
    assert!(window.doc.project.asking.is_none(), "nothing asked");

    window.doc.scene = scene_of_boxes(&[(Vec3::ZERO, Vec3::ONE), (Vec3::ONE, Vec3::ONE)]);
    assert!(hold_open(&mut window), "a box more than the file has");
    assert!(matches!(window.doc.project.asking, Some(Asking::Close)));

    window.doc.project.asking = None;
    window.doc.project.closing = true;
    assert!(!hold_open(&mut window), "closing without saving was chosen");
}

/// A file of its own in the temporary folder for the test `name`.
fn temporary_project(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("encrust-{name}-{}.encrust", std::process::id()))
}

/// Polls the write under way until it ends, at most 10 s.
fn finish_writing(window: &mut Window) {
    let ctx = egui::Context::default();
    for _ in 0..1000 {
        if !writing::poll(&ctx, window) {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    panic!("a one-box project writes well within 10 s");
}

#[test]
fn a_save_is_told_while_it_is_written_and_counts_as_saved_once_on_disk() {
    let path = temporary_project("saving");
    let mut parts = plate_of_one_box();
    let mut window = parts.window();

    writing::start(&mut window, path.clone(), None);

    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned());
    assert_eq!(
        window.doc.project.writing(),
        name,
        "its card names the file"
    );
    finish_writing(&mut window);
    assert_eq!(window.doc.project.writing(), None, "the card goes");
    assert!(path.exists(), "the project is on disk");
    assert!(!is_dirty(&window), "the plate matches its file");
    assert_eq!(window.doc.project.path, Some(path.clone()));
    assert!(!window.machine.status.is_error());
    let _ = std::fs::remove_file(path);
}

#[test]
fn save_and_start_over_waits_for_the_file_to_be_written() {
    let path = temporary_project("save-and-new");
    let mut parts = plate_of_one_box();
    let mut window = parts.window();

    writing::start(&mut window, path.clone(), Some(Asking::NewProject));

    assert_eq!(
        window.doc.scene.objects().len(),
        1,
        "kept while it is written"
    );
    finish_writing(&mut window);
    assert!(window.doc.scene.is_empty(), "started over once on disk");
    let _ = std::fs::remove_file(path);
}

#[test]
fn a_plate_moved_while_it_was_written_asks_again_before_it_goes() {
    let path = temporary_project("moved-while-saving");
    let mut parts = plate_of_one_box();
    let mut window = parts.window();

    writing::start(&mut window, path.clone(), Some(Asking::NewProject));
    window.doc.scene = scene_of_boxes(&[(Vec3::ZERO, Vec3::ONE), (Vec3::ONE, Vec3::ONE)]);
    finish_writing(&mut window);

    assert_eq!(window.doc.scene.objects().len(), 2, "nothing thrown away");
    assert!(
        matches!(window.doc.project.asking, Some(Asking::NewProject)),
        "the question stands again"
    );
    let _ = std::fs::remove_file(path);
}

#[test]
fn a_save_asked_for_while_one_is_written_writes_the_plate_again_once_that_one_is_on_disk() {
    let path = temporary_project("saved-twice");
    let mut parts = plate_of_one_box();
    let mut window = parts.window();

    writing::start(&mut window, path.clone(), None);
    window.doc.scene = scene_of_boxes(&[(Vec3::ZERO, Vec3::ONE), (Vec3::ONE, Vec3::ONE)]);
    save_open(&mut window);
    finish_writing(&mut window);

    assert!(!is_dirty(&window), "the moved plate is the one on disk");
    assert_eq!(window.doc.project.path, Some(path.clone()));
    let _ = std::fs::remove_file(path);
}

#[test]
fn a_write_that_fails_says_why_and_leaves_the_plate_unsaved() {
    let path = temporary_project("no-folder").join("plate.encrust");
    let mut parts = plate_of_one_box();
    let mut window = parts.window();

    writing::start(&mut window, path, Some(Asking::NewProject));
    finish_writing(&mut window);

    assert!(window.machine.status.is_error());
    assert!(is_dirty(&window), "still unsaved");
    assert_eq!(window.doc.scene.objects().len(), 1, "nothing thrown away");
}
