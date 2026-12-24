//! `--exposure` and the flags beside it: a number typed is the number written, whatever the
//! run slices, or the run is refused (ADR 0517).

use std::fs;
use std::path::{Path, PathBuf};

use core_format::{OpenFile, SlicedFile};

use crate::support::*;

const SATURN: &str = "elegoo-saturn-4-ultra";

fn text(path: &Path) -> &str {
    path.to_str().expect("a temp path is UTF-8")
}

/// `input` sliced for the Saturn with the tests' resin and `extra`, 1 mm a layer unless said.
fn run(input: &Path, out: &Path, extra: &[&str]) -> std::process::Output {
    let resin = test_resin();
    let machine = ["--printer", SATURN, "-m", text(&resin), "-o", text(out)];
    slice(&[&[text(input)], &machine[..], extra].concat())
}

/// What the file `run` writes states of itself.
fn stated(input: &Path, extra: &[&str]) -> SlicedFile {
    let stem = input.file_stem().expect("a named input").to_string_lossy();
    let out = output_file(&format!("print-settings-{stem}.goo"));
    let output = run(input, &out, extra);
    assert!(output.status.success(), "{}", stderr(&output));
    core_pipeline::open_file(&out)
        .expect("a .goo reads back")
        .facts()
        .clone()
}

fn assert_s(got: f32, typed: f32) {
    assert!((got - typed).abs() < 1e-3, "{typed} typed, {got} written");
}

const TYPED: [&str; 6] = [
    "--exposure",
    "3.4",
    "--bottom-exposure",
    "41",
    "--lift-distance",
    "8",
];

fn assert_typed(facts: &SlicedFile) {
    assert_s(facts.exposure_s, 3.4);
    assert_s(facts.bottom_exposure_s, 41.0);
    assert_s(
        facts.stated.lift_distance_mm.expect("a .goo states it"),
        8.0,
    );
}

/// A plate file naming the box at `model` beside it.
fn plate_file(name: &str, model: &Path) -> PathBuf {
    let path = output_file(&format!("{name}.toml"));
    let text = format!("printer = \"{SATURN}\"\n[[model]]\npath = {model:?}\n");
    fs::write(&path, text).expect("the temp dir is writable");
    path
}

#[test]
fn what_is_typed_is_written_for_a_model_a_plate_file_and_a_project_alike() {
    let model = write_box_stl("typed-over", 10.0, 12, 0);
    let plate = plate_file("typed-over-plate", &model);
    let project = output_file("typed-over-project.encrust");
    let resin = test_resin();
    let saved = estimate(&[
        text(&model),
        "--printer",
        SATURN,
        "-m",
        text(&resin),
        "--stage-only",
        "--project-out",
        text(&project),
    ]);
    assert!(saved.status.success(), "{}", stderr(&saved));

    for input in [&model, &plate, &project] {
        assert_typed(&stated(input, &TYPED));
        // The resin's own table for this printer is what stands where nothing is typed.
        assert_s(stated(input, &[]).exposure_s, 2.2);
    }
}

#[test]
fn an_exposure_typed_is_written_at_any_layer_height_and_the_resins_is_carried() {
    let model = write_box_stl("typed-height", 10.0, 12, 0);
    let typed = stated(&model, &["-l", "0.1", "--exposure", "3.25"]);
    assert_s(typed.exposure_s, 3.25);
    // 2.2 s measured at 0.05 mm, along a curve of 0.1 mm penetration: 2.2 e^0.5.
    let carried = stated(&model, &["-l", "0.1"]);
    assert_s(carried.exposure_s, 2.2 * 0.5_f32.exp());
}

#[test]
fn the_plate_comes_down_as_far_as_it_is_lifted_unless_told_otherwise() {
    let model = write_box_stl("typed-lift", 10.0, 12, 0);
    let lifted = stated(&model, &["--lift-distance", "9"]).stated;
    assert_eq!(lifted.lift_distance_mm, Some(9.0));
    assert_eq!(lifted.retract_distance_mm, Some(9.0));
    let apart = ["--lift-distance", "9", "--retract-distance", "7"];
    assert_eq!(stated(&model, &apart).stated.retract_distance_mm, Some(7.0));
}

#[test]
fn a_setting_the_printer_holds_itself_is_refused_and_not_dropped() {
    let model = write_box_stl("typed-held", 10.0, 12, 0);
    let out = output_file("typed-held.goo");
    // The Saturn 4 Ultra rests around a layer; the resin's table states its lift, not its waits.
    let output = run(&model, &out, &["--light-off-delay", "9"]);
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("--light-off-delay does not apply"),
        "{}",
        stderr(&output)
    );
    assert!(!out.exists(), "nothing is written");
}

#[test]
fn a_file_cut_already_takes_no_exposure() {
    let model = write_box_stl("typed-convert", 10.0, 12, 0);
    let cut = output_file("typed-convert.goo");
    let output = run(&model, &cut, &["-l", "1"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let resin = test_resin();
    let again = output_file("typed-convert-again.goo");
    let output = encrust(&[
        "convert",
        text(&cut),
        "-o",
        text(&again),
        "--printer",
        SATURN,
        "-m",
        text(&resin),
        "--exposure",
        "3",
    ]);
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("--exposure does not apply"),
        "{}",
        stderr(&output)
    );
}
