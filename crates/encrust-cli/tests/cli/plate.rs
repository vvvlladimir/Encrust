//! A plate of several models: arranged, placed by a plate file, or opened from a
//! project the window saved.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Output;

use crate::support::*;

/// What a run cured, in cubic millimetres, out of `estimate --json`.
fn cured_mm3(output: &Output) -> f64 {
    assert!(output.status.success(), "{}", stderr(output));
    json(output)["print"]["resin_mm3"]
        .as_f64()
        .unwrap_or_else(|| panic!("no print.resin_mm3 in {}", stdout(output)))
}

#[test]
fn two_models_opened_stand_apart_and_cure_twice_one() {
    let a = write_box_stl("arrange-a", 10.0, 12, 0);
    let b = write_box_stl("arrange-b", 10.0, 12, 0);
    let (a, b) = (a.to_str().unwrap(), b.to_str().unwrap());
    let profile = shipped_profile();
    let run = |extra: &[&str]| {
        estimate(
            &[
                &[
                    a,
                    b,
                    "--profile",
                    profile.to_str().unwrap(),
                    "--layer-height",
                    "5",
                ][..],
                extra,
                &["--json"],
            ]
            .concat(),
        )
    };

    // Two 10 mm cubes are 2000 mm3: each opened on free room, they stand apart arranged or
    // not. Anti-aliased edges cost a fraction of a pixel row.
    let arranged = cured_mm3(&run(&["--arrange"]));
    let landed = cured_mm3(&run(&[]));
    assert!((arranged - 2000.0).abs() < 40.0, "arranged: {arranged}");
    assert!((landed - 2000.0).abs() < 40.0, "landed apart: {landed}");
    assert_eq!(
        json(&run(&["--arrange"]))["models"]
            .as_array()
            .map(Vec::len),
        Some(2)
    );
}

