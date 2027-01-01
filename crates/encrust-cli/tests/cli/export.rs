//! `encrust export`: the plate's models as they print, written as a model file.

use core_mesh_io::{MeshLoader, StlLoader, ThreeMfLoader};
use serde_json::Value;

use crate::support::*;

/// A 16 mm cube lifted 5 mm over the plate, exported with `extra` into `file`.
fn exported(file: &str, extra: &[&str]) -> (Value, std::path::PathBuf) {
    let model = write_box_stl(file, 16.0, 12, 0);
    let panel = test_panel();
    let out = output_file(file);
    let mut args = vec![
        "export",
        model.to_str().expect("a temp path is UTF-8"),
        "--profile",
        panel.to_str().expect("a temp path is UTF-8"),
        "--lift",
        "5",
        "-o",
        out.to_str().expect("a temp path is UTF-8"),
        "--json",
    ];
    args.extend_from_slice(extra);
    let output = encrust(&args);
    assert!(output.status.success(), "{}", stderr(&output));
    (json(&output), out)
}

fn count(report: &Value, field: &str) -> usize {
    report["models"][0][field].as_u64().expect("a count") as usize
}

#[test]
fn a_3mf_holds_the_cube_and_the_supports_reaching_down_to_the_plate() {
    let (report, out) = exported("export-supported.3mf", &["--supports", "medium"]);
    let supports = count(&report, "support_triangles");
    assert!(supports > 0, "the cube 5 mm up stands on supports");
    let mesh = ThreeMfLoader.load(&out).expect("the 3MF reads back").mesh;
    assert_eq!(mesh.faces.len(), count(&report, "triangles") + supports);
    let bottom = mesh.aabb().expect("something was written").mins.z;
    assert!(
        bottom.abs() < 0.01,
        "the supports reach the plate at 0 mm, got {bottom}"
    );
}

#[test]
fn without_supports_the_cube_is_written_where_it_floats() {
    let (report, out) = exported(
        "export-bare.stl",
        &["--supports", "medium", "--without-supports"],
    );
    assert_eq!(count(&report, "support_triangles"), 0);
    let mesh = StlLoader.load(&out).expect("the STL reads back").mesh;
    let bottom = mesh.aabb().expect("something was written").mins.z;
    assert!(
        (bottom - 5.0).abs() < 0.01,
        "the cube floats 5 mm up, got {bottom}"
    );
}

#[test]
fn an_extension_that_is_no_model_file_is_refused() {
    let model = write_box_stl("export-refused", 10.0, 12, 0);
    let out = output_file("export-refused.obj");
    let output = encrust(&[
        "export",
        model.to_str().expect("a temp path is UTF-8"),
        "-o",
        out.to_str().expect("a temp path is UTF-8"),
    ]);
    assert!(!output.status.success());
    assert!(
        stderr(&output).contains(".3mf or an .stl"),
        "{}",
        stderr(&output)
    );
    assert!(!out.exists());
}

