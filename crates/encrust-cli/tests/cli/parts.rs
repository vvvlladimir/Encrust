//! Cutting a model into parts on the command line, found by painting or along loops given,
//! as the window's Parts mode does.

use std::path::PathBuf;

use crate::modelling::{shaped, shaped_on, succeeded};
use crate::support::*;

/// Two balls of radius 10 mm, 40 mm apart along X, on a rod of radius 3 mm in rings a
/// millimetre apart, united so the rod meets each ball in a fold.
pub fn write_dumbbell_stl(name: &str) -> PathBuf {
    use core_geometry::{Vec2, Vec3, ball, revolve, roughened, turns};
    let rings: Vec<(f32, f32)> = (0..=30).map(|mm| (mm as f32, 3.0)).collect();
    // Faces about half a millimetre across and up to 0.05 mm astray, as a sculpt's are: the
    // painting reads them, and a turned body's repeated faces would leave its ties to an ulp.
    let circle: Vec<Vec2> = turns(48).collect();
    let rough = |mesh, seed: u32| roughened(mesh, 0.05, 3 + seed);
    let bodies = [
        rough(ball(Vec3::new(10.0, 15.0, 10.0), 10.0, 64, 96), 0),
        rough(ball(Vec3::new(50.0, 15.0, 10.0), 10.0, 64, 96), 1),
        rough(
            revolve(Vec3::new(15.0, 15.0, 10.0), Vec3::X * 30.0, &rings, &circle),
            2,
        ),
    ];
    let united = core_volume::combine_exact(&bodies, core_volume::Boolean::Union)
        .expect("closed primitives unite");
    write_mesh_stl(name, &united)
}

#[test]
fn a_dumbbell_is_cut_into_its_two_halves_at_the_fewest() {
    let path = write_dumbbell_stl("model-parts");
    let (output, _) = shaped_on(
        &whole_panel(),
        "parts",
        &[&path],
        &["--parts", "low", "--arrange"],
    );
    succeeded(&output);
    assert!(
        stdout(&output).contains("Cut into 2 parts"),
        "{}",
        stdout(&output)
    );
}

#[test]
fn a_box_with_no_part_to_cut_off_is_refused() {
    let path = write_box_stl("model-parts-box", 16.0, 12, 0);
    let (output, _) = shaped("parts-box", &[&path], &["--parts", "low"]);
    assert!(!output.status.success());
    assert!(stderr(&output).contains("one part"), "{}", stderr(&output));
}

