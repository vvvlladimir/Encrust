//! Combining, labelling, cutting and splitting models on the command line before they are
//! sliced, as the window's Relief and Cut tools do.

use std::path::{Path, PathBuf};
use std::process::Output;

use crate::support::*;

/// Slices `models` at 1 mm into a PNG stack with whatever flags follow.
fn shaped(name: &str, models: &[&Path], extra: &[&str]) -> (Output, PathBuf) {
    let out = output_dir(name);
    let mut args: Vec<String> = models
        .iter()
        .map(|path| path.to_str().unwrap().to_owned())
        .collect();
    args.extend(
        [
            "--profile",
            test_panel().to_str().unwrap(),
            "--layer-height",
            "1",
            "-o",
            out.to_str().unwrap(),
        ]
        .map(str::to_owned),
    );
    args.extend(extra.iter().map(|argument| (*argument).to_owned()));
    let borrowed: Vec<&str> = args.iter().map(String::as_str).collect();
    (slice(&borrowed), out)
}

fn succeeded(output: &Output) {
    assert!(
        output.status.success(),
        "the run failed:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn a_box_less_a_smaller_one_in_its_corner_leaves_an_l_shaped_section() {
    let big = write_box_stl("model-big", 16.0, 12, 0);
    let small = write_box_stl("model-small", 10.0, 12, 0);
    let (output, out) = shaped("difference", &[&big, &small], &["--combine", "difference"]);
    succeeded(&output);
    assert!(stdout(&output).contains("Combined 2 models"));
    // 2.5 mm up, inside the 10 mm box: 256 mm² less 100, 15 600 pixels at a 0.1 mm pitch.
    let lit = lit_pixels(&out, 2);
    assert!(
        (lit as f32 - 15_600.0).abs() / 15_600.0 < 0.02,
        "a 16 mm square less a 10 mm one is 15 600 pixels, got {lit}"
    );
}

#[test]
fn a_cut_box_joined_by_dowels_is_laid_out_in_pieces() {
    let path = write_box_stl("model-cut", 16.0, 12, 0);
    let (output, _) = shaped(
        "cut",
        &[&path],
        &["--cut", "z:8", "--joint", "dowels", "--arrange"],
    );
    succeeded(&output);
    assert!(stdout(&output).contains("Cut: "), "{}", stdout(&output));
}

#[test]
fn a_cut_left_upright_with_sized_dowels_needs_no_arrange() {
    let path = write_box_stl("model-cut-upright", 16.0, 12, 0);
    let (output, _) = shaped(
        "cut-upright",
        &[&path],
        &[
            "--cut",
            "z:8",
            "--cut-upright",
            "--joint",
            "dowels",
            "--peg-size",
            "3:5",
            "--joint-clearance",
            "0.15",
        ],
    );
    succeeded(&output);
    assert!(stdout(&output).contains("Cut: "), "{}", stdout(&output));
}

#[test]
fn a_joint_size_that_is_no_size_is_refused() {
    let path = write_box_stl("model-cut-bad-peg", 16.0, 12, 0);
    let (output, _) = shaped(
        "cut-bad-peg",
        &[&path],
        &[
            "--cut",
            "z:8",
            "--arrange",
            "--joint",
            "pins",
            "--peg-size",
            "0:5",
        ],
    );
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("above nought"));
}

#[test]
fn a_cut_without_arrange_is_refused_rather_than_stacked() {
    let path = write_box_stl("model-cut-stacked", 16.0, 12, 0);
    let (output, _) = shaped("cut-stacked", &[&path], &["--cut", "z:8"]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("--arrange"));
}

#[test]
fn a_label_raised_on_the_top_of_a_box_stands_above_it() {
    let path = write_box_stl("model-label", 16.0, 12, 0);
    let (output, out) = shaped(
        "label",
        &[&path],
        &[
            "--label",
            "E",
            "--label-at",
            "8,8,16",
            "--label-height",
            "8",
        ],
    );
    succeeded(&output);
    assert!(stdout(&output).contains("Labelled"), "{}", stdout(&output));
    assert!(
        lit_pixels(&out, 16) > 0,
        "the letter stands 0.8 mm over the 16 mm top"
    );
}

#[test]
fn splitting_one_box_leaves_one_part() {
    let path = write_box_stl("model-split", 16.0, 12, 0);
    let (output, _) = shaped("split", &[&path], &["--split"]);
    succeeded(&output);
    assert!(
        stdout(&output).contains("Split into 1 parts"),
        "{}",
        stdout(&output)
    );
}

