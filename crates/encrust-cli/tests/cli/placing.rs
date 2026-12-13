//! `--mirror`, `--move`, `--copies`, `--mirror-copy` and `--array`: the window's Position
//! moves, Duplicate and Array, each an edit of the project written (ADR 0459, 0489).

use core_engine::project::{Project, load};
use core_geometry::Transform;

use crate::support::*;

/// A 10 mm cube staged with `args`, and the plate the run wrote.
fn placed(name: &str, args: &[&str]) -> Project {
    let cube = write_box_stl(name, 10.0, 12, 0);
    let out = output_file(&format!("{name}.encrust"));
    let mut all = vec![
        cube.to_str().expect("a UTF-8 path"),
        "--project-out",
        out.to_str().expect("a UTF-8 path"),
    ];
    all.extend_from_slice(args);
    let output = estimate(&all);
    assert!(output.status.success(), "{}", stderr(&output));
    load(&out).expect("the project written reads back")
}

fn transforms(project: &Project) -> Vec<Transform> {
    (project.manifest.objects.iter())
        .map(|object| object.transform)
        .collect()
}

/// Asserts no two of the 10 mm cubes `project` stands, unturned, share room.
fn none_meet(project: &Project) {
    let corners: Vec<[f32; 2]> = (transforms(project).iter())
        .map(|transform| [transform.translation.x, transform.translation.y])
        .collect();
    for (index, one) in corners.iter().enumerate() {
        for other in &corners[index + 1..] {
            let apart = (one[0] - other[0]).abs().max((one[1] - other[1]).abs());
            assert!(apart >= 10.0, "two cubes meet: {corners:?}");
        }
    }
}

#[test]
fn copies_stand_on_free_room_each_clear_of_the_others() {
    let project = placed("copied-cube", &["--copies", "2"]);
    assert_eq!(transforms(&project).len(), 3, "the cube and two copies");
    none_meet(&project);
}

#[test]
fn a_mirrored_copy_stands_beside_the_model_turned_inside_out() {
    let project = placed("mirror-copied-cube", &["--mirror-copy", "x"]);
    let scales: Vec<f32> = (transforms(&project).iter())
        .map(|transform| transform.scale.x)
        .collect();
    assert_eq!(scales.len(), 2, "the cube and its mirrored copy");
    assert!(
        scales[0] > 0.0 && scales[1] < 0.0,
        "only the copy is mirrored across X, got {scales:?}"
    );
}

#[test]
fn an_array_lays_a_grid_of_the_model_the_model_in_it() {
    let project = placed("arrayed-cube", &["--array", "3x2"]);
    assert_eq!(transforms(&project).len(), 6, "three columns of two rows");
    none_meet(&project);
}

#[test]
fn an_array_of_no_cells_is_refused() {
    let cube = write_box_stl("arrayed-nothing", 10.0, 12, 0);
    let output = estimate(&[cube.to_str().expect("a UTF-8 path"), "--array", "0x2"]);
    assert!(!output.status.success());
    assert!(stderr(&output).contains("--array"), "{}", stderr(&output));
}

#[test]
fn a_move_shifts_the_model_by_that_much() {
    let still = transforms(&placed("unmoved-cube", &[]))[0];
    let moved = transforms(&placed("moved-cube", &["--move", "5,-2,0"]))[0];
    let by = moved.translation - still.translation;
    assert!(
        (by.x - 5.0).abs() < 1e-4 && (by.y + 2.0).abs() < 1e-4 && by.z.abs() < 1e-4,
        "moved by 5,-2,0 mm, got {by:?}"
    );
}

#[test]
fn a_mirror_turns_the_model_inside_out_across_its_axis() {
    let still = transforms(&placed("unmirrored-cube", &[]))[0];
    let mirrored = transforms(&placed("mirrored-cube", &["--mirror", "x"]))[0];
    let handedness =
        |transform: Transform| transform.scale.x * transform.scale.y * transform.scale.z;
    assert!(
        handedness(still) * handedness(mirrored) < 0.0,
        "a mirror flips the model's handedness: {still:?} then {mirrored:?}"
    );
}

/// Asserts the 10 mm cube `project` stands is centred over the standard printer's plate.
fn centred_on_the_standard_plate(project: &Project) {
    let catalogue = printer_profiles::Catalogue::bundled().expect("the shipped catalogue reads");
    let plate = (catalogue.printer(printer_profiles::STANDARD_PRINTER))
        .expect("the standard printer ships")
        .profile
        .build_volume;
    // The cube's file stands it from its origin, so its middle is 5 mm on from its translation.
    let at = transforms(project)[0].translation + core_geometry::Vec3::new(5.0, 5.0, 0.0);
    let middle = (plate.x / 2.0, plate.y / 2.0);
    assert!(
        (at.x - middle.0).abs() < 0.5 && (at.y - middle.1).abs() < 0.5,
        "the cube's middle over the plate's, {middle:?} mm, got {at:?}"
    );
}

#[test]
fn the_standard_machine_centres_a_model_on_the_standard_printers_plate() {
    let project = placed("standard-cube", &["--standard-machine", "--center"]);
    centred_on_the_standard_plate(&project);
}

#[test]
fn with_no_printer_centring_stands_a_model_on_the_standard_printers_plate() {
    let project = placed("unprinted-cube", &["--center"]);
    centred_on_the_standard_plate(&project);
}

#[test]
fn a_file_is_never_written_on_the_standard_machine() {
    let cube = write_box_stl("standard-unwritten", 10.0, 12, 0);
    let out = output_file("standard-unwritten.goo");
    let output = slice(&[
        cube.to_str().expect("a UTF-8 path"),
        "--standard-machine",
        "-o",
        out.to_str().expect("a UTF-8 path"),
    ]);
    assert!(
        !output.status.success(),
        "slicing on the standard machine is refused"
    );
    assert!(!out.exists(), "nothing written");
}

#[test]
fn centring_stands_a_model_in_the_middle_of_the_plate_inset() {
    let catalogue = printer_profiles::Catalogue::bundled().expect("the shipped catalogue reads");
    let printer = &catalogue
        .printer("elegoo-mars-2")
        .expect("the Mars 2 ships with an inset")
        .profile;
    let [low, high] = printer.usable_area_mm();
    let resin = test_resin();
    let material = format!("--material={}", resin.display());
    let project = placed(
        "inset-cube",
        &["--printer", "elegoo-mars-2", &material, "--center"],
    );
    let at = transforms(&project)[0].translation + core_geometry::Vec3::new(5.0, 5.0, 0.0);
    let middle = ((low[0] + high[0]) / 2.0, (low[1] + high[1]) / 2.0);
    assert!(
        (at.x - middle.0).abs() < 1e-3 && (at.y - middle.1).abs() < 1e-3,
        "the cube's middle over the inset's, {middle:?} mm, got {at:?}"
    );
}