#[test]
fn a_number_for_a_precision_is_refused_before_the_run() {
    let path = write_box_stl("model-parts-precision", 16.0, 12, 0);
    let (output, _) = shaped("parts-precision", &[&path], &["--parts", "0.5"]);
    assert!(!output.status.success());
    assert!(
        stderr(&output).contains("a precision is"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn a_box_is_cut_into_parts_along_the_loops_in_a_file() {
    let path = write_box_stl("model-parts-loops", 16.0, 12, 0);
    let ring = |z: f32| format!("[[0,0,{z}],[16,0,{z}],[16,16,{z}],[0,16,{z}]]");
    let loops = path.with_extension("json");
    std::fs::write(&loops, format!("[[{}], [{}]]", ring(5.0), ring(11.0)))
        .expect("the temporary folder takes a file");
    let loops = loops.to_string_lossy().into_owned();
    let (output, _) = shaped("parts-loops", &[&path], &["--parts-loops", &loops]);
    succeeded(&output);
    assert!(
        stdout(&output).contains("Cut into 3 parts"),
        "{}",
        stdout(&output)
    );
}

#[test]
fn a_loops_file_that_is_not_loops_is_refused() {
    let path = write_box_stl("model-parts-loops-bad", 16.0, 12, 0);
    let loops = path.with_extension("json");
    std::fs::write(&loops, "{\"loops\": 3}").expect("the temporary folder takes a file");
    let loops = loops.to_string_lossy().into_owned();
    let (output, _) = shaped("parts-loops-bad", &[&path], &["--parts-loops", &loops]);
    assert!(!output.status.success());
    assert!(
        stderr(&output).contains("reading the loops"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn fixings_are_not_placed_by_hand_on_the_cuts_between_parts() {
    let path = write_box_stl("model-parts-at", 20.0, 12, 0);
    let (output, _) = shaped(
        "parts-at",
        &[&path],
        &[
            "--parts",
            "middle",
            "--joint",
            "pins",
            "--joint-at",
            "1,1,1",
            "--arrange",
        ],
    );
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("--joint-at"));
}

#[test]
fn a_loop_given_with_a_joint_of_its_own_is_joined_by_it_alone() {
    let path = write_box_stl("model-parts-own", 16.0, 12, 0);
    let ring = |z: f32| format!("[[0,0,{z}],[16,0,{z}],[16,16,{z}],[0,16,{z}]]");
    let loops = format!(
        r#"[[{}], {{"rings": [{}], "joints": {{"kind": "pins", "at": [[8,8,11]]}}}}]"#,
        ring(5.0),
        ring(11.0)
    );
    let (output, _) = shaped(
        "parts-own",
        &[&path],
        &["--parts-loops", &loops, "--arrange"],
    );
    succeeded(&output);
    assert!(
        stdout(&output).contains("Cut into 3 parts: 1 fixings"),
        "the upper seam alone takes its one pin: {}",
        stdout(&output)
    );
}

#[test]
fn the_loops_parts_finds_are_written_and_cut_along_again() {
    let path = write_dumbbell_stl("model-parts-out");
    let written = path.with_extension("loops.json");
    let written_arg = written.to_string_lossy().into_owned();
    let (output, _) = shaped_on(
        &whole_panel(),
        "parts-out",
        &[&path],
        &[
            "--parts",
            "low",
            "--parts-loops-out",
            &written_arg,
            "--arrange",
        ],
    );
    succeeded(&output);
    let loops: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&written).expect("the run writes the loops"))
            .expect("as JSON");
    assert_eq!(
        loops.as_array().map(Vec::len),
        Some(1),
        "one loop parts two halves: {loops}"
    );
    let (again, _) = shaped_on(
        &whole_panel(),
        "parts-out-again",
        &[&path],
        &["--parts-loops", &written_arg, "--arrange"],
    );
    succeeded(&again);
    assert!(
        stdout(&again).contains("Cut into 2 parts"),
        "{}",
        stdout(&again)
    );
}

#[test]
fn loops_are_written_only_of_a_cut_into_parts_found() {
    let path = write_box_stl("model-parts-out-alone", 16.0, 12, 0);
    let (output, _) = shaped(
        "parts-out-alone",
        &[&path],
        &["--parts-loops-out", "loops.json"],
    );
    assert!(!output.status.success());
    assert!(stderr(&output).contains("--parts"), "{}", stderr(&output));
}

#[test]
fn a_cut_into_parts_says_in_json_what_it_came_to() {
    let path = write_box_stl("model-parts-json", 16.0, 12, 0);
    // The box lands over the middle of the standard plate, its low corner here.
    let [x, y] = STANDARD_MIDDLE_MM.map(|middle| middle - 8.0);
    let ring = |z: f32| {
        let (far_x, far_y) = (x + 16.0, y + 16.0);
        format!("[[{x},{y},{z}],[{far_x},{y},{z}],[{far_x},{far_y},{z}],[{x},{far_y},{z}]]")
    };
    let loops = format!(
        r#"[[{}], {{"rings": [{}], "joints": {{"kind": "pins", "at": [[30, 30, 11]]}}}}]"#,
        ring(5.0),
        ring(11.0)
    );
    let output = estimate(&[
        "--json",
        path.to_str().expect("a UTF-8 path"),
        "--standard-machine",
        "--parts-loops",
        &loops,
        "--arrange",
    ]);
    succeeded(&output);
    let report = json(&output);
    let models = report["models"].as_array().expect("a model a part");
    assert_eq!(models.len(), 3, "two loops cut the box in three");
    for model in models {
        let cut = &model["parts_cut"];
        assert_eq!(cut["pieces"].as_array().map(Vec::len), Some(3), "{model}");
        assert_eq!(cut["failed_loops"], serde_json::json!([]), "{model}");
        let joint = &cut["joints"][0];
        assert_eq!(joint["loop_number"], 2, "{joint}");
        assert_eq!(joint["spots"][0]["refused"], "off-face", "{joint}");
    }
    let holding: Vec<_> = (models.iter())
        .filter_map(|model| model["parts_cut"]["loops"].as_array())
        .collect();
    assert_eq!(
        holding.len(),
        1,
        "the loops are held once, by the first part"
    );
    let numbers: Vec<_> = holding[0]
        .iter()
        .map(|looped| &looped["loop_number"])
        .collect();
    assert_eq!(numbers, [1, 2], "each loop by its number from 1");
    let first: Vec<f64> = (holding[0][1]["points_mm"][0].as_array())
        .map(|at| at.iter().filter_map(serde_json::Value::as_f64).collect())
        .unwrap_or_default();
    let given = [f64::from(x), f64::from(y), 11.0];
    assert!(
        first.len() == 3
            && first
                .iter()
                .zip(given)
                .all(|(at, want)| (at - want).abs() < 1e-3),
        "each as it was given, {given:?}, got {first:?}"
    );
}

#[test]
fn loops_are_written_of_one_model_only() {
    let first = write_box_stl("model-parts-out-first", 16.0, 12, 0);
    let second = write_box_stl("model-parts-out-second", 16.0, 12, 0);
    let (output, _) = shaped(
        "parts-out-two",
        &[&first, &second],
        &["--parts", "low", "--parts-loops-out", "loops.json"],
    );
    assert!(!output.status.success());
    assert!(
        stderr(&output).contains("the loops of one model, and there are 2"),
        "{}",
        stderr(&output)
    );
}