#[test]
fn arrange_with_no_printer_named_spreads_over_the_standard_plate() {
    let a = write_box_stl("arrange-standard-a", 10.0, 12, 0);
    let b = write_box_stl("arrange-standard-b", 10.0, 12, 0);
    let output = estimate(&[
        a.to_str().unwrap(),
        b.to_str().unwrap(),
        "--arrange",
        "--layer-height",
        "5",
        "--json",
    ]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let models = json(&output)["models"].as_array().map(Vec::len);
    assert_eq!(models, Some(2), "both arranged: {}", stdout(&output));
}

#[test]
fn center_is_refused_for_several_models() {
    let a = write_box_stl("center-a", 10.0, 12, 0);
    let b = write_box_stl("center-b", 10.0, 12, 0);
    let output = estimate(&[a.to_str().unwrap(), b.to_str().unwrap(), "--center"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("--arrange"), "{}", stderr(&output));
}

/// A plate file beside two cubes, standing where `positions` say.
fn plate_file(name: &str, body: &str) -> PathBuf {
    let cube = write_box_stl(&format!("{name}-cube"), 10.0, 12, 0);
    let dir = cube.parent().expect("the cube is in a directory");
    let path = dir.join(format!("{name}.toml"));
    let cube_name = cube.file_name().and_then(|name| name.to_str()).unwrap();
    fs::write(&path, body.replace("CUBE", cube_name)).expect("write the plate file");
    path
}

#[test]
fn a_plate_file_places_each_model_where_it_says() {
    let plate = plate_file(
        "two-placed",
        r#"
        layer_height_mm = 5
        [[model]]
        path = "CUBE"
        position = [30, 30]
        [[model]]
        path = "CUBE"
        position = [60, 30]
        scale = [1, 1, 2]
        "#,
    );
    let output = estimate(&[
        plate.to_str().unwrap(),
        "--profile",
        shipped_profile().to_str().unwrap(),
        "--json",
    ]);

    // One cube and one stretched to twice its height: 1000 + 2000 mm3.
    let cured = cured_mm3(&output);
    assert!((cured - 3000.0).abs() < 60.0, "cured {cured}");
    assert_eq!(
        json(&output)["slicing"]["layer_height_mm"].as_f64(),
        Some(5.0)
    );
}

#[test]
fn a_plate_names_the_model_each_cavity_belongs_to() {
    let plate = plate_file(
        "named-hollow",
        r#"
        layer_height_mm = 5
        [[model]]
        path = "CUBE"
        position = [30, 30]
        [[model]]
        path = "CUBE"
        position = [60, 30]
        hollow = { wall_mm = 1.0 }
        "#,
    );
    let text = stdout(&estimate(&[
        plate.to_str().unwrap(),
        "--profile",
        shipped_profile().to_str().unwrap(),
        "--precision",
        "0.1",
    ]));

    let named = text
        .lines()
        .position(|line| line.ends_with("named-hollow-cube.stl"))
        .map(|first| {
            text.lines()
                .skip(first + 1)
                .position(|line| line.trim_start().starts_with("wall "))
        });
    assert!(
        matches!(named, Some(Some(_))),
        "the cavity stands under the model it was cut into:\n{text}"
    );
}

#[test]
fn a_flag_wins_over_the_plate_file() {
    let plate = plate_file(
        "flag-wins",
        "layer_height_mm = 5\n[[model]]\npath = \"CUBE\"\nposition = [30, 30]\n",
    );
    let output = estimate(&[
        plate.to_str().unwrap(),
        "--profile",
        shipped_profile().to_str().unwrap(),
        "--layer-height",
        "2.5",
        "--json",
    ]);
    assert_eq!(
        json(&output)["slicing"]["layer_height_mm"].as_f64(),
        Some(2.5)
    );
}

#[test]
fn a_cavity_the_plate_file_hollows_is_held_up_when_asked() {
    let plate = plate_file(
        "cavity-held",
        r#"
        layer_height_mm = 0.05
        [[model]]
        path = "CUBE"
        position = [30, 30]
        hollow = { wall_mm = 1.0 }
        supports = "medium"
        "#,
    );
    let contacts = |more: &[&str]| {
        let output = estimate(&[&[plate.to_str().unwrap(), "--json"][..], more].concat());
        assert!(output.status.success(), "{}", stderr(&output));
        json(&output)["models"][0]["supports"]["contacts"]
            .as_u64()
            .unwrap_or(0)
    };
    let outside = contacts(&[]);
    let inside = contacts(&["--support-cavity"]);
    assert!(
        inside > outside,
        "the 8 mm cavity has a flat ceiling to hold: {inside} contacts against {outside}"
    );
}

#[test]
fn a_plate_both_arranged_and_placed_is_refused() {
    let plate = plate_file(
        "arranged-and-placed",
        "arrange = true\n[[model]]\npath = \"CUBE\"\nposition = [30, 30]\n",
    );
    let output = estimate(&[plate.to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("position"), "{}", stderr(&output));
}

fn project_fixture() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/cube.encrust")
}

#[test]
fn a_project_slices_as_the_window_saved_it() {
    let out = output_file("project.goo");
    let panel = project_fixture().with_file_name("project-panel.toml");
    let resin = test_resin();
    let output = slice(&[
        project_fixture().to_str().unwrap(),
        "--profile",
        panel.to_str().unwrap(),
        "--material",
        resin.to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        "--json",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(out.exists());

    // The fixture is a 20 mm cube hollowed to a 2 mm wall, on one support: the wall is
    // 8000 - 4096 mm3, and the support adds a little.
    let report = json(&output);
    let cured = report["cured"]["resin_mm3"]
        .as_f64()
        .expect("the file was written");
    assert!((3904.0..4300.0).contains(&cured), "cured {cured}");
    assert_eq!(report["models"][0]["input"].as_str(), Some("cube"));
}

/// The fixture was saved before a project named its printer by id alone (ADR 0261), and
/// carried one with none: there is nothing here to slice it on.
#[test]
fn a_project_naming_no_printer_asks_for_one() {
    let output = estimate(&[project_fixture().to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("--printer"), "{}", stderr(&output));
}

#[test]
fn a_recipe_is_refused_for_a_project() {
    let output = estimate(&[project_fixture().to_str().unwrap(), "--prepare"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("--prepare"), "{}", stderr(&output));
}

#[test]
fn infill_is_refused_for_a_project_too() {
    let output = estimate(&[project_fixture().to_str().unwrap(), "--infill", "hive"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("--infill"), "{}", stderr(&output));
}

#[test]
fn a_project_takes_the_print_settings_the_flags_set() {
    let out = output_file("project-flags.goo");
    let output = slice_project(
        &project_fixture(),
        &[
            "--no-anti-alias",
            "--samples-per-layer",
            "3",
            "-o",
            out.to_str().unwrap(),
        ],
    );
    assert!(output.status.success(), "{}", stderr(&output));
    let text = stdout(&output);
    assert_eq!(
        field(&text, "shading"),
        "binary, no intermediate grey",
        "{text}"
    );
}

#[test]
fn a_project_is_sliced_on_its_own() {
    let cube = write_box_stl("beside-project", 10.0, 12, 0);
    let output = estimate(&[project_fixture().to_str().unwrap(), cube.to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(1));
    assert!(
        stderr(&output).contains("on its own"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn projects_arranged_together_stand_on_the_printer_they_name() {
    let named = |name: &str| {
        let mut project = core_engine::project::load(&project_fixture()).expect("a fixture");
        project.manifest.plates[0].printer = Some("elegoo-saturn-4-ultra".to_owned());
        let path = output_file(&format!("{name}.encrust"));
        core_engine::project::save(&path, &project).expect("the temp dir is writable");
        path
    };
    let (one, two) = (named("arranged-one"), named("arranged-two"));
    let resin = test_resin();

    let output = estimate(&[
        one.to_str().unwrap(),
        two.to_str().unwrap(),
        "--arrange",
        "--material",
        resin.to_str().unwrap(),
    ]);

    assert!(output.status.success(), "{}", stderr(&output));
}

/// The cube fixture with a second plate, "Small parts", holding a copy of the cube.
fn two_plate_project(name: &str) -> PathBuf {
    let load = || core_engine::project::load(&project_fixture()).expect("a fixture");
    let mut project = load();
    let mut copy = load().manifest.objects.remove(0);
    copy.plate = 1;
    copy.name = "copy".to_owned();
    project.manifest.objects.push(copy);
    project.models.push(project.models[0].clone());
    let first = project.manifest.plates[0].clone();
    project
        .manifest
        .plates
        .push(core_engine::project::PlateEntry {
            name: "Small parts".to_owned(),
            ..first
        });
    let path = output_file(&format!("{name}.encrust"));
    core_engine::project::save(&path, &project).expect("the temp dir is writable");
    path
}

fn slice_project(project: &Path, extra: &[&str]) -> Output {
    let panel = project_fixture().with_file_name("project-panel.toml");
    let resin = test_resin();
    let mut args = vec![
        project.to_str().unwrap(),
        "--profile",
        panel.to_str().unwrap(),
        "--material",
        resin.to_str().unwrap(),
    ];
    args.extend_from_slice(extra);
    slice(&args)
}

#[test]
fn a_project_of_several_plates_says_which_it_slices() {
    let project = two_plate_project("plates-warned");
    let out = output_file("plates-warned.goo");
    let output = slice_project(&project, &["-o", out.to_str().unwrap()]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("--all-plates"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn plate_picks_one_plate_of_a_project() {
    let project = two_plate_project("plates-picked");
    let out = output_file("plates-picked.goo");
    let output = slice_project(
        &project,
        &["--plate", "2", "-o", out.to_str().unwrap(), "--json"],
    );
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(json(&output)["models"][0]["input"].as_str(), Some("copy"));
}

#[test]
fn a_plate_the_project_lacks_is_refused() {
    let project = two_plate_project("plates-missing");
    let out = output_file("plates-missing.goo");
    let output = slice_project(&project, &["--plate", "3", "-o", out.to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("has 2"), "{}", stderr(&output));
}

#[test]
fn all_plates_writes_each_plate_beside_the_output() {
    let project = two_plate_project("plates-all");
    let out = output_file("plates-all.goo");
    let output = slice_project(
        &project,
        &["--all-plates", "-o", out.to_str().unwrap(), "--json"],
    );
    assert!(output.status.success(), "{}", stderr(&output));
    for plate in ["plate-1", "small-parts"] {
        let written = out.with_file_name(format!("encrust-cli-out-plates-all-{plate}.goo"));
        assert!(written.exists(), "{} was written", written.display());
    }
    let plates = json(&output)["plates"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    assert_eq!(plates.len(), 2, "one report a plate");
}

/// The two-plate project with each plate on a shipped printer of its own container.
fn two_printer_project(name: &str) -> PathBuf {
    let path = two_plate_project(name);
    let mut project = core_engine::project::load(&path).expect("just written");
    project.manifest.plates[0].printer = Some("elegoo-saturn-4-ultra".to_owned());
    project.manifest.plates[1].printer = Some("elegoo-mars-3-pro".to_owned());
    core_engine::project::save(&path, &project).expect("the temp dir is writable");
    path
}

#[test]
fn all_plates_writes_each_plate_for_its_own_printer() {
    let project = two_printer_project("plates-printers");
    let out = output_file("plates-printers.goo");
    let resin = test_resin();
    let output = slice(&[
        project.to_str().unwrap(),
        "--material",
        resin.to_str().unwrap(),
        "--all-plates",
        "-o",
        out.to_str().unwrap(),
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let saturn = out.with_file_name("encrust-cli-out-plates-printers-plate-1.goo");
    let mars = out.with_file_name("encrust-cli-out-plates-printers-small-parts.ctb");
    assert!(
        saturn.exists(),
        "the typed container for the saved plate's printer"
    );
    assert!(
        mars.exists(),
        "the Mars 3 Pro's own container for its plate"
    );
}

/// The cube fixture saved on `printer`.
fn project_on(name: &str, printer: &str) -> PathBuf {
    let mut project = core_engine::project::load(&project_fixture()).expect("a fixture");
    project.manifest.plates[0].printer = Some(printer.to_owned());
    let path = output_file(&format!("{name}.encrust"));
    core_engine::project::save(&path, &project).expect("the temp dir is writable");
    path
}

#[test]
fn projects_on_several_printers_are_laid_a_plate_to_each_and_cut_in_its_container() {
    let saturn = project_on("by-machine-saturn", "elegoo-saturn-4-ultra");
    let mars = project_on("by-machine-mars", "elegoo-mars-3-pro");
    let other_saturn = project_on("by-machine-saturn-2", "elegoo-saturn-4-ultra");
    let out = output_file("by-machine.goo");
    let resin = test_resin();
    let output = slice(&[
        saturn.to_str().unwrap(),
        mars.to_str().unwrap(),
        other_saturn.to_str().unwrap(),
        "--material",
        resin.to_str().unwrap(),
        "--all-plates",
        "--arrange",
        "-o",
        out.to_str().unwrap(),
        "--json",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let plates = json(&output)["plates"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    assert_eq!(plates.len(), 2, "one plate a printer");
    assert_eq!(
        plates[0]["models"].as_array().map(Vec::len),
        Some(2),
        "both Saturn projects share its plate"
    );
    let on_mars = out.with_file_name("encrust-cli-out-by-machine-plate-2.ctb");
    assert!(
        on_mars.exists(),
        "the Mars 3 Pro's plate in its own container"
    );
}

#[test]
fn projects_on_several_printers_are_checked_a_plate_to_each() {
    let saturn = project_on("by-machine-check-saturn", "elegoo-saturn-4-ultra");
    let mars = project_on("by-machine-check-mars", "elegoo-mars-3-pro");
    let resin = test_resin();
    let output = estimate(&[
        saturn.to_str().unwrap(),
        mars.to_str().unwrap(),
        saturn.to_str().unwrap(),
        "--material",
        resin.to_str().unwrap(),
        "--all-plates",
        "--arrange",
        "--json",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let plates = json(&output)["plates"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let printers: Vec<&str> = plates
        .iter()
        .filter_map(|p| p["printer"].as_str())
        .collect();
    assert_eq!(printers, ["elegoo-saturn-4-ultra", "elegoo-mars-3-pro"]);
    assert_eq!(
        plates[0]["report"]["models"].as_array().map(Vec::len),
        Some(2),
        "both Saturn projects share its plate"
    );
}

/// [`two_plate_project`] saved on the Saturn 4 Ultra, as `--all-plates` needs a printer.
fn two_plate_project_on_saturn(name: &str) -> PathBuf {
    let path = two_plate_project(name);
    let mut project = core_engine::project::load(&path).expect("just saved");
    for plate in &mut project.manifest.plates {
        plate.printer = Some("elegoo-saturn-4-ultra".to_owned());
    }
    core_engine::project::save(&path, &project).expect("the temp dir is writable");
    path
}

#[test]
fn projects_laid_together_say_the_plates_each_leaves_out() {
    let two = two_plate_project_on_saturn("laid-leaves-out");
    let one = project_on("laid-leaves-out-one", "elegoo-saturn-4-ultra");
    let resin = test_resin();
    for all in [None, Some("--all-plates")] {
        let mut args = vec![
            one.to_str().unwrap(),
            two.to_str().unwrap(),
            "--material",
            resin.to_str().unwrap(),
        ];
        args.extend(all);
        let output = estimate(&args);
        assert!(output.status.success(), "{}", stderr(&output));
        let said = stderr(&output);
        assert!(
            said.contains("laid-leaves-out.encrust has 1 more plate(s)"),
            "{all:?}: {said}"
        );
        assert!(!said.contains("laid-leaves-out-one.encrust has"), "{said}");
    }
}

#[test]
fn the_standard_machine_stands_in_only_for_a_printer_the_plate_does_not_name() {
    let printer_of = |project: &Path| {
        let output = estimate(&[project.to_str().unwrap(), "--standard-machine", "--json"]);
        assert!(output.status.success(), "{}", stderr(&output));
        json(&output)["models"][0]["fit"]["printer"].clone()
    };
    let mars = project_on("standard-machine-mars", "elegoo-mars-3-pro");
    assert_eq!(printer_of(&mars), "Mars 3 Pro", "the plate keeps its own");
    assert_eq!(printer_of(&project_fixture()), "Saturn 4 Ultra");
}

#[test]
fn a_printer_and_resin_the_user_has_not_are_told_where_the_standard_machine_stands_in() {
    let path = project_on("standard-machine-missing", "no-such-printer");
    let mut project = core_engine::project::load(&path).expect("it was just saved");
    project.manifest.plates[0].resin = Some("no-such-resin".to_owned());
    core_engine::project::save(&path, &project).expect("the temp dir is writable");
    let cautions_of = |project: &Path| {
        let args = [project.to_str().unwrap(), "--standard-machine", "--json"];
        let output = estimate(&args);
        assert!(output.status.success(), "{}", stderr(&output));
        json(&output)["slicing"]["cautions"].to_string()
    };

    let told = cautions_of(&path);
    assert!(told.contains("no-such-printer"), "{told}");
    assert!(told.contains("no-such-resin"), "{told}");
    let staged = estimate(&[
        path.to_str().unwrap(),
        "--standard-machine",
        "--stage-only",
        "--json",
    ]);
    let laid = json(&staged)["cautions"].to_string();
    assert!(laid.contains("no-such-printer"), "{laid}");
    let no_resin = cautions_of(&project_on("standard-machine-dry", "elegoo-mars-3-pro"));
    assert!(no_resin.contains("names no resin"), "{no_resin}");
    let unnamed = cautions_of(&project_fixture());
    assert!(!unnamed.contains("not among yours"), "{unnamed}");
}

#[test]
fn a_plate_shaped_on_the_standard_machine_keeps_its_models_places_and_no_printer() {
    let mut project = core_engine::project::load(&project_fixture()).expect("a fixture");
    project.manifest.objects[0].transform.translation.x = 300.0;
    let (path, out) = (
        output_file("standard-machine-far.encrust"),
        output_file("standard-machine-shaped.encrust"),
    );
    core_engine::project::save(&path, &project).expect("the temp dir is writable");
    let output = estimate(&[
        path.to_str().unwrap(),
        "--standard-machine",
        "--supports",
        "medium",
        "--project-out",
        out.to_str().unwrap(),
    ]);
    assert!(output.status.success(), "{}", stderr(&output));

    let shaped = core_engine::project::load(&out).expect("the plate written reads back");
    let x = shaped.manifest.objects[0].transform.translation.x;
    assert!((x - 300.0).abs() < 1e-3, "left at 300 mm, not {x}");
    assert_eq!(shaped.manifest.machine_of(0), (None, None));
}

#[test]
fn several_projects_refuse_one_printer_for_the_run() {
    let saturn = project_on("by-machine-refused", "elegoo-saturn-4-ultra");
    let out = output_file("by-machine-refused.goo");
    let output = slice(&[
        saturn.to_str().unwrap(),
        saturn.to_str().unwrap(),
        "--printer",
        "elegoo-mars-3-pro",
        "--all-plates",
        "-o",
        out.to_str().unwrap(),
    ]);
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("a plate to each printer"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn inspect_names_the_printer_each_plate_prints_on() {
    let project = two_printer_project("plates-inspected");
    let output = encrust(&["inspect", project.to_str().unwrap(), "--json"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let plates = json(&output)["plates"].clone();
    assert_eq!(plates[0]["printer"], "elegoo-saturn-4-ultra");
    assert_eq!(plates[1]["printer"], "elegoo-mars-3-pro");
    assert_eq!(plates[1]["name"], "Small parts");
}

#[test]
fn a_printer_named_for_a_plate_is_kept_on_that_plate() {
    let project = two_plate_project("plate-machine");
    let written = output_file("plate-machine-out.encrust");
    let resin = test_resin();
    let output = estimate(&[
        project.to_str().unwrap(),
        "--plate",
        "2",
        "--printer",
        "elegoo-mars-3-pro",
        "--material",
        resin.to_str().unwrap(),
        "--project-out",
        written.to_str().unwrap(),
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let back = core_engine::project::load(&written).expect("written");
    assert_eq!(back.manifest.machine_of(1).0, Some("elegoo-mars-3-pro"));
    let first = core_engine::project::load(&project).expect("a fixture");
    assert_eq!(
        back.manifest.machine_of(0),
        first.manifest.machine_of(0),
        "the other plate stays on its own"
    );
}

#[test]
fn a_plates_printer_is_put_on_every_plate_when_asked() {
    let project = two_plate_project("plate-machine-every");
    let written = output_file("plate-machine-every-out.encrust");
    let resin = test_resin();
    let output = estimate(&[
        project.to_str().unwrap(),
        "--plate",
        "2",
        "--printer",
        "elegoo-mars-3-pro",
        "--material",
        resin.to_str().unwrap(),
        "--machine-on-every-plate",
        "--project-out",
        written.to_str().unwrap(),
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let back = core_engine::project::load(&written).expect("written");
    assert_eq!(back.manifest.machine_of(0), back.manifest.machine_of(1));
    assert_eq!(back.manifest.machine_of(0).0, Some("elegoo-mars-3-pro"));
}

#[test]
fn supports_moved_onto_a_plate_of_another_resin_name_the_one_they_were_made_for() {
    let path = output_file("made-for-resin.encrust");
    let mut project = core_engine::project::load(&project_fixture()).expect("a fixture");
    let printer = project.manifest.machine_of(0).0.map(str::to_owned);
    project
        .manifest
        .set_machine(0, printer.clone(), Some("grey".to_owned()));
    core_engine::project::save(&path, &project).expect("the temp dir is writable");
    let mut project = core_engine::project::load(&path).expect("just written");
    project
        .manifest
        .set_machine(1, printer, Some("clear".to_owned()));
    project.manifest.objects[0].plate = 1;
    core_engine::project::save(&path, &project).expect("the temp dir is writable");

    let panel = project_fixture().with_file_name("project-panel.toml");
    let resin = test_resin();
    let output = estimate(&[
        path.to_str().unwrap(),
        "--profile",
        panel.to_str().unwrap(),
        "--material",
        resin.to_str().unwrap(),
        "--plate",
        "2",
        "--json",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let supports = &json(&output)["models"][0]["supports"];
    assert_eq!(supports["made_for_resin"], "grey", "{supports}");
}

#[test]
fn plate_and_all_plates_are_for_a_project_only() {
    let cube = write_box_stl("plate-of-a-model", 10.0, 12, 0);
    let output = estimate(&[cube.to_str().unwrap(), "--plate", "1"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("project"), "{}", stderr(&output));
    let output = slice(&[cube.to_str().unwrap(), "--all-plates"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("project"), "{}", stderr(&output));
}

#[test]
fn two_models_standing_into_each_other_are_named_and_fail_strict() {
    let box_of = |name: &str, size: [f32; 3]| write_boxes_stl(name, &[([0.0; 3], size)]);
    let left = box_of("meeting-left", [10.0, 10.0, 10.0]);
    box_of("meeting-right", [10.0, 6.0, 10.0]);
    box_of("meeting-apart", [10.0, 10.0, 10.0]);
    // Models land apart; the plate file stands them back into each other by their middles.
    let plate = left.with_file_name("meeting.toml");
    let body = "[[model]]\npath = \"meeting-left.stl\"\nposition = [15, 15]\n\
                [[model]]\npath = \"meeting-right.stl\"\nposition = [20, 15]\n\
                [[model]]\npath = \"meeting-apart.stl\"\nposition = [45, 15]\n";
    fs::write(&plate, body).expect("write the plate file");
    let output = estimate(&[
        plate.to_str().unwrap(),
        "--profile",
        shipped_profile().to_str().unwrap(),
        "--strict",
    ]);
    let text = stdout(&output);

    let meeting: Vec<&str> = text
        .lines()
        .filter_map(|line| line.trim_start().strip_prefix("meeting"))
        .collect();
    assert_eq!(
        meeting.len(),
        1,
        "only the first two share x = 15..20 mm: {text}"
    );
    assert!(
        meeting[0].contains("meeting-left") && meeting[0].contains("meeting-right"),
        "{text}"
    );
    assert_eq!(
        output.status.code(),
        Some(3),
        "--strict has to notice two models the slicer would fuse: {text}"
    );
}

#[test]
fn a_plate_files_keep_solid_under_mm_keeps_a_thinner_model_solid() {
    let cavity_mm3 = |name: &str, kept: &str| {
        let body = format!(
            "layer_height_mm = 0.5\n[[model]]\npath = \"CUBE\"\nposition = [30, 30]\n\
             hollow = {{ wall_mm = 1.0{kept} }}\n"
        );
        let plate = plate_file(name, &body);
        let output = estimate(&[plate.to_str().unwrap(), "--json"]);
        assert!(output.status.success(), "{}", stderr(&output));
        json(&output)["models"][0]["hollow"]["cavity_mm3"]
            .as_f64()
            .unwrap_or_else(|| panic!("no cavity_mm3 in {}", stdout(&output)))
    };
    // The 10 mm cube's cavity is 8 mm across, 512 mm3; nothing of it is under 4 mm, all under 20.
    let open = cavity_mm3("kept-thin-open", ", keep_solid_under_mm = 4");
    assert!(
        (open - 512.0).abs() < 512.0 * 0.1,
        "512 mm3 open, got {open}"
    );
    let kept = cavity_mm3("kept-thin-solid", ", keep_solid_under_mm = 20");
    assert_eq!(kept, 0.0, "a 10 mm cube is under 20 mm, so 0 mm3 of cavity");
}

#[test]
fn a_plate_files_hollow_with_no_hollow_step_in_the_recipe_is_refused_naming_the_key() {
    let plate = plate_file(
        "keyed-unstepped",
        "[[model]]\npath = \"CUBE\"\nhollow = { wall_mm = 1.0 }\n",
    );
    let recipe = plate.with_file_name("keyed-unstepped-recipe.toml");
    fs::write(&recipe, "name = \"Checks\"\n[[step]]\ndo = \"check\"\n").expect("write the recipe");
    let output = estimate(&[
        plate.to_str().unwrap(),
        "--recipe",
        recipe.to_str().unwrap(),
    ]);
    assert!(!output.status.success(), "{}", stdout(&output));
    let said = stderr(&output);
    assert!(
        said.contains("the plate file's `hollow`") && !said.contains("--hollow"),
        "{said}"
    );
}

#[test]
fn a_plate_files_keep_solid_under_mm_that_is_no_thickness_is_refused_naming_the_key() {
    let plate = plate_file(
        "kept-thin-negative",
        "[[model]]\npath = \"CUBE\"\nhollow = { wall_mm = 1.0, keep_solid_under_mm = -2 }\n",
    );
    let output = estimate(&[plate.to_str().unwrap()]);
    assert!(!output.status.success(), "{}", stdout(&output));
    let said = stderr(&output);
    assert!(said.contains("`keep_solid_under_mm`"), "{said}");
}

#[test]
fn the_fix_issues_recipe_parts_a_meeting_as_checks_button_does() {
    let body = "layer_height_mm = 1\n[[model]]\npath = \"CUBE\"\nposition = [15, 15]\n[[model]]\npath = \"CUBE\"\nposition = [18, 15]\n";
    let plate = plate_file("fix-issues", body);
    let panel = test_panel();
    let output = estimate(&[
        plate.to_str().unwrap(),
        "--profile",
        panel.to_str().unwrap(),
        "--recipe",
        "fix-issues",
        "--json",
    ]);
    assert!(
        output.status.success(),
        "the run failed:\n{}",
        stderr(&output)
    );
    assert!(
        !json(&output).to_string().contains("\"meets\""),
        "one cube moved off the other"
    );
}

#[test]
fn an_arrange_step_for_only_what_is_in_the_way_parts_a_meeting() {
    let body = "layer_height_mm = 1\n[[model]]\npath = \"CUBE\"\nposition = [15, 15]\n[[model]]\npath = \"CUBE\"\nposition = [18, 15]\n";
    let plate = plate_file("in-the-way", body);
    let panel = test_panel();
    let meets_after = |recipe_text: &str, name: &str| {
        let recipe = plate.with_file_name(format!("{name}.toml"));
        fs::write(&recipe, recipe_text).expect("write the recipe");
        let output = estimate(&[
            plate.to_str().unwrap(),
            "--profile",
            panel.to_str().unwrap(),
            "--recipe",
            recipe.to_str().unwrap(),
            "--json",
        ]);
        assert!(
            output.status.success(),
            "the run failed:\n{}",
            stderr(&output)
        );
        json(&output).to_string().contains("\"meets\"")
    };
    assert!(
        meets_after(
            "name = \"Still\"\n[[step]]\ndo = \"check\"\n",
            "in-the-way-still"
        ),
        "two 10 mm cubes 3 mm apart meet"
    );
    let clearing =
        "name = \"Clear\"\n[[step]]\ndo = \"arrange\"\nset = { only_in_the_way = true }\n";
    assert!(
        !meets_after(clearing, "in-the-way-clear"),
        "one cube moved off the other"
    );
}

#[test]
fn a_model_longer_than_the_plate_is_turned_onto_it_by_arrange() {
    // 48 mm long on the 40 mm square test panel: no slide fits it, a slant does.
    let bar = write_boxes_stl("turned-bar", &[([0.0, 0.0, 0.0], [6.0, 48.0, 5.0])]);
    let panel = test_panel();
    let output = estimate(&[
        bar.to_str().unwrap(),
        "--profile",
        panel.to_str().unwrap(),
        "--layer-height",
        "1",
        "--arrange",
        "--json",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
}

/// The project's panel speaking SDCP and listing no printer on the network.
fn networked_panel(name: &str) -> PathBuf {
    let panel = project_fixture().with_file_name("project-panel.toml");
    let text = std::fs::read_to_string(panel).expect("a fixture");
    let path = output_file(&format!("{name}-panel.toml"));
    std::fs::write(&path, format!("connection = \"sdcp\"\n{text}")).expect("writable");
    path
}

/// The files `--all-plates` writes beside `out` for the two-plate project.
fn plate_outputs(out: &Path, name: &str) -> [PathBuf; 2] {
    ["plate-1", "small-parts"]
        .map(|plate| out.with_file_name(format!("encrust-cli-out-{name}-{plate}.goo")))
}

#[test]
fn send_cuts_nothing_unless_every_plate_can_go() {
    let project = two_plate_project("plates-send");
    let out = output_file("plates-send.goo");
    let written = plate_outputs(&out, "plates-send");
    for file in &written {
        let _ = std::fs::remove_file(file);
    }
    let panel = networked_panel("plates-send");
    let resin = test_resin();
    let output = slice(&[
        project.to_str().unwrap(),
        "--profile",
        panel.to_str().unwrap(),
        "--material",
        resin.to_str().unwrap(),
        "--all-plates",
        "--send",
        "-o",
        out.to_str().unwrap(),
    ]);
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let error = stderr(&output);
    assert!(
        error.contains("plate 1 cannot go"),
        "no printer listed: {error}"
    );
    for file in &written {
        assert!(!file.exists(), "{} was not cut", file.display());
    }
}

#[test]
fn a_plate_on_a_printer_with_no_network_is_written_and_not_sent() {
    let project = two_plate_project("plates-send-usb");
    let out = output_file("plates-send-usb.goo");
    let output = slice_project(
        &project,
        &[
            "--all-plates",
            "--send",
            "-o",
            out.to_str().unwrap(),
            "--json",
        ],
    );
    assert!(output.status.success(), "{}", stderr(&output));
    for file in plate_outputs(&out, "plates-send-usb") {
        assert!(file.exists(), "{} was written", file.display());
    }
    let plates = json(&output)["plates"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    assert!(
        plates.iter().all(|plate| plate["sent"].is_null()),
        "nothing sent"
    );
}

#[test]
fn a_plate_skipped_is_left_out_of_all_plates() {
    let project = two_plate_project("plates-skipped");
    let out = output_file("plates-skipped.goo");
    let [first, second] = plate_outputs(&out, "plates-skipped");
    let _ = std::fs::remove_file(&second);
    let output = slice_project(
        &project,
        &[
            "--all-plates",
            "--skip-plate",
            "2",
            "-o",
            out.to_str().unwrap(),
        ],
    );
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(first.exists(), "plate 1 is cut");
    assert!(!second.exists(), "plate 2 is left out");
}

#[test]
fn send_to_one_printer_is_refused_for_several_plates() {
    let project = two_plate_project("plates-send-to-all");
    let out = output_file("plates-send-to-all.goo");
    let output = slice_project(
        &project,
        &[
            "--all-plates",
            "--send",
            "--send-to",
            "10.0.4.17",
            "-o",
            out.to_str().unwrap(),
        ],
    );
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let error = stderr(&output);
    assert!(
        error.contains("--send-to names one printer"),
        "two plates are not sent to one printer: {error}"
    );
}

#[test]
fn send_is_refused_without_all_plates() {
    let project = two_plate_project("plates-send-one");
    let out = output_file("plates-send-one.goo");
    let output = slice_project(&project, &["--send", "-o", out.to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
}

#[test]
fn send_to_is_put_on_the_plate_the_project_is_written_with() {
    let project = two_plate_project("plates-send-to");
    let written = output_file("plates-send-to-out.encrust");
    let panel = project_fixture().with_file_name("project-panel.toml");
    let resin = test_resin();
    let output = estimate(&[
        project.to_str().unwrap(),
        "--profile",
        panel.to_str().unwrap(),
        "--material",
        resin.to_str().unwrap(),
        "--plate",
        "2",
        "--send-to",
        "10.0.4.17",
        "--project-out",
        written.to_str().unwrap(),
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let saved = core_engine::project::load(&written).expect("the run wrote a project");
    assert_eq!(saved.manifest.send_to_of(1), Some("10.0.4.17"));
    assert_eq!(
        saved.manifest.send_to_of(0),
        None,
        "the first plate is left alone"
    );
}

/// A resin of the user's under `id` in `dir`, set up on `printer` alone.
fn resin_set_up_on(dir: &Path, id: &str, printer: &str) {
    let fixture = std::fs::read_to_string(test_resin()).expect("a fixture");
    let base = fixture.split("[printers.").next().unwrap_or_default();
    let resins = dir.join("resins");
    std::fs::create_dir_all(&resins).expect("the temp dir is writable");
    let own = format!("{base}\n[printers.{printer}]\nexposure_s = 3.0\n");
    std::fs::write(resins.join(format!("{id}.toml")), own).expect("the temp dir is writable");
}

#[test]
fn a_printer_named_alone_takes_the_first_resin_set_up_on_it_as_the_window_does() {
    let dir = output_file("plate-resin-on-profiles");
    let _ = std::fs::remove_dir_all(&dir);
    resin_set_up_on(&dir, "grey", "elegoo-saturn-4-ultra");
    resin_set_up_on(&dir, "clear", "elegoo-mars-3-pro");
    let mut project =
        core_engine::project::load(&two_plate_project("plate-resin-on")).expect("just written");
    let saturn = Some("elegoo-saturn-4-ultra".to_owned());
    project
        .manifest
        .set_machine(1, saturn, Some("grey".to_owned()));
    let path = output_file("plate-resin-on-grey.encrust");
    core_engine::project::save(&path, &project).expect("the temp dir is writable");
    let written = output_file("plate-resin-on-out.encrust");

    let output = encrust_with_profiles(
        &dir,
        &[
            "estimate",
            path.to_str().unwrap(),
            "--plate",
            "2",
            "--printer",
            "elegoo-mars-3-pro",
            "--project-out",
            written.to_str().unwrap(),
        ],
    );
    assert!(output.status.success(), "{}", stderr(&output));
    let back = core_engine::project::load(&written).expect("written");
    assert_eq!(
        back.manifest.machine_of(1),
        (Some("elegoo-mars-3-pro"), Some("clear")),
        "grey is not set up on the Mars"
    );
}

#[test]
fn a_plate_files_numbers_are_held_as_the_flags_hold_theirs() {
    for (name, key) in [
        ("wall_mm", "hollow = { wall_mm = 1e30 }"),
        ("rotate", "rotate = [nan, 0, 0]"),
    ] {
        let body = format!("[[model]]\npath = \"CUBE\"\n{key}\n");
        let plate = plate_file(&format!("held-{name}"), &body);
        let output = estimate(&[plate.to_str().unwrap()]);
        assert_eq!(output.status.code(), Some(1), "{}", stdout(&output));
        let said = stderr(&output);
        assert!(said.contains(&format!("`{name}`")), "{said}");
    }
}