#[test]
fn a_label_on_several_models_not_combined_is_refused() {
    let first = write_box_stl("model-label-a", 16.0, 12, 0);
    let second = write_box_stl("model-label-b", 10.0, 12, 0);
    let (output, _) = shaped(
        "label-several",
        &[&first, &second],
        &["--arrange", "--label", "E", "--label-at", "8,8,16"],
    );
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("--combine"));
}

#[test]
fn models_combined_and_centred_are_joined_where_their_files_put_them_then_centred_as_one() {
    let big = write_box_stl("model-centred-big", 16.0, 12, 0);
    let beside = write_boxes_stl(
        "model-centred-beside",
        &[([10.0, 0.0, 0.0], [20.0, 10.0, 10.0])],
    );
    let panel = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/project-panel.toml");
    let out = output_dir("combined-centred");
    let output = slice(&[
        big.to_str().unwrap(),
        beside.to_str().unwrap(),
        "--profile",
        panel.to_str().unwrap(),
        "--layer-height",
        "1",
        "--combine",
        "union",
        "--center",
        "-o",
        out.to_str().unwrap(),
    ]);
    succeeded(&output);
    // 2.5 mm up: the 16 mm square and the 4 x 10 mm the box beside it reaches past, 296 mm².
    let lit = lit_pixels(&out, 2);
    assert!(
        (lit as f32 - 7_400.0).abs() / 7_400.0 < 0.02,
        "joined as the files place them, 7 400 pixels at a 0.2 mm pitch, got {lit}"
    );
}

#[test]
fn each_piece_of_a_cut_is_searched_and_lifted_on_its_own() {
    let path = write_box_stl("model-cut-lifted", 16.0, 12, 0);
    let out = output_file("model-cut-lifted.encrust");
    let output = estimate(&[
        "--json",
        path.to_str().expect("a UTF-8 path"),
        "--standard-machine",
        "--center",
        "--cut=x:109.44",
        "--arrange",
        "--orient",
        "--lift=5",
        "--project-out",
        out.to_str().expect("a UTF-8 path"),
    ]);
    succeeded(&output);
    let report = json(&output);
    let models = report["models"].as_array().expect("a model a piece");
    assert_eq!(models.len(), 2, "the cube cut in two");
    for model in models {
        assert!(
            model["oriented"].is_object(),
            "each piece searched, got {model}"
        );
    }
    let inspected = json(&encrust(&[
        "--json",
        "inspect",
        out.to_str().expect("a UTF-8 path"),
    ]));
    for object in inspected["objects"].as_array().expect("the pieces") {
        let lowest = object["min_mm"][2].as_f64().expect("a height");
        assert!(
            (lowest - 5.0).abs() < 1e-3,
            "each piece 5 mm up, got {lowest}"
        );
    }
}

#[test]
fn a_box_cut_along_a_loop_round_it_is_laid_out_in_pieces() {
    let path = write_box_stl("model-cut-loop", 16.0, 12, 0);
    let loop_points = "0,0,12 16,0,12 16,16,12 0,16,12";
    let (output, _) = shaped(
        "cut-loop",
        &[&path],
        &["--cut-loop", loop_points, "--arrange"],
    );
    succeeded(&output);
    assert!(
        stdout(&output).contains("Cut along a line of 4 points"),
        "{}",
        stdout(&output)
    );
}

