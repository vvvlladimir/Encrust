//! A cut across a plane at any angle, by its direction or through three points.

use crate::modelling::{shaped, succeeded};
use crate::support::*;

/// The size of each object of a project, mm, as `inspect` reads it.
fn sizes(project: &std::path::Path) -> Vec<[f64; 3]> {
    let inspected = json(&encrust(&[
        "--json",
        "inspect",
        project.to_str().expect("a UTF-8 path"),
    ]));
    let objects = inspected["objects"].as_array().expect("the pieces");
    objects
        .iter()
        .map(|object| {
            let corner = |key: &str, axis: usize| object[key][axis].as_f64().expect("a corner");
            [0, 1, 2].map(|axis| corner("max_mm", axis) - corner("min_mm", axis))
        })
        .collect()
}

/// Cuts a 16 mm box upright across `flags`' plane and answers the size of each piece.
fn cut_box(name: &str, flags: &[&str]) -> Vec<[f64; 3]> {
    let path = write_box_stl(&format!("model-{name}"), 16.0, 12, 0);
    let project = output_file(&format!("{name}.encrust"));
    let mut extra = vec![
        "--cut-upright",
        "--project-out",
        project.to_str().expect("a UTF-8 path"),
    ];
    extra.extend(flags);
    let (output, _) = shaped(name, &[&path], &extra);
    succeeded(&output);
    sizes(&project)
}

/// Whether one of `sizes` is a wedge cut off a 16 mm box by a plane leaning 45° to X: as
/// wide as it is high, the box's full depth, and the rest of the box whole beside it.
fn has_a_wedge(sizes: &[[f64; 3]]) -> bool {
    let wedge = |[x, y, z]: [f64; 3]| (x - z).abs() < 1e-2 && (y - 16.0).abs() < 1e-2 && x < 16.0;
    sizes.len() == 2 && sizes.iter().any(|size| wedge(*size))
}

#[test]
fn a_box_cut_through_three_points_or_by_their_direction_leaves_one_wedge() {
    let through = cut_box("cut-plane", &["--cut-plane", "8,0,0 0,0,8 8,16,0"]);
    assert!(
        has_a_wedge(&through),
        "a wedge and the rest, got {through:?}"
    );
    let at = format!("1,0,1:{}", 8.0 / 2f64.sqrt());
    let square_to = cut_box("cut-leaning", &["--cut", &at]);
    let same = (square_to.iter().flatten())
        .zip(through.iter().flatten())
        .all(|(a, b)| (a - b).abs() < 1e-4);
    assert!(
        same,
        "the same plane by its normal: {square_to:?} and {through:?}"
    );
}

#[test]
fn three_points_on_one_line_are_refused() {
    let path = write_box_stl("model-cut-line", 16.0, 12, 0);
    let (output, _) = shaped(
        "cut-line-points",
        &[&path],
        &["--cut-plane", "0,0,0 4,4,4 8,8,8", "--arrange"],
    );
    assert!(!output.status.success());
    let said = String::from_utf8_lossy(&output.stderr);
    assert!(said.contains("lie on one line"), "{said}");
}

#[test]
fn a_point_off_the_number_line_is_refused_as_not_a_number() {
    let path = write_box_stl("model-cut-inf", 16.0, 12, 0);
    let (output, _) = shaped(
        "cut-inf-points",
        &[&path],
        &["--cut-plane", "inf,0,0 0,0,8 8,16,0", "--arrange"],
    );
    assert!(!output.status.success());
    let said = String::from_utf8_lossy(&output.stderr);
    assert!(said.contains("not a number"), "{said}");
}

#[test]
fn a_joint_no_piece_shows_room_for_fails_a_strict_cut_with_3() {
    let boxes = [([0.0; 3], [20.0; 3]), ([8.0, 0.0, 0.0], [30.0, 20.0, 20.0])];
    let model = write_boxes_stl("strict-joint", &boxes);
    let (panel, resin) = (whole_panel(), test_resin());
    let output = estimate(&[
        model.to_str().unwrap(),
        "--profile",
        panel.to_str().unwrap(),
        "--material",
        resin.to_str().unwrap(),
        "--cut",
        "x:43.6",
        "--joint",
        "pins",
        "--arrange",
        "--strict",
    ]);
    let said = [stdout(&output), stderr(&output)].concat();
    assert!(said.contains("left plain"), "{said}");
    assert_eq!(output.status.code(), Some(3), "{said}");
}