#[test]
fn a_project_object_keeps_its_whole_name() {
    let fixture =
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/cube.encrust");
    let mut project = core_engine::project::load(&fixture).expect("a fixture");
    project.manifest.objects[0].name = "v1.5 base".to_owned();
    let saved = output_file("export-dotted.encrust");
    core_engine::project::save(&saved, &project).expect("the temp dir is writable");
    let (panel, resin) = (fixture.with_file_name("project-panel.toml"), test_resin());
    let out = output_file("export-dotted.3mf");
    let output = encrust(&[
        "export",
        saved.to_str().expect("a temp path is UTF-8"),
        "--profile",
        panel.to_str().expect("a fixture path is UTF-8"),
        "--material",
        resin.to_str().expect("a temp path is UTF-8"),
        "-o",
        out.to_str().expect("a temp path is UTF-8"),
        "--json",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(json(&output)["models"][0]["name"], "v1.5 base");
}

#[test]
fn a_project_naming_no_printer_is_exported_and_drawn_and_not_sliced() {
    let model = write_box_stl("export-no-printer", 10.0, 12, 0);
    let project = output_file("export-no-printer.encrust");
    let (project, out) = (
        project.to_str().unwrap(),
        output_file("export-no-printer.stl"),
    );
    let saved = estimate(&[model.to_str().unwrap(), "--project-out", project]);
    assert!(saved.status.success(), "{}", stderr(&saved));

    let exported = encrust(&["export", project, "-o", out.to_str().unwrap()]);
    assert!(exported.status.success(), "{}", stderr(&exported));
    let png = output_file("export-no-printer.png");
    let png = png.to_str().unwrap();
    let drawn = encrust(&["render", project, "--view", "top", "--strict", "-o", png]);
    assert!(drawn.status.success(), "{}", stderr(&drawn));
    let sliced = estimate(&[project]);
    assert!(
        stderr(&sliced).contains("names no printer"),
        "{}",
        stderr(&sliced)
    );
}

#[test]
fn an_export_over_a_hard_link_of_its_input_leaves_the_input_whole() {
    let model = write_box_stl("export-linked", 16.0, 12, 0);
    let before = std::fs::read(&model).expect("the fixture reads");
    let out = output_file("export-linked.stl");
    std::fs::hard_link(&model, &out).expect("both are in the temporary directory");
    let (model, out) = (model.to_str().unwrap(), out.to_str().unwrap());
    let output = encrust(&["export", model, "--scale", "2", "-o", out]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(std::fs::read(model).expect("it stands"), before);
    let grown = StlLoader.load(out.as_ref()).expect("the STL reads").mesh;
    let size = grown.aabb().expect("a cube has a box");
    let across = (size.maxs - size.mins).x;
    assert!(
        (across - 32.0).abs() < 0.01,
        "16 mm twice over, got {across}"
    );
}

#[test]
fn a_print_setting_given_to_an_export_is_said_to_do_nothing() {
    let model = write_box_stl("export-exposed", 16.0, 12, 0);
    let out = output_file("export-exposed.stl");
    let args = [
        "export",
        model.to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
    ];
    let typed = encrust(&[&args[..], &["--exposure", "3", "--anti-alias"]].concat());
    assert!(typed.status.success(), "{}", stderr(&typed));
    for flag in ["--exposure", "--anti-alias"] {
        assert!(stderr(&typed).contains(flag), "{}", stderr(&typed));
    }
    let plain = encrust(&args);
    assert!(
        !stderr(&plain).contains("without effect"),
        "{}",
        stderr(&plain)
    );
}

/// A cube of each of `sides_mm`, saved as a project of its own.
fn saved_cubes(name: &str, sides_mm: [f32; 2]) -> [String; 2] {
    sides_mm.map(|side_mm| {
        let name = format!("{name}-{side_mm}");
        let model = write_box_stl(&name, side_mm, 12, 0);
        let project = output_file(&format!("{name}.encrust"));
        let project = project.to_str().expect("a temp path is UTF-8");
        let model = model.to_str().expect("a temp path is UTF-8");
        let output = estimate(&[model, "--project-out", project]);
        assert!(output.status.success(), "{}", stderr(&output));
        project.to_owned()
    })
}

#[test]
fn export_of_several_projects_writes_the_object_only_names() {
    let [small, large] = saved_cubes("only-of-projects", [10.0, 16.0]);
    for (id, side_mm) in [("1", 10.0), ("2", 16.0)] {
        let out = output_file(&format!("only-of-projects-{id}.stl"));
        let to = out.to_str().expect("a temp path is UTF-8");
        let output = encrust(&["export", &small, &large, "--only", id, "-o", to]);
        assert!(output.status.success(), "--only {id}: {}", stderr(&output));
        let mesh = StlLoader.load(&out).expect("the STL reads back").mesh;
        let size = mesh.aabb().expect("a cube has a box");
        let across = (size.maxs - size.mins).x;
        assert!(
            (across - side_mm).abs() < 0.01,
            "--only {id} writes the {side_mm} mm cube alone, got {across} mm across"
        );
    }
}

#[test]
fn export_of_several_projects_refuses_to_scale_the_object_only_names() {
    let [small, large] = saved_cubes("scaled-of-projects", [10.0, 16.0]);
    let out = output_file("scaled-of-projects.stl");
    let to = out.to_str().expect("a temp path is UTF-8");
    let output = encrust(&[
        "export", &small, &large, "--only", "1", "--scale", "2", "-o", to,
    ]);
    let said = stderr(&output);
    assert_eq!(output.status.code(), Some(1), "{said}");
    assert!(said.contains("--project-out"), "{said}");
}