#[test]
fn a_knife_beside_the_box_is_refused() {
    let path = write_box_stl("model-cut-knife-beside", 16.0, 12, 0);
    let (output, _) = shaped(
        "cut-knife-beside",
        &[&path],
        &[
            "--cut-knife",
            "40,-5,16 40,21,16",
            "--cut-toward",
            "0,0,-1",
            "--arrange",
        ],
    );
    assert!(!output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("nothing of the model on one side"),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn a_box_cut_along_a_loop_takes_dowels_across_its_seam() {
    let path = write_box_stl("model-cut-loop-dowels", 16.0, 12, 0);
    let loop_points = "0,0,10 16,0,10 16,16,10 0,16,10";
    let (output, _) = shaped(
        "cut-loop-dowels",
        &[&path],
        &["--cut-loop", loop_points, "--joint", "dowels", "--arrange"],
    );
    succeeded(&output);
    assert!(
        stdout(&output).contains("Cut: 2 fixings"),
        "{}",
        stdout(&output)
    );
}

#[test]
fn a_box_cut_along_a_loop_takes_a_key_across_its_seam() {
    let path = write_box_stl("model-cut-loop-key", 16.0, 12, 0);
    let loop_points = "0,0,10 16,0,10 16,16,10 0,16,10";
    let (output, _) = shaped(
        "cut-loop-key",
        &[&path],
        &["--cut-loop", loop_points, "--joint", "key", "--arrange"],
    );
    succeeded(&output);
    assert!(
        stdout(&output).contains("Cut: 1 fixings"),
        "{}",
        stdout(&output)
    );
}

#[test]
fn a_joint_that_does_not_fit_says_what_would() {
    let path = write_box_stl("model-cut-magnet", 16.0, 12, 0);
    let (output, _) = shaped(
        "cut-magnet-too-wide",
        &[&path],
        &[
            "--cut",
            "z:10",
            "--joint",
            "magnets",
            "--magnet-size",
            "20:2",
            "--arrange",
        ],
    );
    succeeded(&output);
    let told = stdout(&output);
    assert!(told.contains("the joint does not fit"), "{told}");
    assert!(told.contains("fits here: magnet diameter up to"), "{told}");
}

#[test]
fn a_joint_built_smaller_is_in_the_report() {
    let path = write_box_stl("model-cut-key", 16.0, 12, 0);
    let (output, _) = shaped(
        "cut-key-too-wide",
        &[&path],
        &[
            "--json",
            "--cut",
            "z:10",
            "--joint",
            "key",
            "--key-size",
            "18:2",
            "--arrange",
        ],
    );
    succeeded(&output);
    let report: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("the run answers in JSON");
    let joint = &report["joint"];
    assert_eq!(joint["placed"], 1, "{report}");
    assert_eq!(joint["changes"][0]["change"], "smaller", "{joint}");
    assert_eq!(joint["changes"][0]["size"], "key-width", "{joint}");
}

/// Two balls of radius 10 mm, 40 mm apart along X, on a rod of radius 3 mm in rings a
/// millimetre apart, united so the rod meets each ball in a fold.
fn write_dumbbell_stl(name: &str) -> PathBuf {
    use core_geometry::{Vec2, Vec3, ball, revolve, turns};
    let rings: Vec<(f32, f32)> = (0..=30).map(|mm| (mm as f32, 3.0)).collect();
    // Faces about half a millimetre across, as a sculpt's are: the painting reads them.
    let circle: Vec<Vec2> = turns(48).collect();
    let bodies = [
        ball(Vec3::new(10.0, 15.0, 10.0), 10.0, 64, 96),
        ball(Vec3::new(50.0, 15.0, 10.0), 10.0, 64, 96),
        revolve(Vec3::new(15.0, 15.0, 10.0), Vec3::X * 30.0, &rings, &circle),
    ];
    let united = core_volume::combine_exact(&bodies, core_volume::Boolean::Union)
        .expect("closed primitives unite");
    write_mesh_stl(name, &united)
}

#[test]
fn a_dumbbell_is_cut_into_its_two_halves_at_the_fewest() {
    let path = write_dumbbell_stl("model-parts");
    let (output, _) = shaped("parts", &[&path], &["--parts", "low", "--arrange"]);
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
fn every_joint_of_resin_is_built_and_its_rods_are_in_the_report() {
    let path = write_box_stl("model-cut-kinds", 20.0, 12, 0);
    for kind in ["frustum", "rod", "dovetail", "ball", "magnets"] {
        let (output, out) = shaped(
            &format!("cut-{kind}"),
            &[&path],
            &[
                "--cut",
                "z:10",
                "--joint",
                kind,
                "--joint-flip",
                "--magnet",
                "3x2",
                "--arrange",
            ],
        );
        succeeded(&output);
        let told = stdout(&output);
        assert!(!told.contains("does not fit"), "{kind}: {told}");
        assert!(out.exists(), "{kind}");
        assert_eq!(
            told.contains("cut the rods to 10.0 mm"),
            kind == "rod",
            "{told}"
        );
    }
}

#[test]
fn a_fixing_placed_by_hand_where_it_does_not_fit_says_why() {
    let path = write_box_stl("model-cut-at", 20.0, 12, 0);
    let (output, _) = shaped(
        "cut-at",
        &[&path],
        &[
            "--cut",
            "z:10",
            "--joint",
            "pins",
            "--joint-at",
            "10,10,10 0.5,10,10",
            "--arrange",
        ],
    );
    succeeded(&output);
    let told = stdout(&output);
    assert!(told.contains("1 of 2 fixings fit"), "{told}");
    assert!(told.contains("too near the edge of the cut face"), "{told}");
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
