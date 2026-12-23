//! What the command line is asked that no model or print could be: a point off the model, a
//! wall as thick as it, a file whose vertices are nowhere.

use std::fs;

use crate::support::*;

/// `estimate` of a 20 mm cube landed on the tests' panel with `flags`.
fn cube_with(name: &str, flags: &[&str]) -> std::process::Output {
    let model = write_box_stl(&format!("senseless-{name}"), 20.0, 12, 0);
    let panel = test_panel();
    let mut args = vec![
        model.to_str().expect("a UTF-8 path"),
        "--profile",
        panel.to_str().expect("a UTF-8 path"),
        "--layer-height",
        "1",
    ];
    args.extend_from_slice(flags);
    estimate(&args)
}

#[test]
fn a_point_far_off_the_model_is_refused_whatever_it_is_for() {
    let asked: [(&str, &[&str]); 4] = [
        ("drain", &["--drain-at", "500,500,500"]),
        ("label", &["--label", "A", "--label-at", "500,500,500"]),
        ("keep", &["--hollow", "2", "--keep-solid", "500,500,500"]),
        (
            "support",
            &["--support-at", "500,500,500", "--supports", "medium"],
        ),
    ];
    for (name, flags) in asked {
        let output = cube_with(name, flags);
        let said = stderr(&output);
        assert_eq!(output.status.code(), Some(1), "{name}: {said}");
        assert!(said.contains("away from"), "{name}: {said}");
    }
}

#[test]
fn a_channel_that_misses_the_model_is_refused() {
    let output = cube_with("channel", &["--channel", "500,500,5:510,500,5"]);
    let said = stderr(&output);
    assert_eq!(output.status.code(), Some(1), "{said}");
    assert!(said.contains("does not reach the model"), "{said}");
}

#[test]
fn a_wall_that_leaves_no_cavity_is_said() {
    let output = cube_with("solid", &["--hollow", "15"]);
    let said = stderr(&output);
    assert!(
        said.contains("prints solid"),
        "a 20 mm cube, 15 mm walls: {said}"
    );
}

#[test]
fn a_model_with_a_vertex_at_infinity_is_refused_not_welded() {
    let path = output_file("senseless-infinity.stl");
    let mut bytes = vec![0u8; 80];
    bytes.extend(1u32.to_le_bytes());
    let corners = [0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, f32::INFINITY, 0.0];
    bytes.extend([0u8; 12]);
    bytes.extend(corners.iter().flat_map(|value| value.to_le_bytes()));
    bytes.extend([0u8; 2]);
    fs::write(&path, bytes).expect("a writable temporary directory");
    let output = encrust(&["inspect", path.to_str().expect("a UTF-8 path")]);
    let said = stderr(&output);
    assert_eq!(output.status.code(), Some(1), "{said}");
    assert!(said.contains("vertex 3"), "{said}");
}

#[test]
fn a_number_past_any_size_in_the_edits_is_refused_by_its_name() {
    let edits = output_file("senseless-edits.json");
    for past in ["1e30", "1000000000000000000", "-100001"] {
        fs::write(
            &edits,
            format!(r#"[{{"edit": "move", "object": 1, "by_mm": [{past}, 0, 0]}}]"#),
        )
        .expect("a writable temporary directory");
        let output = cube_with("edits", &["--edits", edits.to_str().expect("a UTF-8 path")]);
        let said = stderr(&output);
        assert_eq!(output.status.code(), Some(1), "{past}: {said}");
        assert!(said.contains("`by_mm`"), "{past}: {said}");
    }
}

#[test]
fn a_model_larger_than_the_plate_is_said_by_how_much_when_nothing_prints() {
    let model = write_box_stl("senseless-outgrown", 900.0, 12, 0);
    let panel = test_panel();
    let resin = test_resin();
    let output = slice(&[
        model.to_str().expect("a UTF-8 path"),
        "--profile",
        panel.to_str().expect("a UTF-8 path"),
        "--material",
        resin.to_str().expect("a UTF-8 path"),
        "--layer-height",
        "2",
        "--move",
        "2000,0,0",
        "--output",
        output_file("senseless-outgrown.goo")
            .to_str()
            .expect("a UTF-8 path"),
        "--json",
    ]);
    let said = json(&output)["error"]["message"].to_string();
    assert_eq!(output.status.code(), Some(1), "{said}");
    assert!(
        said.contains("nothing") && said.contains("over X by"),
        "{said}"
    );
}
