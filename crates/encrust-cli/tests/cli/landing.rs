//! Where each model stands before a flag shapes it: on the plate whatever `--only` names, turned
//! only for a plate somebody named, and that said (ADR 0489).

use std::path::PathBuf;

use core_mesh_io::{MeshLoader, StlLoader};
use serde_json::Value;

use crate::support::*;

fn estimated(models: &[&PathBuf], extra: &[&str]) -> Vec<Value> {
    let mut args: Vec<&str> = models.iter().filter_map(|model| model.to_str()).collect();
    args.extend(["--json", "--layer-height", "1"]);
    args.extend(extra);
    let output = estimate(&args);
    assert!(output.status.success(), "{}", stderr(&output));
    let report = json(&output);
    report["models"].as_array().expect("a model each").clone()
}

/// A bar 230 mm long and 10 mm across: longer than the standard plate's 218.88 mm.
fn long_bar(name: &str) -> PathBuf {
    write_boxes_stl(name, &[([0.0; 3], [230.0, 10.0, 10.0])])
}

#[test]
fn every_model_lands_on_the_plate_and_only_the_one_named_is_shaped() {
    let near = write_boxes_stl("lands-near", &[([0.0; 3], [10.0; 3])]);
    let far = write_boxes_stl("lands-far", &[([500.0; 3], [510.0; 3])]);
    let models = estimated(
        &[&far, &near],
        &["--standard-machine", "--only", "2", "--supports", "auto"],
    );
    for model in &models {
        assert_eq!(model["fit"]["fits"], true, "{model}");
    }
    assert!(models[0]["supports"].is_null(), "{}", models[0]);
    assert!(models[1]["supports"].is_object(), "{}", models[1]);
}

#[test]
fn a_model_turned_to_fit_the_plate_says_so() {
    let bar = long_bar("turned-to-fit");
    let args = [
        "estimate",
        bar.to_str().unwrap(),
        "--standard-machine",
        "--json",
    ];
    let output = encrust(&args);
    assert!(output.status.success(), "{}", stderr(&output));
    let model = &json(&output)["models"][0];
    let degrees = model["turned_to_fit_deg"].as_f64().expect("a turn it says");
    assert!(degrees.abs() > 1.0, "{model}");
    assert!(
        stderr(&output).contains("was turned"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn a_model_scaled_to_fit_is_not_turned_for_the_size_it_had() {
    let bar = long_bar("scaled-to-fit");
    let models = estimated(&[&bar], &["--standard-machine", "--scale", "0.5"]);
    let bounds = &models[0]["fit"]["bounds_mm"];
    let across = bounds[1][1].as_f64().unwrap() - bounds[0][1].as_f64().unwrap();
    assert!((across - 5.0).abs() < 1e-3, "10 mm halved, not {across}");
    assert!(models[0]["turned_to_fit_deg"].is_null());
}

#[test]
fn a_model_exported_for_no_printer_keeps_the_way_it_lies() {
    let bar = long_bar("exported-long");
    let out = output_file("exported-long.stl");
    let output = encrust(&["export", bar.to_str().unwrap(), "-o", out.to_str().unwrap()]);
    assert!(output.status.success(), "{}", stderr(&output));
    let mesh = StlLoader.load(&out).expect("the STL reads back").mesh;
    let bounds = mesh.aabb().expect("something was written");
    let across = bounds.maxs.y - bounds.mins.y;
    assert!((across - 10.0).abs() < 1e-3, "10 mm across, not {across}");
}
